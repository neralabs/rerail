//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f5543be244c0bee(cx: Cx) {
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
	i7a2e09e2dbe96703(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f569a5b53494d6d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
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
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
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
				v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f663e26c0ed1ff1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55808);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(16u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v125, v126, true);
					v128 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v157 = fla(cx.fp as u64 + 33808, 64);
				v158 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
				v159 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v160 = ibd030e34f198760f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v123, v159, v91);
				sta_u32(add64(v156, cat_w(add_r(v158, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 1]))), v120, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia2ded4eba3805f1f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f80a53b38da0b47(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words1(mul_r(v44, splat(a4 as u32)))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned(a6);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f86c6bd36572194(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc06c94f33b3f91(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: u64;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v102: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v44 = bsl_r(v26, eq64(v42, splat64((-1i64 as i64) as u64)), splat(if v31 { u32::MAX } else { 0 }));
					v47 = v44;
					break 'b6;
				} else {
					v47 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v26, v48);
			v50 = orr_r(v25, v49);
			v51 = bic_r(v26, v50);
			v52 = any(&v51);
			if v52 {
				'b11: {
					ice94858dbd2029a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a0);
					v55 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a0, a1);
					v56 = a0.wrapping_add(18768u64);
					v59 = add64(splat64(v56 as u64), mul64(cat_w(v55, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v60 = add64(v59, splat64(0u64 as u64));
					v61 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v51, v55), 16);
					v63 = eq64(v61, splat64((-1i64 as i64) as u64));
					v64 = and_r(v51, v63);
					v65 = bic_r(v51, v63);
					v66 = any(&v64);
					if v66 {
						{ let i = words1(v55); stj_u64(v64, a1, |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v55); stj_u64(v64, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v72 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v72.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v77 = any(&v65);
					if v77 {
						v80 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v65, v55), 16);
						v82 = eq64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v65, v82);
						v84 = any(&v83);
						if v84 {
							v104 = a0.wrapping_add(72u64);
							v105 = (((v104 as u64)) as *const u64).read_unaligned();
							(((v104 as u64)) as *mut u64).write_unaligned(v105.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v87 = add64(v59, splat64(8u64 as u64));
				v88 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v51, v55), 16);
				v89 = v88;
				v90 = a0.wrapping_add(64u64);
				v92 = mul64(mul64(splat64(2u64 as u64), v89), splat64(a2 as u64));
				v94 = add64(v92, splat64(a2.wrapping_mul(a2) as u64));
				v95 = (((v90 as u64)) as *const u64).read_unaligned();
				(((v90 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v95 as u64), v94))[last(&v51)] as u64));
				v98 = (a2 as i64);
				v99 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v51, v55), 16);
				{ let i = words1(v55); stj_u64(v51, add64(v99, splat64(v98 as u64)), |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v102 = bsl_r(v51, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v102;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `wv_wave`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc1892b4b70f4cf(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v12: u32;
	let mut v16: u32;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v12 = (((a0.wrapping_add(((v7.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(((v12.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fd5bbaba12cfdaf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v160: i64;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	v4 = k;
	v16 = 0i64;
	v25 = (l64(a0)[first(&v4)] as u64);
	v27 = eq64(a0, splat64(v25 as u64));
	v28 = bic_r(v4, v27);
	v29 = (l64(a1)[first(&v4)] as u64);
	v31 = eq64(a1, splat64(v29 as u64));
	v32 = bic_r(v4, v31);
	v33 = orr_r(v28, v32);
	v34 = any(&v33);
	if v34 {
		v37 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
		v39 = add64(a1, cat_w(v37, R([vdupq_n_u32(0); 1])));
		sta_u32(v39, v4, splat(0u32 as u32));
		v43 = add64(a1, cat_w(add_r(v37, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v43, v4, splat(0u32 as u32));
		v47 = add64(a1, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v47, v4, splat(0u32 as u32));
		v51 = add64(a1, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v51, v4, splat(0u32 as u32));
		v53 = i389060c815f2d346(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v4, v55);
		v57 = bic_r(v4, v56);
		v58 = any(&v57);
		if v58 {
			v62 = add64(a0, splat64(176u64 as u64));
			v63 = lda_u32(v62, v57);
			v64 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v63, a2, splat(0u32 as u32));
			v65 = lda_u32(v62, v57);
			v66 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v65, a2, splat(1u32 as u32));
			v67 = ic39b4a273262bf09(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, a1, v64, v66);
			v68 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v57, v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
			'l5: loop {
				'b10: {
					v82 = any(&v71);
					if v82 {
						v91 = cne_r(v72, splat(4294967295u32 as u32));
						v92 = and_r(v71, v91);
						v93 = any(&v92);
						if v93 {
							'b15: {
								v96 = add64(a0, splat64(180u64 as u64));
								v97 = lda_u32(v96, v92);
								v98 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v97, v72, splat(2u32 as u32));
								v99 = bsl_w(v92, v98, v73);
								v100 = lda_u32(v96, v92);
								v101 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v100, v72, splat(3u32 as u32));
								v102 = bsl_w(v92, v101, v74);
								v103 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v75);
								v104 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v64, v66, v99, v102);
								v106 = bsl_r(v92, add_r(v76, splat(1u32 as u32)), v76);
								v108 = bsl_r(v92, add_r(v77, v104), v77);
								v109 = cgt_r(v104, splat(16u32 as u32));
								v112 = and_r(v109, ceq_r(v78, splat(0u32 as u32)));
								v113 = and_r(v92, v112);
								v114 = bsl_r(v113, splat(2u32 as u32), v78);
								v115 = lda_u32(v96, v92);
								v116 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v115, v72, splat(4u32 as u32));
								v118 = lda_u32(add64(a1, splat64(424u64 as u64)), v92);
								v120 = bsl_w(v92, cat_w(v118, R([vdupq_n_u32(0); 1])), v79);
								v122 = eq64(v116, v120);
								v123 = and_r(v92, v122);
								v124 = bic_r(v92, v123);
								v125 = bic_r(v124, v56);
								v126 = any(&v125);
								if v126 {
									v130 = bsl_r(v125, add_r(v80, splat(1u32 as u32)), v80);
									v131 = lda_u32(v96, v125);
									v132 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a0, v131, v72, splat(5u32 as u32));
									v133 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a1, v132, v104);
									v135 = ceq_r(v133, splat(4294967295u32 as u32));
									v136 = and_r(v125, v135);
									v137 = bic_r(v125, v135);
									v139 = bsl_r(v136, add_r(v81, splat(1u32 as u32)), v81);
									v140 = ceq_r(v67, R([vdupq_n_u32(0); 1]));
									v142 = and_r(v140, cne_r(v133, splat(6u32 as u32)));
									v145 = and_r(v142, ceq_r(v114, splat(0u32 as u32)));
									v146 = and_r(v137, v145);
									v147 = bsl_r(v146, splat(3u32 as u32), v114);
									(v150, v151, v152) = (v147, v130, v139);
									break 'b15;
								} else {
									(v150, v151, v152) = (v114, v80, v81);
									break 'b15;
								}
							}
							v153 = bic_r(v92, v56);
							v154 = any(&v153);
							if v154 {
								v156 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, a0, v64, v66, v103, v99, v102);
								v157 = bsl_r(v153, v156, v72);
								(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v153, v157, v99, v102, v103, v106, v108, v150, v120, v151, v152);
								continue 'l5;
							} else {
								(v84, v85, v86, v87, v88) = (v106, v150, v108, v151, v152);
								break 'b10;
							}
						} else {
							(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
							break 'b10;
						}
					} else {
						(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
						break 'b10;
					}
				}
				if v58 {
					'b20: {
						v160 = ((-1i64 as i32) as i64);
						v161 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat64(v160 as u64), splat64(v160 as u64));
						v163 = cgt_r(v84, splat(64u32 as u32));
						v164 = and_r(v57, v163);
						v165 = bic_r(v57, v163);
						v166 = bsl_r(v164, splat(1u32 as u32), v85);
						v167 = cgt_r(v161, splat(16u32 as u32));
						v170 = and_r(v167, ceq_r(v166, splat(0u32 as u32)));
						v171 = and_r(v165, v170);
						v172 = bsl_r(v171, splat(2u32 as u32), v166);
						v174 = cne_r(v172, splat(0u32 as u32));
						v175 = and_r(v57, v174);
						v176 = any(&v175);
						if v176 {
							sta_u32(v51, v175, v172);
							v180 = orr_r(v56, v175);
							v183 = v180;
							break 'b20;
						} else {
							v183 = v56;
							break 'b20;
						}
					}
					v184 = bic_r(v57, v183);
					v185 = any(&v184);
					if v185 {
						v187 = v67;
						v188 = bic_r(v184, v187);
						v190 = add_r(v84, bsl_r(v188, splat(1u32 as u32), splat(0u32 as u32)));
						v193 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v190, splat(1u32 as u32))));
						sta_u32(v39, v184, add_r(v193, mul_r(splat(4u32 as u32), add_r(v86, v161))));
						sta_u32(v43, v184, bsl_r(v188, add_r(splat(2u32 as u32), v87), splat(1u32 as u32)));
						sta_u32(v47, v184, orr_r(v190, R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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
		i7ea35cea991d5f5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, v29, a2);
		return ;
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7021436d777a9890(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: u32;
	v6 = k;
	v18 = fla(cx.fp as u64 + 6400, 216);
	cpy(at((cx.fp as u64 + 6400), iota(0), 216), l64(a0), &v6, 176);
	v20 = fla(cx.fp as u64 + 6584, 216);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v22 as u32));
	{ let i = words1(iota(0)); stj_u64(v6, add64(v23, splat64(432u64 as u64)), |j| (((cx.fp as u64 + 6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v27 = fla(cx.fp as u64 + 6576, 216);
		v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v29 as u32));
		{ let i = words1(iota(0)); stj_u64(v6, v30, |j| (((cx.fp as u64 + 6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 6592, 216);
		v33 = ld_u64(((cx.fp as u64 + 6576)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u64(v6, add64(v33, splat64(344u64 as u64)), |j| (((cx.fp as u64 + 6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v36 = fla(cx.fp as u64 + 6608, 216);
		v37 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v37 as u32), |j| (((cx.fp as u64 + 6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla(cx.fp as u64 + 6612, 216);
		v40 = ld_u64(((cx.fp as u64 + 6576)) as *const u8, iota(0), 216);
		v42 = lda_u32(add64(v40, splat64(336u64 as u64)), v6);
		v44 = lda_u32(add64(v40, splat64(332u64 as u64)), v6);
		v46 = clt_r(v42, v44);
		v47 = bic_r(v6, v46);
		{ let i = words1(iota(0)); stj_u32(v6, bsl_r(v47, v44, v42), |j| (((cx.fp as u64 + 6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 6600, 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 6604, 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64 + 6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v54 = fla(cx.fp as u64 + 19968, 216);
		cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 6400), iota(0), 216), &v6, 216);
		return ;
	} else {
		v57 = (cx.fp as u64 + 13312);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v57 as u64) as *mut u8, 20); }
		v59 = fla(cx.fp as u64 + 6576, 216);
		{ let i = words1(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v61 = fla(cx.fp as u64 + 6600, 216);
		v62 = (((v57 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v62 as u32), |j| (((cx.fp as u64 + 6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6604, 216);
		v65 = (cx.fp as u64 + 13316);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v66 as u32), |j| (((cx.fp as u64 + 6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v68 = fla(cx.fp as u64 + 6608, 216);
		v69 = (cx.fp as u64 + 13320);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v70 as u32), |j| (((cx.fp as u64 + 6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 6592, 216);
		v73 = (((v57 as u64)) as *const u32).read_unaligned();
		v74 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v73 as u32));
		v75 = (((v57 as u64)) as *const u32).read_unaligned();
		v76 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v75 as u32));
		v78 = lda_u32(add64(v76, splat64(328u64 as u64)), v6);
		v80 = ceq_r(v78, splat(810440018u32 as u32));
		v81 = bic_r(v6, v80);
		{ let i = words1(iota(0)); stj_u64(v6, add64(v74, cat_w(bsl_r(v81, splat(432u32 as u32), splat(344u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64 + 6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v86 = fla(cx.fp as u64 + 6612, 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64 + 6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v88 = (((v57 as u64)) as *const u32).read_unaligned();
		(v90, v91, v92) = (v6, 0u32, splat(v88 as u32));
		'l3: loop {
			'b8: {
				v93 = any(&v90);
				if v93 {
					v98 = (((v65 as u64)) as *const u32).read_unaligned();
					v100 = splat(if ((v91 < v98)) { u32::MAX } else { 0 });
					v101 = and_r(v90, v100);
					v102 = any(&v101);
					if v102 {
						'b11: {
							v105 = fla(cx.fp as u64 + 14592, 80);
							v106 = fla(cx.fp as u64 + 17152, 80);
							v107 = (l64(a0)[first(&v101)] as u64);
							v109 = eq64(a0, splat64(v107 as u64));
							v110 = bic_r(v101, v109);
							v111 = any(&v110);
							if v111 {
								i410364107f662e32(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, a0, v92);
								v115 = fla(cx.fp as u64 + 35840, 80);
								cpy(at((cx.fp as u64 + 17152), iota(0), 80), at((cx.fp as u64 + 35840), iota(0), 80), &v101, 80);
								break 'b11;
							} else {
								i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v107, v92);
								v119 = fla(cx.fp as u64 + 35840, 80);
								cpy(at((cx.fp as u64 + 17152), iota(0), 80), at((cx.fp as u64 + 35840), iota(0), 80), &v101, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 17152), iota(0), 80), &v101, 80);
						v123 = fla(cx.fp as u64 + 14640, 80);
						v124 = ld_u32(((cx.fp as u64 + 14640)) as *const u8, iota(0), 80);
						v125 = fla(cx.fp as u64 + 14636, 80);
						v126 = ld_u32(((cx.fp as u64 + 14636)) as *const u8, iota(0), 80);
						v127 = sub_r(v124, v126);
						v128 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v105);
						v129 = add_r(v127, v128);
						v130 = ld_u32(((cx.fp as u64 + 6612)) as *const u8, iota(0), 216);
						{ let i = words1(iota(0)); stj_u32(v101, add_r(v130, v129), |j| (((cx.fp as u64 + 6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
						v133 = fla(cx.fp as u64 + 14644, 80);
						v134 = ld_u32(((cx.fp as u64 + 14644)) as *const u8, iota(0), 80);
						v135 = bsl_r(v101, v134, v92);
						if v102 {
							v138 = if any(&v101) { v91.wrapping_add(1u32) } else { v91 };
							(v90, v91, v92) = (v101, v138, v135);
							continue 'l3;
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
			v95 = fla(cx.fp as u64 + 19968, 216);
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 6400), iota(0), 216), &v6, 216);
			return ;
		}
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7053adc6818bdf98(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = i62e13f9bce9a2396(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla(cx.fp as u64 + 9984, 368);
				v56 = fla(cx.fp as u64 + 21760, 368);
				i15f513885b63d7df(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla(cx.fp as u64 + 69120, 368);
				cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v49, 368);
				cpy(at((cx.fp as u64 + 9984), iota(0), 368), at((cx.fp as u64 + 21760), iota(0), 368), &v49, 368);
				v61 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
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
	}
	return v53;
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70582376adcfadce(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 62464, 64);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25600, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v93 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32512, 216);
					if v85 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v104 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 39424, 216);
					if v85 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v126 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 46336, 480);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					} else {
						i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81, v131);
						v143 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 216);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
				v156 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v155);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i346988cdd2e52d7d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i707e2f7b116201c0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i190eb47d2a0b208d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i190eb47d2a0b208d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70998ff182dac4af(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v58: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v124: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v167: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v185: R<1>;
	let mut v192: R<1>;
	'b4: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add64(a0, splat64(180u64 as u64));
			v38 = lda_u32(v37, v4);
			v39 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v38, a6, splat(2u32 as u32));
			v40 = lda_u32(v37, v4);
			v41 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v40, a6, splat(3u32 as u32));
			v42 = lda_u32(v37, v4);
			v43 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v42, a6, splat(4u32 as u32));
			v44 = lda_u32(v37, v4);
			v45 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v44, a6, splat(5u32 as u32));
			v46 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v39, v41);
			(v52, v53, v54, v55, v56, v57) = (v4, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v15, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v58 = any(&v52);
					if v58 {
						v68 = clt_r(v53, v46);
						v69 = and_r(v52, v68);
						v70 = any(&v69);
						if v70 {
							'b16: {
								v73 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v69, a0, a4, a5, v39, v41, v53);
								v75 = ceq_r(v73, splat(4294967295u32 as u32));
								v76 = and_r(v69, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v54);
								v78 = orr_r(v55, v76);
								v79 = bic_r(v69, v78);
								v80 = any(&v79);
								if v80 {
									v83 = cat_w(v73, R([vdupq_n_u32(0); 1]));
									v84 = fla(cx.fp as u64 + 11520, 8);
									v85 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v79, a0, a4, v83, v84);
									v87 = ceq_r(v85, splat(0u32 as u32));
									v88 = and_r(v79, v87);
									v89 = bsl_r(v88, splat(if false { u32::MAX } else { 0 }), v77);
									v90 = orr_r(v78, v88);
									v91 = bic_r(v79, v90);
									v92 = any(&v91);
									if v92 {
										'b25: {
											v102 = ceq_r(v85, splat(1u32 as u32));
											v103 = v102;
											v104 = and_r(v91, v103);
											v105 = any(&v104);
											if v105 {
												v108 = ld64n((cx.fp as u64 + 11520) as u64);
												v109 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v104, a1, a2, a3, v108);
												v111 = bsl_r(v104, ceq_r(v109, splat(4294967295u32 as u32)), v102);
												v114 = v111;
												break 'b25;
											} else {
												v114 = v102;
												break 'b25;
											}
										}
										v115 = v114;
										v116 = and_r(v91, v115);
										v117 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v56);
										v119 = ceq_r(v85, splat(6u32 as u32));
										v120 = and_r(v91, v119);
										v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v57);
										(v95, v96, v97, v98) = (v90, v89, v117, v121);
										break 'b16;
									} else {
										(v95, v96, v97, v98) = (v90, v89, v56, v57);
										break 'b16;
									}
								} else {
									(v95, v96, v97, v98) = (v78, v77, v56, v57);
									break 'b16;
								}
							}
							v99 = bic_r(v69, v95);
							v100 = any(&v99);
							if v100 {
								v124 = bsl_r(v99, add_r(v53, splat(1u32 as u32)), v53);
								(v52, v53, v54, v55, v56, v57) = (v99, v124, v96, v95, v97, v98);
								continue 'l3;
							} else {
								(v60, v61, v62, v63) = (v95, v97, v96, v98);
								break 'b9;
							}
						} else {
							(v60, v61, v62, v63) = (v55, v56, v54, v57);
							break 'b9;
						}
					} else {
						(v60, v61, v62, v63) = (v55, v56, v54, v57);
						break 'b9;
					}
				}
				v64 = bic_r(v4, v60);
				v65 = any(&v64);
				if v65 {
					v127 = v61;
					v128 = and_r(v64, v127);
					v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v62);
					v130 = orr_r(v60, v128);
					v131 = bic_r(v64, v130);
					v132 = any(&v131);
					if v132 {
						v136 = lda_u32(add64(a1, splat64(424u64 as u64)), v131);
						v139 = eq64(v43, cat_w(v136, R([vdupq_n_u32(0); 1])));
						v140 = and_r(v131, v139);
						v142 = bsl_r(v140, ceq_r(v63, R([vdupq_n_u32(0); 1])), v129);
						v143 = orr_r(v130, v140);
						v144 = bic_r(v131, v143);
						v145 = any(&v144);
						if v145 {
							'b30: {
								v149 = lda_u32(add64(a1, splat64(420u64 as u64)), v144);
								v151 = eq64(v43, cat_w(v149, R([vdupq_n_u32(0); 1])));
								v152 = v151;
								v153 = bic_r(v144, v152);
								v154 = any(&v153);
								if v154 {
									'b33: {
										v157 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
										v158 = and_r(v63, v157);
										v160 = and_r(v158, ceq_r(a8, R([vdupq_n_u32(0); 1])));
										v161 = v160;
										v162 = bic_r(v153, v161);
										v163 = any(&v162);
										if v163 {
											'b36: {
												v169 = v157;
												v170 = and_r(v162, v169);
												v171 = any(&v170);
												if v171 {
													'b37: {
														v178 = eq64(v45, a9);
														v179 = v178;
														v180 = bic_r(v170, v179);
														v181 = any(&v180);
														if v181 {
															v187 = i65dcab5d07880a80(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v180, a0, v45);
															v188 = bsl_r(v180, v187, v178);
															v191 = v188;
															break 'b37;
														} else {
															v191 = v178;
															break 'b37;
														}
													}
													v192 = bsl_r(v170, v191, v157);
													v184 = v192;
													break 'b36;
												} else {
													v184 = v157;
													break 'b36;
												}
											}
											v185 = bsl_r(v162, v184, v160);
											v174 = v185;
											break 'b33;
										} else {
											v174 = v160;
											break 'b33;
										}
									}
									v176 = bsl_r(v153, ceq_r(v174, R([vdupq_n_u32(0); 1])), v151);
									v166 = v176;
									break 'b30;
								} else {
									v166 = v151;
									break 'b30;
								}
							}
							v167 = bsl_r(v144, v166, v142);
							v50 = v167;
							break 'b4;
						} else {
							v50 = v142;
							break 'b4;
						}
					} else {
						v50 = v129;
						break 'b4;
					}
				} else {
					v50 = v62;
					break 'b4;
				}
			}
		} else {
			v48 = iaea5788746c047ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2, a3, a4, a5, a6, a7, a8, a9);
			v50 = v48;
			break 'b4;
		}
	}
	return v50;
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70a26d471e3763dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v40 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v3);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla(cx.fp as u64 + 26112, 216);
			cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v45, 216);
			v50 = fla(cx.fp as u64 + 26296, 216);
			v51 = ld_u64(((cx.fp as u64 + 26296)) as *const u8, iota(0), 216);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v45);
			v54 = bsl_r(v45, v53, splat(0u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70afe51b13a77a96(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8960, 368);
			v21 = (cx.fp as u64 + 20736);
			ib5c2f4212633805f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = (cx.fp as u64 + 64512);
			{ let f = [(v23 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v21 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), [(v21 as u64); 16], &v1, 368);
			v26 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = (!a3);
							if v46 {
								v49 = lt64s(splat64(a4 as u64), v44);
								v50 = eq64(splat64(a4 as u64), v44);
								v54 = bsl_r(v40, orr_r(v49, and_r(v50, lt64s(splat64(a5 as u64), v45))), v32);
								v56 = bsl_r(v40, ceq_r(v54, R([vdupq_n_u32(0); 1])), splat(if v46 { u32::MAX } else { 0 }));
								(v59, v60) = (v56, v54);
								break 'b11;
							} else {
								(v59, v60) = (splat(if v46 { u32::MAX } else { 0 }), v32);
								break 'b11;
							}
						}
						'b16: {
							v61 = v59;
							v62 = and_r(v40, v61);
							v63 = bic_r(v40, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v33, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v44, v34);
										v77 = eq64(v44, v34);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v45, v35))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v33);
								v88 = bsl_w(v86, v44, v34);
								v89 = bsl_w(v86, v45, v35);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v91 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, v20);
							v92 = bsl_r(v40, v91, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v92, v60, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

