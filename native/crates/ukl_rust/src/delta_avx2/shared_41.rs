//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fc3a454598b545a(cx: Cx) {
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
	i6639e4aacc353dfe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fdd5096abb6bd3a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(splat(v35 as u32), v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v47, a0, a1, splat(v35 as u32));
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = ib179d0c6e5b5bf04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ff6cb16fd1d6b56(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 176);
				v112 = fla((cx.fp as u64).wrapping_add(25600), 176);
				i84ff0fcbca102763(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v66, v69);
				v114 = fla((cx.fp as u64).wrapping_add(50176), 176);
				cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(50176), &v99, 176);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(25600), &v99, 176);
				v117 = (cx.fp as u64).wrapping_add(31232);
				v119 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v119);
				v121 = (cx.fp as u64).wrapping_add(37632);
				core::ptr::write_bytes((v121 as u64) as *mut u8, 0, 16);
				(((v121 as u64)) as *mut u64).write_unaligned(v120);
				v124 = (cx.fp as u64).wrapping_add(37640);
				v126 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64).wrapping_add(38400);
				core::ptr::copy((v121 as u64) as *const u8, (v128 as u64) as *mut u8, 16);
				v130 = (cx.fp as u64).wrapping_add(31744);
				core::ptr::copy((v128 as u64) as *const u8, (v130 as u64) as *mut u8, 16);
				core::ptr::copy((v130 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
				v133 = fla((cx.fp as u64).wrapping_add(32256), 56);
				v134 = fla((cx.fp as u64).wrapping_add(34048), 56);
				i7356b965a8fde6a1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v111, v80);
				v136 = fla((cx.fp as u64).wrapping_add(40960), 56);
				cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(40960), &v99, 56);
				cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(34048), &v99, 56);
				v139 = fla((cx.fp as u64).wrapping_add(32304), 56);
				v140 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32304)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v141 = v140;
				v142 = and_r(v99, v141);
				v143 = any(&v142);
				if v143 {
					v146 = i13b48a102f928e10(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v142, v133);
					v147 = ica0708117a000af1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v142, splat64(v117 as u64), v133, v146);
					v148 = bsl_r(v142, v147, splat(0u32 as u32));
					v150 = ceq_r(v148, splat(4294967295u32 as u32));
					v151 = and_r(v142, v150);
					v152 = fla((cx.fp as u64).wrapping_add(32305), 56);
					v153 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32305)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v154 = v153;
					v155 = bic_r(v151, v154);
					v157 = bsl_r(v151, bsl_r(v155, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v148);
					v160 = v157;
					break 'b13;
				} else {
					v160 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v161 = fla((cx.fp as u64).wrapping_add(32306), 56);
				v162 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32306)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v163 = v162;
				v164 = and_r(v99, v163);
				v165 = any(&v164);
				if v165 {
					v167 = add64(v133, splat64(24u64 as u64));
					v168 = i13b48a102f928e10(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v164, v167);
					v169 = ica0708117a000af1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v164, splat64(v117 as u64), v167, v168);
					v170 = bsl_r(v164, v169, splat(0u32 as u32));
					v172 = ceq_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v164, v172);
					v174 = bsl_r(v173, splat(4294967295u32 as u32), v170);
					v177 = v174;
					break 'b16;
				} else {
					v177 = splat(0u32 as u32);
					break 'b16;
				}
			}
			v179 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v179);
			v182 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v80));
			v183 = cat_w(v182, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v182); stj_u32(v99, v160, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v182); stj_u32(v99, v177, |j| ((0u64.wrapping_add(4u64).wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i900ebd2b889fef66(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v174: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v184: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v178: i64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v187: i64;
	let mut v190: i32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v338: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v201: u32;
	let mut v209: u32;
	let mut v217: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v213: u8;
	let mut v218: bool;
	let mut v349: R<1>;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v340: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v224: u64;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v372: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v222: bool;
	let mut v248: u32;
	let mut v251: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v237: u32;
	let mut v262: bool;
	let mut v260: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v268: u8;
	let mut v270: bool;
	let mut v273: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v295: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v257: u32;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v305: u32;
	let mut v306: i32;
	let mut v307: bool;
	let mut v310: bool;
	let mut v258: u32;
	let mut v277: bool;
	let mut v292: u32;
	let mut v283: u8;
	let mut v285: bool;
	let mut v288: bool;
	let mut v293: u32;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v324: u32;
	let mut v325: i32;
	let mut v326: bool;
	let mut v329: bool;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = a0.wrapping_add(184u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b36: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b36;
								} else {
									v114 = v102;
									break 'b36;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b29: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b29;
				} else {
					v134 = v88;
					break 'b29;
				}
			}
			'b49: {
				if v134 {
					v118 = v87;
					'l48: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b79: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b79;
								} else {
									v150 = v138;
									break 'b79;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l48;
							} else {
								v122 = v119;
								break 'b49;
							}
						} else {
							v122 = v119;
							break 'b49;
						}
					}
				} else {
					v122 = v87;
					break 'b49;
				}
			}
			'b70: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b70;
				} else {
					v157 = 0u32;
					break 'b70;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v176, v177) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v178 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v177);
							v181 = ((v176 ^ ((v178 as u64)))).wrapping_mul(15485907386658061715u64);
							v182 = any(&v6);
							if v182 {
								v201 = v177.wrapping_add(1u32);
								if v182 {
									if ((v201 < v75)) {
										(v176, v177) = (v181, v201);
										continue 'l24;
									} else {
										v184 = v181;
										break 'b25;
									}
								} else {
									v184 = v181;
									break 'b25;
								}
							} else {
								v184 = v181;
								break 'b25;
							}
						}
					} else {
						v184 = 2685821657736338717u64;
						break 'b25;
					}
				}
				'b42: {
					v187 = (((v76 & ((!0u32)))) as i64);
					v190 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
					v194 = (v187.wrapping_add((((v190 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v196 = (v184.wrapping_shr(56u64 as u32) as u32);
					if ((v73 < v72)) {
						v209 = v73;
						'l41: loop {
							'b63: {
								v213 = (((v29.wrapping_add(((v194.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v213 as u32)) == v196)) {
									v224 = (((v28 as u64)) as *const u64).read_unaligned();
									v225 = (((v45 as u64)) as *const u32).read_unaligned();
									v230 = (((v224.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(v209)) as u64))) as u64)) as *const u32).read_unaligned();
									v231 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v230, v75);
									if ((v231 == (0i64 as i32))) {
										v217 = v209;
										break 'b42;
									} else {
										break 'b63;
									}
								} else {
									break 'b63;
								}
							}
							v222 = any(&v6);
							if v222 {
								v237 = v209.wrapping_add(1u32);
								if v222 {
									if ((v237 < v72)) {
										v209 = v237;
										continue 'l41;
									} else {
										v217 = v72;
										break 'b42;
									}
								} else {
									v217 = v72;
									break 'b42;
								}
							} else {
								v217 = v72;
								break 'b42;
							}
						}
					} else {
						v217 = v72;
						break 'b42;
					}
				}
				v218 = any(&v6);
				if v218 {
					'b75: {
						if ((v217 < v72)) {
							'b86: {
								v248 = v217.wrapping_add(1u32);
								if v218 {
									'b92: {
										v262 = (v248 < v72);
										if v262 {
											v268 = (((v29.wrapping_add(((v194.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
											v270 = (((v268 as u32)) == v196);
											v273 = v270;
											break 'b92;
										} else {
											v273 = v262;
											break 'b92;
										}
									}
									if v273 {
										v257 = v248;
										'l101: loop {
											v258 = v257.wrapping_add(1u32);
											if v218 {
												'b110: {
													v277 = (v258 < v72);
													if v277 {
														v283 = (((v29.wrapping_add(((v194.wrapping_add(v258) as u64))) as u64)) as *const u8).read_unaligned();
														v285 = (((v283 as u32)) == v196);
														v288 = v285;
														break 'b110;
													} else {
														v288 = v277;
														break 'b110;
													}
												}
												if v288 {
													v257 = v258;
													continue 'l101;
												} else {
													v260 = v258;
													break 'b86;
												}
											} else {
												v260 = v258;
												break 'b86;
											}
										}
									} else {
										v260 = v248;
										break 'b86;
									}
								} else {
									v260 = v248;
									break 'b86;
								}
							}
							if v218 {
								'b102: {
									v295 = (v260 > v248);
									if v295 {
										v298 = v260.wrapping_sub(1u32);
										v299 = (((v28 as u64)) as *const u64).read_unaligned();
										v300 = (((v45 as u64)) as *const u32).read_unaligned();
										v305 = (((v299.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *const u32).read_unaligned();
										v306 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v305, v75);
										v307 = (v306 != (0i64 as i32));
										v310 = v307;
										break 'b102;
									} else {
										v310 = v295;
										break 'b102;
									}
								}
								if v310 {
									v292 = v260;
									'l109: loop {
										v293 = v292.wrapping_sub(1u32);
										if v218 {
											'b117: {
												v314 = (v293 > v248);
												if v314 {
													v317 = v293.wrapping_sub(1u32);
													v318 = (((v28 as u64)) as *const u64).read_unaligned();
													v319 = (((v45 as u64)) as *const u32).read_unaligned();
													v324 = (((v318.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(v317)) as u64))) as u64)) as *const u32).read_unaligned();
													v325 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v324, v75);
													v326 = (v325 != (0i64 as i32));
													v329 = v326;
													break 'b117;
												} else {
													v329 = v314;
													break 'b117;
												}
											}
											if v329 {
												v292 = v293;
												continue 'l109;
											} else {
												v251 = v293;
												break 'b75;
											}
										} else {
											v251 = v293;
											break 'b75;
										}
									}
								} else {
									v251 = v260;
									break 'b75;
								}
							} else {
								v251 = v260;
								break 'b75;
							}
						} else {
							v251 = v217;
							break 'b75;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v217);
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v251);
					(v172, v173) = (v12, v6);
					break 'b13;
				} else {
					(v172, v173) = (v6, v12);
					break 'b13;
				}
			} else {
				(v172, v173) = (v6, v12);
				break 'b13;
			}
		} else {
			(v172, v173) = (v6, v12);
			break 'b13;
		}
	}
	v174 = any(&v172);
	if v174 {
		(v335, v336, v337) = (v172, splat(v73 as u32), splat(v72 as u32));
		'l26: loop {
			'b45: {
				v338 = any(&v335);
				if v338 {
					v343 = clt_r(v336, v337);
					v344 = and_r(v335, v343);
					v345 = any(&v344);
					if v345 {
						v349 = R(core::array::from_fn(|r| vshlq_u32(add_r(v336, v337).0[r], vdupq_n_s32(-1))));
						v351 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v28 as u64)) as *const u64).read_unaligned();
						v353 = (((v45 as u64)) as *const u32).read_unaligned();
						v355 = add_r(splat(v353 as u32), mul_r(splat(4u32 as u32), v349));
						v358 = ld_u32((0u64.wrapping_add((v352 as u64))) as *const u8, ix_on(v344, v355), 1);
						v359 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v344, splat64(a0 as u64), splat64(v28 as u64), v358, splat(v351 as u32));
						v361 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v362 = and_r(v344, v361);
						v363 = bic_r(v344, v361);
						v365 = bsl_r(v362, add_r(v349, splat(1u32 as u32)), v336);
						v366 = bsl_r(v363, v349, v337);
						v367 = bic_r(v344, v173);
						(v335, v336, v337) = (v367, v365, v366);
						continue 'l26;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			v340 = bic_r(v172, v173);
			(v370, v371) = (v340, v336);
			'l56: loop {
				'b78: {
					v372 = any(&v370);
					if v372 {
						'b87: {
							v379 = clt_r(v371, splat(v39 as u32));
							v380 = v379;
							v381 = and_r(v370, v380);
							v382 = any(&v381);
							if v382 {
								v386 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v387 = (((v28 as u64)) as *const u64).read_unaligned();
								v388 = (((v45 as u64)) as *const u32).read_unaligned();
								v390 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), v371));
								v393 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v381, v390), 1);
								v394 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v381, splat64(a0 as u64), splat64(v28 as u64), v393, splat(v386 as u32));
								v396 = bsl_r(v381, ceq_r(v394, splat((0i64 as i32) as u32)), v379);
								v399 = v396;
								break 'b87;
							} else {
								v399 = v379;
								break 'b87;
							}
						}
						v400 = v399;
						v401 = and_r(v370, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v371, splat(1u32 as u32)), v371);
							v406 = bic_r(v401, v173);
							(v370, v371) = (v406, v405);
							continue 'l56;
						} else {
							break 'b78;
						}
					} else {
						break 'b78;
					}
				}
				if any(&v340) { (((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v336)[last(&v340)] as u32)); }
				if any(&v340) { (((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v340)] as u32)); }
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90ae1411609ce249(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90b1dbacfac953bf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(37120), 368);
	v8 = fla((cx.fp as u64).wrapping_add(48896), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(90624), 368);
	cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(37424), 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(37400), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(37384), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(60928), 368);
	cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v25 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v6);
	return v25;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cf8c651967c395(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90e282520988ad74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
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
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i06384c6d80f73bdf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44).wrapping_mul(v46);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9136e0b9ec5ed93e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i916605a68375418b(cx: Cx) {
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
	ic9ef215155731919(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d507965a3a8646(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v74: R<1>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(8960), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(40704), 368);
					v34 = fla((cx.fp as u64).wrapping_add(52480), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v24, a0, v32);
						v43 = fla((cx.fp as u64).wrapping_add(94208), 368);
						cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					} else {
						i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v24, v35, v32);
						v47 = fla((cx.fp as u64).wrapping_add(94208), 368);
						cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v24, 368);
				v51 = fla((cx.fp as u64).wrapping_add(41008), 368);
				{ let i = words1(iota(0)); stj_u32(v24, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v53 = fla((cx.fp as u64).wrapping_add(40984), 368);
				{ let i = words1(iota(0)); stj_u64(v24, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v55 = fla((cx.fp as u64).wrapping_add(40968), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v57 = fla((cx.fp as u64).wrapping_add(40976), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v59 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v24, 368);
				v61 = fla((cx.fp as u64).wrapping_add(20736), 368);
				cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v24, 368);
				cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v24, 368);
				v64 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v24, v31);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v82, v67);
									v84 = fla((cx.fp as u64).wrapping_add(40192), 80);
									v85 = (l64(a0)[first(&v78) & 7] as u64);
									v87 = eq64(a0, splat64(v85 as u64));
									v88 = bic_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v83);
										v93 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									} else {
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v85, v83);
										v97 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									}
								}
								'b20: {
									v100 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v84, v67, splat(2u32 as u32));
									v101 = lda_u32(v19, v78);
									v102 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v101, v67);
									if v89 {
										i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, a0, v102);
										v105 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									} else {
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v85, v102);
										v109 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									}
								}
								'b23: {
									v112 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v78, v84, v67, splat(3u32 as u32));
									v113 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v114 = v113;
									v115 = and_r(v78, v114);
									v116 = any(&v115);
									if v116 {
										v118 = lt64s(a4, v100);
										v119 = eq64(a4, v100);
										v124 = bsl_r(v115, ceq_r(orr_r(v118, and_r(v119, lt64s(a5, v112))), R([vdupq_n_u32(0); 1])), v113);
										v127 = v124;
										break 'b23;
									} else {
										v127 = v113;
										break 'b23;
									}
								}
								'b28: {
									v128 = v127;
									v129 = and_r(v78, v128);
									v130 = bic_r(v78, v129);
									v131 = bic_r(v130, v23);
									v132 = any(&v131);
									if v132 {
										'b29: {
											v134 = ceq_r(v68, splat(4294967295u32 as u32));
											v135 = v134;
											v136 = bic_r(v131, v135);
											v137 = any(&v136);
											if v137 {
												v146 = lt64s(v100, v69);
												v147 = eq64(v100, v69);
												v151 = bsl_r(v136, orr_r(v146, and_r(v147, lt64s(v112, v70))), v134);
												v154 = v151;
												break 'b29;
											} else {
												v154 = v134;
												break 'b29;
											}
										}
										v155 = v154;
										v156 = and_r(v131, v155);
										v157 = bsl_r(v156, v67, v68);
										v158 = bsl_w(v156, v100, v69);
										v159 = bsl_w(v156, v112, v70);
										(v140, v141, v142) = (v157, v158, v159);
										break 'b28;
									} else {
										(v140, v141, v142) = (v68, v69, v70);
										break 'b28;
									}
								}
								v143 = bic_r(v78, v23);
								v144 = any(&v143);
								if v144 {
									v161 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v143, v31);
									(v66, v67, v68, v69, v70) = (v143, v161, v140, v141, v142);
									continue 'l9;
								} else {
									v73 = v140;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i677d4373ac1876b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, a3, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91f4c2f8c83eb6d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923d1313348701ce(cx: Cx) {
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
	i7e529fc6d197d7fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9294c180346823da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	v8 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(53248);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v8, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v8, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v8, v100);
		v102 = bic_r(v8, v101);
		v103 = any(&v102);
		if v103 {
			v114 = (cx.fp as u64).wrapping_add(19968);
			v115 = (cx.fp as u64).wrapping_add(26880);
			iaed23c6a15af1a49(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v102, v55, v72);
			v117 = (cx.fp as u64).wrapping_add(51200);
			core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
			core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
			v121 = (((v69.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v102, v55, v121);
			v124 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v83));
			v127 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v102, v124), 1);
			v128 = add_r(v124, splat(4u32 as u32));
			v131 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v102, v128), 1);
			v133 = (((v122.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			(v136, v137, v138) = (v102, 0u32, v101);
			'l11: loop {
				v139 = any(&v136);
				if v139 {
					v142 = clt_r(splat(v137 as u32), v131);
					v143 = and_r(v136, v142);
					v144 = any(&v143);
					if v144 {
						'b18: {
							v149 = add_r(splat(v133 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(v137 as u32))));
							v152 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v143, v149), 1);
							v153 = idc6c634c94ebbe98(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v143, v114, v122, v83, v137, v152, 0u64, 0u32, false);
							v155 = cne_r(v153, splat(0u32 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								v160 = add_r(v124, splat(12u32 as u32));
								{ let i = words1(v160); stj_u32(v156, v153, |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v164 = orr_r(v138, v156);
								v167 = v164;
								break 'b18;
							} else {
								v167 = v138;
								break 'b18;
							}
						}
						v168 = bic_r(v143, v167);
						v169 = any(&v168);
						if v169 {
							v171 = v137.wrapping_add(1u32);
							(v136, v137, v138) = (v168, v171, v167);
							continue 'l11;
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

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i929e777dbe8331f3(cx: Cx) {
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
	if395b93e0a115bed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92a988d6252f51c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = ia1481975bc37a352(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = if94d05b8fe795ca1(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i93772844712ac6e2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92baad7e19270434(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92dfd8fb9f4af569(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i932933706886ed91(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9342813a9e713839(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: bool;
	let mut v23: bool;
	let mut v28: i64;
	let mut v26: i64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: i32;
	let mut v56: i32;
	let mut v61: i32;
	let mut v58: bool;
	let mut v59: i32;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v70: R<1>;
	let mut v71: bool;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = i72f6f69a3b805ec8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v17)) {
			v23 = false;
			break 'b3;
		} else {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v28 = (0i64 as i64);
					break 'b6;
				} else {
					v26 = idda4197ce97cd3db(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v16);
					v28 = v26;
					break 'b6;
				}
			}
			'b10: {
				if ((a1 != a2)) {
					(v31, v32, v33) = (a1, v10, v14);
					'l9: loop {
						'b13: {
							v34 = (cx.fp as u64).wrapping_add(9472);
							v35 = (cx.fp as u64).wrapping_add(12032);
							iafc944be096e2c34(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a0, v31);
							v37 = (cx.fp as u64).wrapping_add(24064);
							core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 80);
							core::ptr::copy((v35 as u64) as *const u8, (v34 as u64) as *mut u8, 80);
							v41 = (((v35.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v42 = (cx.fp as u64).wrapping_add(15360);
							core::ptr::copy((v34 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
							v44 = (cx.fp as u64).wrapping_add(15424);
							v45 = ((((v44 as u64)) as *const u8).read_unaligned() != 0);
							if v45 {
								v54 = i8bd7f2978d18cfbd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, a3, a4);
								v56 = (((v54 < (0i64 as i32))) as i32);
								v61 = v56;
								break 'b13;
							} else {
								v58 = ic3ee4e7dc23d6e88(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, v28, a4);
								v59 = (v58 as i32);
								v61 = v59;
								break 'b13;
							}
						}
						'b16: {
							if ((v61 != 0)) {
								v64 = orr_r(v32, v3);
								(v67, v68, v69) = (v64, v31, false);
								break 'b16;
							} else {
								(v67, v68, v69) = (v32, v41, v33);
								break 'b16;
							}
						}
						v70 = bic_r(v3, v67);
						v71 = any(&v70);
						if v71 {
							if ((v68 != a2)) {
								(v31, v32, v33) = (v68, v67, v69);
								continue 'l9;
							} else {
								(v47, v48) = (v67, v69);
								break 'b10;
							}
						} else {
							(v47, v48) = (v67, v69);
							break 'b10;
						}
					}
				} else {
					(v47, v48) = (v10, v14);
					break 'b10;
				}
			}
			v49 = bic_r(v3, v47);
			v50 = if any(&v49) { true } else { v48 };
			v23 = v50;
			break 'b3;
		}
	}
	return v23;
}

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i934d7ae62d1de20a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i802b13e23115af99(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i90ae1411609ce249(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<1, 2>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<1, 2>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<1, 2>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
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
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words1(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<1, 2>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words1(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words1(add_r((lo::<1, 2>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i936bf2d52c986620(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v14 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words1(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93772844712ac6e2(cx: Cx, k: R<1>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<1>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i938af4c1ed6633b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v140 = (((v136.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v145 = (v144 as u32);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v42;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v148 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v150);
						if v58 {
							v153 = v79.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v79 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93ad2a742071837f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	id7e2aa4f08b31237(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

