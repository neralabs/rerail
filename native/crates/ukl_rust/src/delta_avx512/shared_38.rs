//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i502098d3a8d073bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = ic00710aef47c5232(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i0b3f3763e64f15f2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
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
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i8b76429333d35863(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_add64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50497a26ff2d7b9e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	v1 = k;
	v7 = a0.wrapping_add(((a1 as u64)));
	v8 = { let a = [(v7 as u64); 16]; let xs = words1(a2); let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	v11 = clt_r(add_r(v8, a2), v8);
	v12 = and_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		{ let b = bits(&v12); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v7.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		return ;
	} else {
		return ;
	}
}

/// `po_admitted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i504f6f831bafae7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v54: R<1>;
	let mut v61: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v105: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i99b264e381d3426b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla(cx.fp as u64 + 10240, 368);
			v46 = fla(cx.fp as u64 + 22016, 368);
			ib5c2f4212633805f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64 + 66560);
			cpy(at((cx.fp as u64 + 22016), iota(0), 368), [(v48 as u64); 16], &v35, 368);
			cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v35, 368);
			v51 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59, v60) = (v35, v51, v34, splat(v18 as u32), splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v61 = any(&v56);
					if v61 {
						v69 = cne_r(v57, splat(4294967295u32 as u32));
						v70 = and_r(v56, v69);
						v71 = any(&v70);
						if v71 {
							'b17: {
								v74 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v70, a0, v20, v57, 2u32);
								v76 = ne64(v74, v38);
								v77 = and_r(v70, v76);
								v78 = bic_r(v70, v77);
								v79 = bic_r(v78, v58);
								v80 = any(&v79);
								if v80 {
									'b18: {
										v83 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 3u32);
										v84 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 4u32);
										v85 = eq64(v83, splat64(v41 as u64));
										v86 = eq64(v83, splat64(v44 as u64));
										v87 = v86;
										v88 = and_r(v79, v87);
										v89 = bic_r(v79, v87);
										v90 = any(&v88);
										if v90 {
											v99 = iceef1de320b5ca98(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v88, a0, a1, v84, a3);
											v101 = bsl_r(v88, and_r(v99, splat(1)), v59);
											v104 = v101;
											break 'b18;
										} else {
											v104 = v59;
											break 'b18;
										}
									}
									'b23: {
										v105 = any(&v89);
										if v105 {
											v107 = i20eea73e1cb2f4ec(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v89, a0, a1, a2, a3, true, v85, v84);
											v109 = bsl_r(v89, and_r(v107, splat(1)), v104);
											v112 = v109;
											break 'b23;
										} else {
											v112 = v104;
											break 'b23;
										}
									}
									v113 = cne_r(v112, R([vdupq_n_u32(0); 1]));
									v114 = i20eea73e1cb2f4ec(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, a1, a2, a3, false, v85, v84);
									v116 = orr_r(v114, and_r(v86, v113));
									v119 = and_r(ceq_r(v113, R([vdupq_n_u32(0); 1])), v116);
									v120 = and_r(v79, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v60);
									v122 = orr_r(v58, v120);
									(v93, v94, v95) = (v122, v112, v121);
									break 'b17;
								} else {
									(v93, v94, v95) = (v58, v59, v60);
									break 'b17;
								}
							}
							v96 = bic_r(v70, v93);
							v97 = any(&v96);
							if v97 {
								v124 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v96, v45);
								v125 = bsl_r(v96, v124, v57);
								(v56, v57, v58, v59, v60) = (v96, v125, v93, v94, v95);
								continue 'l6;
							} else {
								(v63, v64) = (v93, v95);
								break 'b12;
							}
						} else {
							(v63, v64) = (v58, v60);
							break 'b12;
						}
					} else {
						(v63, v64) = (v58, v60);
						break 'b12;
					}
				}
				v65 = bic_r(v35, v63);
				v66 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v64);
				v54 = v66;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i505550f009935006(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, a1);
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, a1, v17);
			(v27, v28, v29, v30) = (v1, v16, splat(v7 as u32), v16);
			'l3: loop {
				v31 = any(&v27);
				if v31 {
					v34 = clt_r(v28, v21);
					v35 = and_r(v27, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = cne_r(v28, a2);
							v40 = v39;
							v41 = and_r(v35, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i13f6ae8fd782c2d7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v28, a2);
								v46 = bsl_r(v41, v45, v39);
								v49 = v46;
								break 'b11;
							} else {
								v49 = v39;
								break 'b11;
							}
						}
						v50 = v49;
						v51 = and_r(v35, v50);
						v52 = bic_r(v35, v50);
						v54 = bsl_r(v52, splat(0u32 as u32), bsl_r(v51, splat(1u32 as u32), v29));
						v56 = bsl_r(v35, add_r(v30, v54), v30);
						if v36 {
							v59 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29, v30) = (v35, v59, v54, v56);
							continue 'l3;
						} else {
							v25 = v56;
							break 'b4;
						}
					} else {
						v25 = v30;
						break 'b4;
					}
				} else {
					v25 = v30;
					break 'b4;
				}
			}
		} else {
			v23 = i1b21656e8074bc51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `sha_block`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50613d66753a711f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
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
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v277: R<2>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v347: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v377: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v464: u32;
	let mut v439: u32;
	let mut v442: u32;
	let mut v445: u32;
	let mut v448: u32;
	let mut v451: u32;
	let mut v454: u32;
	let mut v457: u32;
	let mut v460: u32;
	v11 = k;
	v82 = 0u32;
	v106 = (cx.fp as u64 + 1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64 + 1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64 + 1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64 + 1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64 + 1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64 + 1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64 + 1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64 + 1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64 + 1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64 + 1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64 + 1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64 + 1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64 + 1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64 + 1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64 + 1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64 + 1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64 + 1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64 + 1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64 + 1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64 + 1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64 + 1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64 + 1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64 + 1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64 + 1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64 + 1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64 + 1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64 + 1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64 + 1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64 + 1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64 + 1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64 + 1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64 + 1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64 + 1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64 + 1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64 + 1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64 + 1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64 + 1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64 + 1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64 + 1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64 + 1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64 + 1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64 + 1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64 + 1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64 + 1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64 + 1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64 + 1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64 + 1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64 + 1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64 + 1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64 + 1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64 + 1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64 + 1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64 + 1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64 + 1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64 + 1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64 + 1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64 + 1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64 + 1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64 + 1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64 + 1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64 + 1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64 + 1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64 + 1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64 + 1532);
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
					v260 = add_r(a2, splat(v255 as u32));
					v263 = ld_u8(base_on(&v258, 0u64.wrapping_add((a1 as u64))), ix_on(v258, v260), 1);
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
			v277 = fla(cx.fp as u64 + 9472, 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			{ let i = words1(iota(0)); stj_u32(v11, v275, |j| (((cx.fp as u64 + 9472).wrapping_add((v279 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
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
				v301 = fla(cx.fp as u64 + 9528, 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v304 = fla(cx.fp as u64 + 9532, 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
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
				v314 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64 + 9472).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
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
			v360 = a0.wrapping_add(0u64);
			v361 = (((v360 as u64)) as *const u32).read_unaligned();
			v362 = a0.wrapping_add(4u64);
			v363 = (((v362 as u64)) as *const u32).read_unaligned();
			v364 = a0.wrapping_add(8u64);
			v365 = (((v364 as u64)) as *const u32).read_unaligned();
			v366 = a0.wrapping_add(12u64);
			v367 = (((v366 as u64)) as *const u32).read_unaligned();
			v368 = a0.wrapping_add(16u64);
			v369 = (((v368 as u64)) as *const u32).read_unaligned();
			v370 = a0.wrapping_add(20u64);
			v371 = (((v370 as u64)) as *const u32).read_unaligned();
			v372 = a0.wrapping_add(24u64);
			v373 = (((v372 as u64)) as *const u32).read_unaligned();
			v374 = a0.wrapping_add(28u64);
			v375 = (((v374 as u64)) as *const u32).read_unaligned();
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (splat(v369 as u32), splat(v371 as u32), splat(v373 as u32), splat(v375 as u32), 0u32, splat(v361 as u32), splat(v363 as u32), splat(v365 as u32), splat(v367 as u32));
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
					v417 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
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
				v439 = (((v360 as u64)) as *const u32).read_unaligned();
				(((v360 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v439 as u32), v437))[last(&v11)] as u32));
				v442 = (((v362 as u64)) as *const u32).read_unaligned();
				(((v362 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v442 as u32), v390))[last(&v11)] as u32));
				v445 = (((v364 as u64)) as *const u32).read_unaligned();
				(((v364 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v445 as u32), v391))[last(&v11)] as u32));
				v448 = (((v366 as u64)) as *const u32).read_unaligned();
				(((v366 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v448 as u32), v392))[last(&v11)] as u32));
				v451 = (((v368 as u64)) as *const u32).read_unaligned();
				(((v368 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v451 as u32), v435))[last(&v11)] as u32));
				v454 = (((v370 as u64)) as *const u32).read_unaligned();
				(((v370 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v454 as u32), v385))[last(&v11)] as u32));
				v457 = (((v372 as u64)) as *const u32).read_unaligned();
				(((v372 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v457 as u32), v386))[last(&v11)] as u32));
				v460 = (((v374 as u64)) as *const u32).read_unaligned();
				(((v374 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v460 as u32), v387))[last(&v11)] as u32));
				return ;
			}
		}
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i506f08d47b7b4e77(cx: Cx) {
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
	ie11ddf742cee5fa1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50963d3e1ad0513b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25700, 104);
	v75 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v76 = fla(cx.fp as u64 + 25696, 104);
	v77 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(mul_r(v75, v77), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50976ba8df52d266(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v109: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v181: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v190: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v133: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v333: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v176: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v228: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v357: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v274: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v261: R<1>;
	let mut v282: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v300: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v28 = (l64(a0)[first(&v6)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<1, 2>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v56 = add64(a0, splat64(340u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 1]))), v6);
			sta_u32(v56, v6, (lo::<1, 2>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 1]))), v70);
				v84 = lo::<1, 2>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v113);
									v122 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v156);
										v165 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(304u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words1(v186)[first(&v206)] as u32);
								v211 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 1]))), v104);
					v200 = lo::<1, 2>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<1, 2>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 1]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = i59d985b2180a3e7c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 1]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = i59d985b2180a3e7c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(332u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = i59d985b2180a3e7c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = i59d985b2180a3e7c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(332u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i4184a43288870cf3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b13ff54919098f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c6255db7de3360(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = a4.wrapping_mul(16u32);
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v12 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v12 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), splat(v12 as u32));
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, splat(v12 as u32)), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), splat(a4 as u32));
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, splat(a4 as u32)), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i4e31a338fe3b5415(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, splat(a4 as u32)), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e0d6b016e690df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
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
				v124 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v125 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(8u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				i4409db83efe9329f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 1u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i536c2072f0882a9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5117e73148cef263(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: i64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v230: R<2>;
	let mut v234: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v251: u64;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v3 = k;
	v7 = 0u32;
	v12 = 0i64;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = add64(a0, splat64(340u64 as u64));
			v30 = lda_u32(v29, v3);
			v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v30); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v32 = lda_u32(v29, v3);
			v34 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
			v35 = lda_u32(v29, v3);
			v37 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
			v38 = fla(cx.fp as u64 + 12544, 32);
			v39 = add64(a0, splat64(248u64 as u64));
			v40 = fla(cx.fp as u64 + 13568, 32);
			v41 = (l64(v39)[first(&v3)] as u64);
			v43 = eq64(v39, splat64(v41 as u64));
			v44 = bic_r(v3, v43);
			v45 = any(&v44);
			if v45 {
				i630d5b4cd364b587(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v39, v37, v34);
				v50 = fla(cx.fp as u64 + 27136, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 27136), iota(0), 32), &v3, 32);
				break 'b5;
			} else {
				i07baecfd5bc39d7d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v41, v37, v34);
				v54 = fla(cx.fp as u64 + 27136, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 27136), iota(0), 32), &v3, 32);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v3, 32);
		v58 = mul_r(v31, splat(128u32 as u32));
		v59 = fla(cx.fp as u64 + 12564, 32);
		v60 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
		v61 = add_r(v58, splat(128u32 as u32));
		v63 = clt_r(v60, v61);
		v64 = bic_r(v3, v63);
		v65 = bsl_r(v64, v61, v60);
		v67 = cge_r(v58, v65);
		v68 = and_r(v3, v67);
		v69 = bic_r(v3, v68);
		v70 = any(&v69);
		if v70 {
			'b10: {
				v72 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v69, a0, v38, splat(0u32 as u32));
				v73 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v75 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v69, a0, v38, sub_r(v73, splat(1u32 as u32)));
				v76 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v77 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v69, v72, v75, v76);
				v78 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v80 = cgt_r(v58, splat(0u32 as u32));
				v81 = and_r(v69, v80);
				v82 = bic_r(v69, v80);
				v83 = any(&v81);
				if v83 {
					v87 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v81, a0, v38, sub_r(v58, splat(1u32 as u32)));
					v90 = v87;
					break 'b10;
				} else {
					v90 = splat64(v12 as u64);
					break 'b10;
				}
			}
			v91 = bsl_w(v82, splat64((0i64 as i64) as u64), v90);
			v92 = fla(cx.fp as u64 + 16384, 16);
			v93 = fla(cx.fp as u64 + 22016, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 22016)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 22024, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 22024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v98 = fla(cx.fp as u64 + 22528, 16);
			cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			v100 = fla(cx.fp as u64 + 16896, 16);
			cpy(at((cx.fp as u64 + 16896), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 16384), iota(0), 16), at((cx.fp as u64 + 16896), iota(0), 16), &v69, 16);
			v103 = fla(cx.fp as u64 + 17408, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(0u64 as u64), |j| (((cx.fp as u64 + 22016)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v69, splat64(v78 as u64), |j| (((cx.fp as u64 + 22024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			v107 = fla(cx.fp as u64 + 17920, 16);
			cpy(at((cx.fp as u64 + 17920), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 17408), iota(0), 16), at((cx.fp as u64 + 17920), iota(0), 16), &v69, 16);
			(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v69, v58, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v78 as u64), splat64(v12 as u64), v91, splat(v7 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v120 = any(&v111);
					if v120 {
						v179 = clt_r(v112, v65);
						v180 = and_r(v111, v179);
						v181 = any(&v180);
						if v181 {
							'b19: {
								v184 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, a0, v38, v112);
								v186 = lt64s(v184, v113);
								v187 = and_r(v180, v186);
								v188 = bic_r(v180, v186);
								v190 = bsl_w(v188, v113, bsl_w(v187, v184, v114));
								v191 = bsl_w(v180, v190, v113);
								v193 = lt64s(v115, v184);
								v194 = and_r(v180, v193);
								v195 = bic_r(v180, v193);
								v197 = bsl_w(v195, v115, bsl_w(v194, v184, v116));
								v198 = bsl_w(v180, v197, v115);
								v199 = ceq_r(v112, splat(0u32 as u32));
								v202 = orr_r(v199, ne64(v184, v117));
								v203 = and_r(v180, v202);
								v204 = bic_r(v180, v202);
								v206 = bsl_r(v204, splat(0u32 as u32), bsl_r(v203, splat(1u32 as u32), v118));
								v208 = bsl_r(v180, add_r(v119, v206), v119);
								v209 = bsl_w(v180, v184, v117);
								v210 = fla(cx.fp as u64 + 19200, 16);
								v211 = fla(cx.fp as u64 + 19712, 16);
								i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, v184, v72, v112, v77);
								v213 = fla(cx.fp as u64 + 26624, 16);
								cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 26624), iota(0), 16), &v180, 16);
								cpy(at((cx.fp as u64 + 19200), iota(0), 16), at((cx.fp as u64 + 19712), iota(0), 16), &v180, 16);
								v216 = fla(cx.fp as u64 + 20224, 16);
								v217 = (l64(v92)[first(&v180)] as u64);
								v219 = eq64(v92, splat64(v217 as u64));
								v220 = bic_r(v180, v219);
								v221 = (l64(v210)[first(&v180)] as u64);
								v223 = eq64(v210, splat64(v221 as u64));
								v224 = bic_r(v180, v223);
								v225 = orr_r(v220, v224);
								v226 = any(&v225);
								if v226 {
									ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, v92, v210);
									v230 = fla(cx.fp as u64 + 23552, 16);
									cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23552), iota(0), 16), &v180, 16);
									break 'b19;
								} else {
									i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, v217, v221);
									v234 = (cx.fp as u64 + 23552);
									cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v234 as u64); 16], &v180, 16);
									break 'b19;
								}
							}
							'b22: {
								cpy(at((cx.fp as u64 + 16384), iota(0), 16), at((cx.fp as u64 + 20224), iota(0), 16), &v180, 16);
								v238 = fla(cx.fp as u64 + 20736, 16);
								v239 = (l64(v103)[first(&v180)] as u64);
								v241 = eq64(v103, splat64(v239 as u64));
								v242 = bic_r(v180, v241);
								v243 = orr_r(v242, v224);
								v244 = any(&v243);
								if v244 {
									i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, v103, v210);
									v247 = fla(cx.fp as u64 + 23552, 16);
									cpy(at((cx.fp as u64 + 20736), iota(0), 16), at((cx.fp as u64 + 23552), iota(0), 16), &v180, 16);
									break 'b22;
								} else {
									iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v180, v239, v221);
									v251 = (cx.fp as u64 + 23552);
									cpy(at((cx.fp as u64 + 20736), iota(0), 16), [(v251 as u64); 16], &v180, 16);
									break 'b22;
								}
							}
							cpy(at((cx.fp as u64 + 17408), iota(0), 16), at((cx.fp as u64 + 20736), iota(0), 16), &v180, 16);
							v255 = bic_r(v180, v68);
							v256 = any(&v255);
							if v256 {
								v259 = bsl_r(v255, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v255, v259, v191, v190, v198, v197, v209, v206, v208);
								continue 'l11;
							} else {
								(v122, v123, v124) = (v191, v198, v208);
								break 'b16;
							}
						} else {
							(v122, v123, v124) = (v113, v115, v119);
							break 'b16;
						}
					} else {
						(v122, v123, v124) = (v113, v115, v119);
						break 'b16;
					}
				}
				v125 = fla(cx.fp as u64 + 22016, 104);
				cpy(at((cx.fp as u64 + 22016), iota(0), 104), l64(v39), &v69, 104);
				v127 = fla(cx.fp as u64 + 22060, 104);
				v128 = ld_u32(((cx.fp as u64 + 22060)) as *const u8, iota(0), 104);
				v130 = add_r(mul_r(splat(2u32 as u32), v37), v34);
				v131 = fla(cx.fp as u64 + 22108, 104);
				v132 = ld_u32(((cx.fp as u64 + 22108)) as *const u8, iota(0), 104);
				v136 = add_r(v128, mul_r(add_r(mul_r(v130, v132), v31), splat(64u32 as u32)));
				v137 = lda_u64(v39, v69);
				sta_u64(add64(v137, cat_w(v136, R([vdupq_n_u32(0); 1]))), v69, v122);
				v141 = lda_u64(v39, v69);
				sta_u64(add64(v141, cat_w(add_r(v136, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v123);
				v146 = lda_u64(v39, v69);
				v149 = add64(v146, cat_w(add_r(v136, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
				v150 = ld_u64(((cx.fp as u64 + 16384)) as *const u8, iota(0), 16);
				sta_u64(v149, v69, v150);
				v152 = lda_u64(v39, v69);
				v155 = add64(v152, cat_w(add_r(v136, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v156 = fla(cx.fp as u64 + 16392, 16);
				v157 = ld_u64(((cx.fp as u64 + 16392)) as *const u8, iota(0), 16);
				sta_u64(v155, v69, v157);
				v159 = lda_u64(v39, v69);
				v162 = add64(v159, cat_w(add_r(v136, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
				v163 = ld_u64(((cx.fp as u64 + 17408)) as *const u8, iota(0), 16);
				sta_u64(v162, v69, v163);
				v165 = lda_u64(v39, v69);
				v168 = add64(v165, cat_w(add_r(v136, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
				v169 = fla(cx.fp as u64 + 17416, 16);
				v170 = ld_u64(((cx.fp as u64 + 17416)) as *const u8, iota(0), 16);
				sta_u64(v168, v69, v170);
				v172 = lda_u64(v39, v69);
				sta_u32(add64(v172, cat_w(add_r(v136, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v124);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i69c67f57abc414ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1);
		return ;
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5118b47317156422(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51355a7becee6073(cx: Cx, k: R<1>, a0: u64) {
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
				v21 = { let a = [(a0 as u64); 16]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51467cab82ad1503(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5148f7c6ee8662f5(cx: Cx) {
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
	ia6a4f379f7e55031(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5166e465c0175283(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iadfc126296e92f25(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5171ea81ac65fa0b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v39: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37, v38) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
			'l3: loop {
				'b9: {
					v39 = any(&v34);
					if v39 {
						v47 = cle_r(v35, v28);
						v48 = and_r(v34, v47);
						v49 = any(&v48);
						if v49 {
							v52 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v48, a0, a1, v35);
							v56 = lda_u32(add64(a0, cat_w(add_r(v52, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v48);
							v57 = bsl_r(v48, v56, v36);
							v59 = ceq_r(v57, a2);
							v60 = and_r(v48, v59);
							v61 = bsl_r(v60, v52, v37);
							v62 = orr_r(v38, v60);
							v63 = bic_r(v48, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37, v38) = (v63, v68, v57, v61, v62);
								continue 'l3;
							} else {
								(v41, v42) = (v62, v61);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v32 = v44;
				break 'b4;
			}
		} else {
			v30 = i38d5a6a6563e2010(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5175c62cfe49746e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v16: i32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v70: u32;
	v0 = k;
	v16 = 0i32;
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		'b6: {
			if ((0u32 < a4)) {
				(v30, v31) = (0u32, splat(v16 as u32));
				'l5: loop {
					v32 = v30.wrapping_mul(776u32);
					v33 = add_r(a2, splat(v32 as u32));
					v34 = add_r(v33, splat(0u32 as u32));
					v36 = add64(splat64(a0 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
					v39 = add64(a3, splat64((((v30 as u64)).wrapping_mul(4u64)) as u64));
					v40 = lda_u32(v39, v0);
					{ let i = words1(v34); stj_u32(v0, and_r(v40, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v43 = add_r(v33, splat(4u32 as u32));
					v45 = add64(splat64(a0 as u64), cat_w(v43, R([vdupq_n_u32(0); 1])));
					v46 = lda_u32(v39, v0);
					v48 = ceq_r(v46, splat(65540u32 as u32));
					v49 = and_r(v0, v48);
					v50 = bic_r(v0, v48);
					v53 = bsl_r(v50, splat((0i64 as i32) as u32), bsl_r(v49, splat(((2147483648u32 as i32)) as u32), v31));
					{ let i = words1(v43); stj_u32(v0, v53, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v55 = any(&v0);
					if v55 {
						v70 = v30.wrapping_add(1u32);
						if v55 {
							if ((v70 < a4)) {
								(v30, v31) = (v70, v53);
								continue 'l5;
							} else {
								break 'b6;
							}
						} else {
							break 'b6;
						}
					} else {
						break 'b6;
					}
				}
			} else {
				break 'b6;
			}
		}
		v57 = add_r(a1, splat(8u32 as u32));
		{ let i = words1(v57); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v61 = add_r(a1, splat(20u32 as u32));
		{ let i = words1(v61); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
		return ;
	} else {
		i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, a2, v20, a4, a5);
		return ;
	}
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a246463aa5d22e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i5dc9819e83dc0f9a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		icb5ce5918d7e3ffd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `order_fences_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a88699daca2e2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	v6 = fla(cx.fp as u64 + 7424, 144);
	v7 = fla(cx.fp as u64 + 12032, 144);
	i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla(cx.fp as u64 + 7560, 144);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla(cx.fp as u64 + 7536, 144);
	v20 = ld_u32(((cx.fp as u64 + 7536)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

