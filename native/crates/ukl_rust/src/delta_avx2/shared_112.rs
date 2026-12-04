//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2399361b18d2807(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: i32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v37: u64;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v27: R<1>;
	let mut v63: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(v18, a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v43 = bsl_r(v32, and_r((lo::<1, 2>(shrv64(splat64(v37 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v18), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v19);
					v44 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = (words1(v18)[first(&v32)] as u32);
					v46 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, splat64(a0 as u64), v45);
					v48 = ne64(v44, v46);
					v49 = and_r(v32, v48);
					v51 = lt64s(v44, v46);
					v52 = and_r(v49, v51);
					v53 = bic_r(v49, v51);
					v55 = bsl_r(v53, splat((1i64 as i32) as u32), bsl_r(v52, splat((-1i64 as i32) as u32), v20));
					v56 = bsl_r(v49, v55, v21);
					v57 = orr_r(v22, v49);
					v58 = bic_r(v32, v57);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20, v21, v22) = (v58, v63, v43, v55, v56, v57);
						continue 'l1;
					} else {
						(v25, v26) = (v57, v56);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `delta_tab`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if23a25e12a490af9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	v0 = k;
	v24 = (cx.fp as u64 + 5632);
	(((v24 as u64)) as *mut u64).write_unaligned(a0);
	v26 = v24.wrapping_add(8u64);
	v27 = (cx.fp as u64 + 11264);
	i54cf223d1e3da623(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64 + 33280);
	{ let f = [(v29 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 168); }
	{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v26 as u64) as *mut u8, 168); }
	v32 = (cx.fp as u64 + 16896);
	{ let f = [(v24 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 176); }
	return ;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if267d2dc71279930(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v161: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<1>;
	let mut v177: u32;
	let mut v181: R<1>;
	let mut v183: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 41472);
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v117 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v116);
			v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v119);
			v121 = v70.wrapping_add(20u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v122);
			v124 = (((v73 as u64)) as *const u32).read_unaligned();
			v125 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, splat64(v117 as u64), splat64(v123 as u64), splat64(v120 as u64), v84, v124, 3u32);
			v127 = ceq_r(v125, splat(4294967295u32 as u32));
			v128 = and_r(v103, v127);
			v129 = orr_r(v102, v128);
			v130 = bic_r(v103, v129);
			v131 = any(&v130);
			if v131 {
				'b15: {
					v134 = fla(cx.fp as u64 + 20736, 48);
					v135 = v70.wrapping_add(24u64);
					v136 = (((v135 as u64)) as *const u32).read_unaligned();
					v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v136);
					v139 = (((v70.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v139);
					v142 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v144 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v145 = fla(cx.fp as u64 + 22272, 48);
					v147 = splat(if ((v137 == v137)) { u32::MAX } else { 0 });
					v148 = bic_r(v130, v147);
					v150 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v151 = bic_r(v130, v150);
					v152 = orr_r(v148, v151);
					v153 = any(&v152);
					if v153 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, splat64(v137 as u64), splat64(v140 as u64), 8u32, v142, v144);
						v157 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v130, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, v137, v140, 8u32, v142, v144);
						v161 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v161 as u64); 8], &v130, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v130, 48);
				v166 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v166);
				v169 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v169);
				v171 = (((v121 as u64)) as *const u32).read_unaligned();
				v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v171);
				v173 = (((v135 as u64)) as *const u32).read_unaligned();
				v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v173);
				v175 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, splat64(v56 as u64), splat64(v117 as u64), splat64(v167 as u64), splat64(v170 as u64), splat64(v172 as u64), splat64(v174 as u64), v134, splat64(v120 as u64), v84, v125, 3u32);
				v177 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v181 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v177 as u32), v84), splat(3u32 as u32))));
				v183 = add64(splat64(v120 as u64), cat_w(v181, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v181); stj_u32(v130, orr_r(splat(805306368u32 as u32), v175), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bf76b654d3116e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			idbc6fffd95c03b36(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2f58cdeccf257db(cx: Cx) {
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
	iadbf71bddab8149f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32254d55225ad72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i25b7e0adf808e6c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = ie055c3cc0b50cbf5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120)] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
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
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `sk_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3428c620135a076(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v20: i64;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v95: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v135: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v173: bool;
	let mut v182: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v233: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v248: bool;
	let mut v240: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v216: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v457: R<2>;
	let mut v462: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v253: R<1>;
	let mut v255: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v316: bool;
	let mut v308: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v292: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v361: R<2>;
	let mut v385: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v418: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<2>;
	let mut v423: R<2>;
	'b5: {
		v8 = k;
		v14 = 0u32;
		v15 = 0u64;
		v20 = 0i64;
		v27 = (l64(a0)[first(&v8)] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = (l64(a3)[first(&v8)] as u64);
		v33 = eq64(a3, splat64(v31 as u64));
		v34 = bic_r(v8, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla(cx.fp as u64 + 1024, 24);
			{ let i = words1(iota(0)); stj_u64(v8, a0, |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v40 = fla(cx.fp as u64 + 1032, 24);
			{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v42 = fla(cx.fp as u64 + 1036, 24);
			{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v44 = fla(cx.fp as u64 + 1040, 24);
			{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v46 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v38);
			v49 = cne_r(v46, splat(1u32 as u32));
			v50 = and_r(v8, v49);
			v51 = bic_r(v8, v50);
			v52 = any(&v51);
			if v52 {
				'b9: {
					v58 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v38);
					v59 = v58;
					v60 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v38);
					if v52 {
						(v63, v64, v65, v66, v67, v68) = (splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), splat(v14 as u32), splat(0u32 as u32), 0u32);
						'l8: loop {
							v69 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v38);
							v70 = v69;
							v72 = cgt_r(v70, splat(40u32 as u32));
							v73 = and_r(v51, v72);
							v74 = bic_r(v51, v72);
							v75 = bsl_w(v73, splat64(0u64 as u64), v63);
							v79 = bsl_w(v74, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v70), R([vdupq_n_u32(0); 1]))), splat(63))), v75);
							v80 = bsl_w(v51, v79, v64);
							v81 = add64(v65, v80);
							v83 = ceq_r(v70, splat(0u32 as u32));
							v84 = and_r(v51, v83);
							v85 = bic_r(v51, v83);
							v87 = bsl_r(v85, splat(0u32 as u32), bsl_r(v84, splat(1u32 as u32), v66));
							v88 = add_r(v67, v87);
							if v52 {
								v95 = v68.wrapping_add(1u32);
								if v52 {
									if ((v95 < 256u32)) {
										(v63, v64, v65, v66, v67, v68) = (v79, v80, v81, v87, v88, v95);
										continue 'l8;
									} else {
										(v90, v91) = (v81, v88);
										break 'b9;
									}
								} else {
									(v90, v91) = (v81, v88);
									break 'b9;
								}
							} else {
								(v90, v91) = (v81, v88);
								break 'b9;
							}
						}
					} else {
						(v90, v91) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v52 {
						(v103, v104, v105, v106, v107) = (splat64(v20 as u64), splat64(v20 as u64), splat64(0u64 as u64), splat64(v15 as u64), 0u32);
						'l16: loop {
							v108 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v38);
							v110 = shr64(v108, (1u64 as u32) % 64);
							v115 = bsl_w(v51, eor_r(v110, sub64(R([vdupq_n_u32(0); 2]), and_r(v108, splat64(1u64 as u64)))), v103);
							v117 = sx64((lo::<1, 2>(v115)));
							v119 = lt64s(v117, splat64((0i64 as i64) as u64));
							v120 = and_r(v51, v119);
							v121 = bic_r(v51, v119);
							v124 = bsl_w(v121, v117, bsl_w(v120, sub64(R([vdupq_n_u32(0); 2]), v117), v104));
							v125 = v124;
							v127 = add64(v105, mul64(v125, v125));
							v129 = lt64(v127, v105);
							v130 = and_r(v51, v129);
							v131 = bic_r(v51, v129);
							v133 = bsl_w(v131, v127, bsl_w(v130, splat64(18446744073709551615u64 as u64), v106));
							if v52 {
								v147 = v107.wrapping_add(1u32);
								if v52 {
									if ((v147 < 256u32)) {
										(v103, v104, v105, v106, v107) = (v115, v124, v133, v133, v147);
										continue 'l16;
									} else {
										v135 = v133;
										break 'b17;
									}
								} else {
									v135 = v133;
									break 'b17;
								}
							} else {
								v135 = v133;
								break 'b17;
							}
						}
					} else {
						v135 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v136 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v38);
				v137 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v139 = ceq_r(v137, R([vdupq_n_u32(0); 1]));
				v140 = and_r(v51, v139);
				v141 = orr_r(v50, v140);
				v142 = bic_r(v51, v141);
				v143 = any(&v142);
				if v143 {
					'b32: {
						v156 = ceq_r(v59, splat(0u32 as u32));
						v157 = and_r(v142, v156);
						v158 = bic_r(v142, v156);
						v159 = any(&v157);
						if v159 {
							v163 = lt64(splat64(64u64 as u64), v136);
							v164 = and_r(v157, v163);
							v165 = orr_r(v141, v164);
							v166 = bic_r(v157, v165);
							v167 = any(&v166);
							if v167 {
								(v177, v178, v179, v180, v181) = (v166, splat64(0u64 as u64), splat(v14 as u32), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v182 = any(&v177);
									if v182 {
										v184 = lt64(v178, v136);
										v185 = v184;
										v186 = and_r(v177, v185);
										v187 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v189 = and_r(v184, v187);
										v190 = and_r(v177, v189);
										v191 = any(&v190);
										if v191 {
											v194 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v190, v38);
											v195 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v190, v38);
											v198 = lt64s(splat64((0i64 as i64) as u64), v195);
											v199 = and_r(v190, v198);
											v200 = bic_r(v190, v198);
											v202 = bsl_r(v200, splat(0u32 as u32), bsl_r(v199, splat(1u32 as u32), v179));
											v203 = cat_w(v202, R([vdupq_n_u32(0); 1]));
											v207 = bsl_w(v190, add64(v180, v203), v180);
											v210 = bsl_w(v190, add64(v181, mul64(v195, v195)), v181);
											v211 = bic_r(v190, v165);
											v212 = any(&v211);
											if v212 {
												v216 = bsl_w(v211, add64(v178, splat64(1u64 as u64)), v178);
												(v177, v178, v179, v180, v181) = (v211, v216, v202, v207, v210);
												continue 'l33;
											} else {
												(v170, v171, v172) = (v165, v210, v207);
												break 'b32;
											}
										} else {
											(v170, v171, v172) = (v165, v181, v180);
											break 'b32;
										}
									} else {
										(v170, v171, v172) = (v165, v181, v180);
										break 'b32;
									}
								}
							} else {
								(v170, v171, v172) = (v165, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v170, v171, v172) = (v141, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v173 = any(&v158);
						if v173 {
							'b44: {
								v220 = ceq_r(v59, splat(1u32 as u32));
								v221 = and_r(v158, v220);
								v222 = bic_r(v158, v220);
								v223 = any(&v221);
								if v223 {
									v233 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v221, v38);
									(v242, v243, v244, v245, v246, v247) = (v221, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v170, v171);
									'l43: loop {
										'b57: {
											v248 = any(&v242);
											if v248 {
												v257 = lt64(v243, v136);
												v258 = v257;
												v259 = and_r(v242, v258);
												v260 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v262 = and_r(v257, v260);
												v263 = and_r(v242, v262);
												v264 = any(&v263);
												if v264 {
													'b64: {
														v267 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v263, v38);
														v269 = bsl_w(v263, add64(v244, v267), v244);
														v270 = lt64(splat64(0u64 as u64), v243);
														v272 = and_r(v270, eq64(v267, splat64(0u64 as u64)));
														v275 = orr_r(v272, ge64(v269, splat64(4096u64 as u64)));
														v276 = and_r(v263, v275);
														v277 = bsl_r(v276, splat(if false { u32::MAX } else { 0 }), v245);
														v278 = orr_r(v246, v276);
														v279 = bic_r(v263, v278);
														v280 = any(&v279);
														if v280 {
															v283 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v279, v38);
															v286 = bsl_w(v279, add64(v247, mul64(v283, v283)), v247);
															v289 = v286;
															break 'b64;
														} else {
															v289 = v247;
															break 'b64;
														}
													}
													if v280 {
														v292 = bsl_w(v279, add64(v243, splat64(1u64 as u64)), v243);
														(v242, v243, v244, v245, v246, v247) = (v279, v292, v269, v277, v278, v289);
														continue 'l43;
													} else {
														(v250, v251, v252) = (v278, v277, v289);
														break 'b57;
													}
												} else {
													(v250, v251, v252) = (v246, v245, v247);
													break 'b57;
												}
											} else {
												(v250, v251, v252) = (v246, v245, v247);
												break 'b57;
											}
										}
										v253 = bic_r(v221, v250);
										v255 = bsl_w(v253, v136, v172);
										(v236, v237, v238, v239) = (v251, v250, v255, v252);
										break 'b44;
									}
								} else {
									(v236, v237, v238, v239) = (splat(if false { u32::MAX } else { 0 }), v170, v172, v171);
									break 'b44;
								}
							}
							v240 = any(&v222);
							if v240 {
								'b63: {
									v296 = ceq_r(v59, splat(2u32 as u32));
									v297 = and_r(v222, v296);
									v298 = bic_r(v222, v296);
									v299 = any(&v297);
									if v299 {
										(v310, v311, v312, v313, v314, v315) = (v297, splat64(0u64 as u64), v236, v237, v238, v239);
										'l62: loop {
											'b73: {
												v316 = any(&v310);
												if v316 {
													v329 = lt64(v311, v136);
													v330 = v329;
													v331 = and_r(v310, v330);
													v332 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v334 = and_r(v329, v332);
													v335 = and_r(v310, v334);
													v336 = any(&v335);
													if v336 {
														v339 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v335, v38);
														v340 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v335, v38);
														v342 = ge64(v339, splat64(4294967296u64 as u64));
														v343 = and_r(v335, v342);
														v344 = bsl_r(v343, splat(if false { u32::MAX } else { 0 }), v312);
														v345 = orr_r(v313, v343);
														v346 = bic_r(v335, v345);
														v348 = lt64(splat64(0u64 as u64), v340);
														v349 = and_r(v346, v348);
														v353 = bsl_w(v349, add64(v314, splat64(1u64 as u64)), v314);
														v356 = bsl_w(v349, add64(v315, mul64(v340, v340)), v315);
														v357 = any(&v346);
														if v357 {
															v361 = bsl_w(v346, add64(v311, splat64(1u64 as u64)), v311);
															(v310, v311, v312, v313, v314, v315) = (v346, v361, v344, v345, v353, v356);
															continue 'l62;
														} else {
															(v318, v319, v320, v321) = (v345, v344, v353, v356);
															break 'b73;
														}
													} else {
														(v318, v319, v320, v321) = (v313, v312, v314, v315);
														break 'b73;
													}
												} else {
													(v318, v319, v320, v321) = (v313, v312, v314, v315);
													break 'b73;
												}
											}
											v322 = bic_r(v297, v318);
											v324 = lt64(splat64(1024u64 as u64), v136);
											v325 = and_r(v322, v324);
											v326 = bsl_r(v325, splat(if false { u32::MAX } else { 0 }), v319);
											v327 = orr_r(v318, v325);
											(v304, v305, v306, v307) = (v326, v327, v320, v321);
											break 'b63;
										}
									} else {
										(v304, v305, v306, v307) = (v236, v237, v238, v239);
										break 'b63;
									}
								}
								v308 = any(&v298);
								if v308 {
									'b79: {
										v365 = ceq_r(v59, splat(3u32 as u32));
										v366 = and_r(v298, v365);
										v367 = bic_r(v298, v365);
										v368 = any(&v366);
										if v368 {
											(v380, v381, v382, v383, v384) = (v366, splat64(0u64 as u64), splat64(0u64 as u64), v304, v305);
											'l78: loop {
												'b84: {
													v385 = any(&v380);
													if v385 {
														v392 = lt64(v381, v136);
														v393 = v392;
														v394 = and_r(v380, v393);
														v395 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v397 = and_r(v392, v395);
														v398 = and_r(v380, v397);
														v399 = any(&v398);
														if v399 {
															'b89: {
																v402 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v398, v38);
																v404 = bsl_w(v398, add64(v382, v402), v382);
																v405 = lt64(splat64(0u64 as u64), v381);
																v407 = and_r(v405, eq64(v402, splat64(0u64 as u64)));
																v410 = orr_r(v407, ge64(v404, splat64(8192u64 as u64)));
																v411 = and_r(v398, v410);
																v412 = bsl_r(v411, splat(if false { u32::MAX } else { 0 }), v383);
																v413 = orr_r(v384, v411);
																v414 = bic_r(v398, v413);
																v415 = any(&v414);
																if v415 {
																	v418 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v414, v38);
																	break 'b89;
																} else {
																	break 'b89;
																}
															}
															if v415 {
																v423 = bsl_w(v414, add64(v381, splat64(1u64 as u64)), v381);
																(v380, v381, v382, v383, v384) = (v414, v423, v404, v412, v413);
																continue 'l78;
															} else {
																(v387, v388) = (v413, v412);
																break 'b84;
															}
														} else {
															(v387, v388) = (v384, v383);
															break 'b84;
														}
													} else {
														(v387, v388) = (v384, v383);
														break 'b84;
													}
												}
												v389 = bic_r(v366, v387);
												v390 = any(&v389);
												if v390 {
													v426 = i36df1c0ebde9b4ca(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v389, v90, v91, v60);
													v428 = bsl_w(v389, v426, v306);
													v429 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v389, v60, v60);
													v431 = lt64(v135, v60);
													v432 = bic_r(v389, v431);
													v434 = lt64(v429, v135);
													v435 = bic_r(v432, v434);
													v438 = bsl_w(v389, bsl_w(v432, bsl_w(v435, v135, v429), v60), v307);
													(v373, v374, v375, v376) = (v388, v387, v428, v438);
													break 'b79;
												} else {
													(v373, v374, v375, v376) = (v388, v387, v306, v307);
													break 'b79;
												}
											}
										} else {
											(v373, v374, v375, v376) = (v304, v305, v306, v307);
											break 'b79;
										}
									}
									v377 = bsl_r(v367, splat(if false { u32::MAX } else { 0 }), v373);
									v378 = orr_r(v374, v367);
									(v226, v227, v228, v229) = (v378, v377, v375, v376);
									break 'b40;
								} else {
									(v226, v227, v228, v229) = (v305, v304, v306, v307);
									break 'b40;
								}
							} else {
								(v226, v227, v228, v229) = (v237, v236, v238, v239);
								break 'b40;
							}
						} else {
							(v226, v227, v228, v229) = (v170, splat(if false { u32::MAX } else { 0 }), v172, v171);
							break 'b40;
						}
					}
					v230 = bic_r(v142, v226);
					v231 = any(&v230);
					if v231 {
						v441 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v442 = ceq_r(v441, R([vdupq_n_u32(0); 1]));
						v443 = v442;
						v444 = bic_r(v230, v443);
						v445 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
						v448 = orr_r(v442, cne_r(v445, a2));
						v449 = and_r(v230, v448);
						v450 = bsl_r(v449, splat(if false { u32::MAX } else { 0 }), v227);
						v451 = orr_r(v226, v449);
						v452 = bic_r(v230, v451);
						v453 = any(&v452);
						if v453 {
							sta_u64(a3, v452, v60);
							v457 = add64(a3, splat64(8u64 as u64));
							sta_u64(v457, v452, v228);
							sta_u64(add64(a3, splat64(16u64 as u64)), v452, v229);
							v462 = bsl_r(v452, splat(if true { u32::MAX } else { 0 }), v450);
							v56 = v462;
							break 'b5;
						} else {
							v56 = v450;
							break 'b5;
						}
					} else {
						v56 = v227;
						break 'b5;
					}
				} else {
					v56 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v56 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = icf716be3ee4e4983(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v27, a1, a2, v31);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if344573cb2a06d5e(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3550eb71f0a25c5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a1)[first(&v2)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v2)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v40 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
			v47 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v48 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v47, splat(a4 as u32));
			v50 = add64(a0, cat_w(v48, R([vdupq_n_u32(0); 1])));
			v51 = lda_u32(v50, v2);
			v52 = ceq_r(v51, splat(6u32 as u32));
			v56 = ceq_r(orr_r(v52, ceq_r(v51, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
			v57 = and_r(v2, v56);
			v58 = bic_r(v2, v57);
			v59 = any(&v58);
			if v59 {
				v65 = lda_u32(v50, v58);
				v67 = ceq_r(v65, splat(8u32 as u32));
				v68 = and_r(v58, v67);
				v69 = bsl_r(v68, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v70 = orr_r(v57, v68);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v71, a0, v47);
						v77 = ceq_r(v75, splat(0u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v84 = lda_u32(add64(a0, splat64(488u64 as u64)), v78);
							v89 = lda_u32(add64(a0, cat_w(add_r(v84, mul_r(splat(4u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v78);
							v93 = lda_u32(add64(a0, cat_w(add_r(v89, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v78);
							v96 = v93;
							break 'b10;
						} else {
							v96 = splat(v12 as u32);
							break 'b10;
						}
					}
					'b15: {
						v97 = any(&v79);
						if v97 {
							'b16: {
								v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v79);
								v103 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, a1, v102);
								v104 = bsl_r(v79, v103, splat(4294967295u32 as u32));
								v105 = ceq_r(v104, splat(4294967295u32 as u32));
								v106 = v105;
								v107 = bic_r(v79, v106);
								v108 = any(&v107);
								if v108 {
									v124 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
									v126 = bsl_r(v107, ceq_r(v124, splat(4294967295u32 as u32)), v105);
									v129 = v126;
									break 'b16;
								} else {
									v129 = v105;
									break 'b16;
								}
							}
							v130 = v129;
							v131 = and_r(v79, v130);
							v132 = bsl_r(v131, splat(4294967293u32 as u32), v69);
							v133 = orr_r(v70, v131);
							v134 = bic_r(v79, v133);
							v135 = any(&v134);
							if v135 {
								v143 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v134);
								v144 = bsl_r(v134, v143, v96);
								(v111, v112, v113, v114) = (v133, v144, v132, v104);
								break 'b15;
							} else {
								(v111, v112, v113, v114) = (v133, v96, v132, v104);
								break 'b15;
							}
						} else {
							(v111, v112, v113, v114) = (v70, v96, v69, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v115 = bic_r(v71, v111);
					v116 = any(&v115);
					if v116 {
						v147 = ceq_r(v112, splat(4294967295u32 as u32));
						v148 = v147;
						v149 = bic_r(v115, v148);
						v153 = orr_r(v147, cne_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v154 = and_r(v115, v153);
						v155 = bsl_r(v154, splat(4294967295u32 as u32), v113);
						v156 = orr_r(v111, v154);
						v157 = bic_r(v115, v156);
						v158 = any(&v157);
						if v158 {
							'b25: {
								v161 = cne_r(v114, splat(4294967295u32 as u32));
								v162 = v161;
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									v170 = lda_u32(add64(a0, cat_w(add_r(v48, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v163);
									v173 = bsl_r(v163, cne_r(and_r(v170, splat(16777216u32 as u32)), splat(0u32 as u32)), v161);
									v176 = v173;
									break 'b25;
								} else {
									v176 = v161;
									break 'b25;
								}
							}
							'b30: {
								v177 = v176;
								v178 = and_r(v157, v177);
								v179 = any(&v178);
								if v179 {
									'b31: {
										v187 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v178);
										v189 = ceq_r(v187, splat(4294967295u32 as u32));
										v190 = bic_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v205 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v187), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v190);
											v206 = bsl_r(v190, v205, splat(4294967295u32 as u32));
											v209 = v206;
											break 'b31;
										} else {
											v209 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v210 = ceq_r(v209, splat(4294967295u32 as u32));
									v211 = v210;
									v212 = bic_r(v178, v211);
									v216 = orr_r(v210, cne_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v217 = and_r(v178, v216);
									v218 = bsl_r(v217, splat(4294967292u32 as u32), v155);
									v219 = orr_r(v156, v217);
									(v194, v195) = (v219, v218);
									break 'b30;
								} else {
									(v194, v195) = (v156, v155);
									break 'b30;
								}
							}
							v196 = bic_r(v157, v194);
							v197 = any(&v196);
							if v197 {
								v222 = bsl_r(v196, and_r(v112, splat(7)), v195);
								v63 = v222;
								break 'b5;
							} else {
								v63 = v195;
								break 'b5;
							}
						} else {
							v63 = v155;
							break 'b5;
						}
					} else {
						v63 = v113;
						break 'b5;
					}
				} else {
					v63 = v69;
					break 'b5;
				}
			} else {
				v63 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v61 = idfa923f27bfe9909(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, v27, v32, a3, a4, a5);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3649891c73247cb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i561b1cb7dcae4695(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = ia0c7eaf21e3f0f19(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if36b4994de45e878(cx: Cx) {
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
	id6321c005b39f43e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

