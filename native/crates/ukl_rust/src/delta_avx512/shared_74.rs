//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcfaf003b411f045(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v146: R<1>;
	let mut v158: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (l64(a0)[first(&v7)] as u64);
	v24 = eq64(a0, splat64(v22 as u64));
	v25 = bic_r(v7, v24);
	v26 = any(&v25);
	if v26 {
		v29 = cne_r(a3, splat(0u32 as u32));
		v30 = and_r(v7, v29);
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			(v38, v39, v40, v41, v42) = (v31, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
			'l5: loop {
				v43 = any(&v38);
				if v43 {
					v45 = lda_u32(a0, v38);
					v47 = clt_r(v39, v45);
					v48 = and_r(v38, v47);
					v49 = any(&v48);
					if v49 {
						'b12: {
							v55 = mul_r(v39, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v58 = add64(splat64(a1 as u64), mul64(cat_w(v55, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v59 = add64(v58, splat64(360u64 as u64));
							v60 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v48, v55), 4);
							v61 = cne_r(v60, splat(0u32 as u32));
							v62 = v61;
							v63 = bic_r(v48, v62);
							v64 = add64(v58, splat64(364u64 as u64));
							v65 = ld_u32(base_on(&v63, 0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)), ix_on(v63, v55), 4);
							v68 = bsl_r(v48, orr_r(v61, cne_r(v65, splat(0u32 as u32))), v40);
							v69 = v68;
							v70 = and_r(v48, v69);
							v71 = a2.wrapping_add(0u64);
							v72 = (((base_on(&v70, (v71 as u64)) as u64)) as *const u32).read_unaligned();
							v75 = and_r(v68, splat(if ((v72 == 0u32)) { u32::MAX } else { 0 }));
							v76 = and_r(v48, v75);
							v77 = any(&v76);
							if v77 {
								v80 = a2.wrapping_add(4u64);
								v82 = lda_u32(add64(a0, splat64(8u64 as u64)), v76);
								v83 = R(core::array::from_fn(|r| vshlq_u32(v82.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
								v84 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v76, v55), 4);
								v86 = cne_r(v84, splat(0u32 as u32));
								v87 = and_r(v76, v86);
								v88 = bic_r(v76, v86);
								v90 = bsl_r(v88, splat(0u32 as u32), bsl_r(v87, splat(1u32 as u32), v41));
								v91 = orr_r(v83, v90);
								v92 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)) as *const u8, ix_on(v76, v55), 4);
								v94 = cne_r(v92, splat(0u32 as u32));
								v95 = and_r(v76, v94);
								v96 = bic_r(v76, v94);
								v98 = bsl_r(v96, splat(0u32 as u32), bsl_r(v95, splat(2u32 as u32), v42));
								(((v80 as u64)) as *mut u32).write_unaligned((words1(orr_r(v91, v98))[last(&v76)] as u32));
								(((v71 as u64)) as *mut u32).write_unaligned(1u32);
								(v104, v105) = (v90, v98);
								break 'b12;
							} else {
								(v104, v105) = (v41, v42);
								break 'b12;
							}
						}
						(v107, v108) = (v48, splat(0u32 as u32));
						'l13: loop {
							'b18: {
								v109 = any(&v107);
								if v109 {
									v114 = add64(a0, splat64(4u64 as u64));
									v115 = lda_u32(v114, v107);
									v117 = clt_r(v108, v115);
									v118 = and_r(v107, v117);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v123 = lda_u32(add64(a0, splat64(12u64 as u64)), v118);
											v124 = lda_u32(v114, v118);
											v127 = add_r(add_r(v123, mul_r(v39, v124)), v108);
											v131 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v118, v127), 4);
											v133 = cne_r(v131, splat(4294967295u32 as u32));
											v134 = and_r(v118, v133);
											v135 = any(&v134);
											if v135 {
												v138 = add_r(splat(72u32 as u32), v131);
												v141 = add64(splat64(a2 as u64), mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v146 = lda_u32(add64(v58, mul64(cat_w(add_r(splat(60u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v134);
												{ let i = words1(v138); stj_u32(v134, v146, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b23;
											} else {
												break 'b23;
											}
										}
										v150 = bic_r(v118, v30);
										v151 = any(&v150);
										if v151 {
											v154 = bsl_r(v150, add_r(v108, splat(1u32 as u32)), v108);
											(v107, v108) = (v150, v154);
											continue 'l13;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							v111 = bic_r(v48, v30);
							v112 = any(&v111);
							if v112 {
								v158 = bsl_r(v111, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v111, v158, v68, v104, v105);
								continue 'l5;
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
			return ;
		}
	} else {
		i77ed21f06d444efd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v22, a1, a2, a3);
		return ;
	}
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd0e3ca061a369ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ie064a2b963b2598a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i63cf965aaa6ce050(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd779f6dbb644542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd84c6eacd6b073d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8570d63b2b4a36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a2);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			iae9cb95ec8f27fba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a3 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i223060d6755ad94a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a3);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd94dc08f047ef42(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v84: R<1>;
	'b4: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a9)[first(&v0)] as u64);
		v51 = eq64(a9, splat64(v49 as u64));
		v52 = bic_r(v0, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v59 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			(v65, v66) = (v0, splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v65);
				if v67 {
					v70 = clt_r(v66, v59);
					v71 = and_r(v65, v70);
					v72 = any(&v71);
					if v72 {
						v77 = add64(a9, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v78 = (words1(v66)[first(&v71)] as u32);
						v79 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, a4, a5, a6, a7, a8, v78);
						sta_u64(v77, v71, v79);
						if v72 {
							v84 = bsl_r(v71, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v71, v84);
							continue 'l3;
						} else {
							v63 = v59;
							break 'b4;
						}
					} else {
						v63 = v59;
						break 'b4;
					}
				} else {
					v63 = v59;
					break 'b4;
				}
			}
		} else {
			v61 = i2324bb669ae2e939(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, v49);
			v63 = v61;
			break 'b4;
		}
	}
	return v63;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdb8b0e9cf716bc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v198: u32;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v209: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v194: R<1>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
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
	let mut v261: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v357: u64;
	let mut v358: R<2>;
	let mut v359: u64;
	let mut v308: u32;
	let mut v309: R<1>;
	let mut v314: R<1>;
	let mut v316: R<2>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v327: bool;
	let mut v346: R<1>;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v342: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v130 = (((v123.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v131 = 4u32.wrapping_add(v130);
			v132 = (((v79 as u64)) as *const u32).read_unaligned();
			(v135, v136, v137, v138, v139, v140, v141) = (v109, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v142 = any(&v135);
					if v142 {
						v149 = clt_r(v136, splat(v128 as u32));
						v150 = and_r(v135, v149);
						v151 = any(&v150);
						if v151 {
							'b21: {
								v155 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v150, splat(v155 as u32), v137);
								v161 = bsl_r(v150, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v156, v136), splat(3u32 as u32)))), v138);
								v164 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v150, v161), 1);
								v167 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
								v168 = and_r(v150, v167);
								v169 = bic_r(v150, v168);
								v170 = bic_r(v169, v108);
								v171 = any(&v170);
								if v171 {
									v174 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, splat64(v123 as u64), splat64(v126 as u64), v136, v132);
									v175 = v174;
									v176 = and_r(v170, v175);
									v177 = bic_r(v170, v175);
									v178 = and_r(v164, splat(268435455u32 as u32));
									v180 = bsl_r(v176, add_r(v139, v178), v139);
									v182 = bsl_r(v177, add_r(v140, v178), v140);
									v184 = bsl_r(v177, add_r(v141, splat(1u32 as u32)), v141);
									(v187, v188, v189) = (v180, v182, v184);
									break 'b21;
								} else {
									(v187, v188, v189) = (v139, v140, v141);
									break 'b21;
								}
							}
							v190 = bic_r(v150, v108);
							v191 = any(&v190);
							if v191 {
								v194 = bsl_r(v190, add_r(v136, splat(1u32 as u32)), v136);
								(v135, v136, v137, v138, v139, v140, v141) = (v190, v194, v156, v161, v187, v188, v189);
								continue 'l11;
							} else {
								(v144, v145, v146) = (v188, v187, v189);
								break 'b16;
							}
						} else {
							(v144, v145, v146) = (v140, v139, v141);
							break 'b16;
						}
					} else {
						(v144, v145, v146) = (v140, v139, v141);
						break 'b16;
					}
				}
				if v110 {
					'b26: {
						v198 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v198 != 0u32)) {
							v209 = 0u32;
							break 'b26;
						} else {
							v204 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v204);
							v207 = (((v205.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v209 = v207;
							break 'b26;
						}
					}
					v210 = v76.wrapping_add(28u64);
					v211 = (((v210 as u64)) as *const u32).read_unaligned();
					v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v211);
					v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v215 = 4u32.wrapping_mul(v131);
					v220 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v87, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v215 as u32), add_r(splat(v209 as u32), v144))), R([vdupq_n_u32(0); 1])));
					v222 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
					v223 = and_r(v109, v222);
					v224 = orr_r(v108, v223);
					v225 = bic_r(v109, v224);
					v226 = any(&v225);
					if v226 {
						v232 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v225, v87, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v215 as u32), add_r(splat(v214 as u32), v145))), R([vdupq_n_u32(0); 1])));
						v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
						v235 = and_r(v225, v234);
						v236 = orr_r(v224, v235);
						v237 = bic_r(v225, v236);
						v238 = any(&v237);
						if v238 {
							v242 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v237, v62, v242);
							v244 = (((v210 as u64)) as *const u32).read_unaligned();
							v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v237, v62, v244);
							v247 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v248 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v237, v62, v247);
							(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v237, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v214 as u32), splat(v42 as u32), splat(v42 as u32), splat(v209 as u32));
							'l31: loop {
								'b36: {
									v261 = any(&v251);
									if v261 {
										v267 = clt_r(v252, splat(v128 as u32));
										v268 = and_r(v251, v267);
										v269 = any(&v268);
										if v269 {
											'b43: {
												v272 = v126.wrapping_add(324u64);
												v273 = (((v272 as u64)) as *const u32).read_unaligned();
												v274 = bsl_r(v268, splat(v273 as u32), v253);
												v279 = bsl_r(v268, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v274, v252), splat(3u32 as u32)))), v254);
												v282 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v268, v279), 1);
												v285 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
												v286 = and_r(v268, v285);
												v287 = bic_r(v268, v286);
												v288 = bic_r(v287, v236);
												v289 = any(&v288);
												if v289 {
													'b44: {
														v292 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v288, splat64(v123 as u64), splat64(v126 as u64), v252, v132);
														v293 = v292;
														v294 = and_r(v288, v293);
														v295 = bic_r(v288, v293);
														v296 = any(&v294);
														if v296 {
															v308 = (((v272 as u64)) as *const u32).read_unaligned();
															v309 = bsl_r(v294, splat(v308 as u32), v255);
															v314 = bsl_r(v294, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v309, v252), splat(3u32 as u32)))), v256);
															v316 = add64(splat64(v126 as u64), cat_w(v314, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v314); stj_u32(v294, orr_r(splat(805306368u32 as u32), v257), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v321 = bsl_r(v294, add_r(v257, and_r(v282, splat(268435455u32 as u32))), v257);
															(v324, v325, v326) = (v309, v314, v321);
															break 'b44;
														} else {
															(v324, v325, v326) = (v255, v256, v257);
															break 'b44;
														}
													}
													v327 = any(&v295);
													if v327 {
														v329 = (((v272 as u64)) as *const u32).read_unaligned();
														v330 = bsl_r(v295, splat(v329 as u32), v258);
														v335 = bsl_r(v295, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v330, v252), splat(3u32 as u32)))), v259);
														v337 = add64(splat64(v126 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v335); stj_u32(v295, orr_r(splat(805306368u32 as u32), v260), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v342 = bsl_r(v295, add_r(v260, and_r(v282, splat(268435455u32 as u32))), v260);
														(v299, v300, v301, v302, v303, v304) = (v324, v325, v326, v330, v335, v342);
														break 'b43;
													} else {
														(v299, v300, v301, v302, v303, v304) = (v324, v325, v326, v258, v259, v260);
														break 'b43;
													}
												} else {
													(v299, v300, v301, v302, v303, v304) = (v255, v256, v257, v258, v259, v260);
													break 'b43;
												}
											}
											v305 = bic_r(v268, v236);
											v306 = any(&v305);
											if v306 {
												v346 = bsl_r(v305, add_r(v252, splat(1u32 as u32)), v252);
												(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v305, v346, v274, v279, v299, v300, v301, v302, v303, v304);
												continue 'l31;
											} else {
												(v263, v264) = (v304, v301);
												break 'b36;
											}
										} else {
											(v263, v264) = (v260, v257);
											break 'b36;
										}
									} else {
										(v263, v264) = (v260, v257);
										break 'b36;
									}
								}
								if v238 {
									(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v263)[last(&v237)] as u32));
									(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v264)[last(&v237)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									v357 = v248.wrapping_add(336u64);
									v358 = cat_w(v146, R([vdupq_n_u32(0); 1]));
									v359 = (((v357 as u64)) as *const u64).read_unaligned();
									(((v357 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v359 as u64), v358))[last(&v237)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibddc1aeb0e0910f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v296: u64;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v318: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<2>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 114176);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, false);
				v113 = fla(cx.fp as u64 + 116736, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 116736), iota(0), 208), &v98, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 100352, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v98, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 100352, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 97280, 64);
				cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 122880, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v98, 104);
					break 'b16;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 122880, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v98, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v98, 104);
				v169 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v171 = lda_u32(add64(v169, splat64(20u64 as u64)), v98);
				v173 = clt_r(v79, v171);
				v174 = and_r(v98, v173);
				v175 = any(&v174);
				if v175 {
					ib7eba76b766ad85a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v174, v110, v116, v140, splat64(v139 as u64), v79);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
				v181 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v183 = lda_u32(add64(v181, splat64(0u64 as u64)), v98);
				v185 = clt_r(v79, v183);
				v186 = and_r(v98, v185);
				v187 = any(&v186);
				if v187 {
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v190 = fla(cx.fp as u64 + 33296, 64);
					v191 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v186, 64);
					v193 = fla(cx.fp as u64 + 99328, 16);
					v194 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v186, v194, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v196 = fla(cx.fp as u64 + 99336, 16);
					v197 = fla(cx.fp as u64 + 97304, 64);
					v198 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v198, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v200 = fla(cx.fp as u64 + 99340, 16);
					v201 = fla(cx.fp as u64 + 97324, 64);
					v202 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v202, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v204 = fla(cx.fp as u64 + 99840, 16);
					cpy(at((cx.fp as u64 + 99840), iota(0), 16), at((cx.fp as u64 + 99328), iota(0), 16), &v186, 16);
					v206 = fla(cx.fp as u64 + 44288, 16);
					cpy(at((cx.fp as u64 + 44288), iota(0), 16), at((cx.fp as u64 + 99840), iota(0), 16), &v186, 16);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v186, 64);
					v209 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v209, splat64(0u64 as u64)), v186);
					v212 = i505550f009935006(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v186, v206, v211, v79);
					sta_u32(add64(v189, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 1]))), v186, v79);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v220 = fla(cx.fp as u64 + 44800, 216);
				v221 = any(&v156);
				if v221 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v224 = fla(cx.fp as u64 + 112640, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v98, 216);
					break 'b25;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v228 = fla(cx.fp as u64 + 112640, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v231 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v232 = fla(cx.fp as u64 + 51712, 216);
				if v221 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v235 = fla(cx.fp as u64 + 112640, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v98, 216);
					break 'b28;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v239 = fla(cx.fp as u64 + 112640, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v98, 216);
					break 'b28;
				}
			}
			v243 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v244 = add_r(v231, v243);
			cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
			v246 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
			v248 = lda_u32(add64(v246, splat64(4u64 as u64)), v98);
			v251 = clt_r(v79, mul_r(v244, v248));
			v252 = and_r(v98, v251);
			v253 = any(&v252);
			if v253 {
				'b33: {
					v255 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v256 = fla(cx.fp as u64 + 37656, 104);
					v257 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v258 = fla(cx.fp as u64 + 67584, 472);
					v259 = (l64(v110)[first(&v252)] as u64);
					v261 = eq64(v110, splat64(v259 as u64));
					v262 = bic_r(v252, v261);
					v264 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v265 = bic_r(v252, v264);
					v266 = orr_r(v262, v265);
					v267 = any(&v266);
					if v267 {
						i06c788103af8d83a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110, splat64(v139 as u64));
						v271 = fla(cx.fp as u64 + 134144, 472);
						cpy(at((cx.fp as u64 + 67584), iota(0), 472), at((cx.fp as u64 + 134144), iota(0), 472), &v252, 472);
						break 'b33;
					} else {
						i6b617629d8e8f082(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259, v139);
						v275 = fla(cx.fp as u64 + 134144, 472);
						cpy(at((cx.fp as u64 + 67584), iota(0), 472), at((cx.fp as u64 + 134144), iota(0), 472), &v252, 472);
						break 'b33;
					}
				}
				'b36: {
					v278 = fla(cx.fp as u64 + 58624, 280);
					v279 = (l64(v140)[first(&v252)] as u64);
					v281 = eq64(v140, splat64(v279 as u64));
					v282 = bic_r(v252, v281);
					v283 = (l64(v258)[first(&v252)] as u64);
					v285 = eq64(v258, splat64(v283 as u64));
					v286 = bic_r(v252, v285);
					v287 = orr_r(v282, v286);
					v288 = orr_r(v287, v265);
					v289 = any(&v288);
					if v289 {
						i5e27b1c11fa3d46e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v140, v258, splat64(v139 as u64));
						v292 = fla(cx.fp as u64 + 124928, 280);
						cpy(at((cx.fp as u64 + 58624), iota(0), 280), at((cx.fp as u64 + 124928), iota(0), 280), &v252, 280);
						break 'b36;
					} else {
						i98ce5c6c4580df03(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v279, v283, v139);
						v296 = (cx.fp as u64 + 124928);
						cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v296 as u64); 16], &v252, 280);
						break 'b36;
					}
				}
				'b39: {
					v299 = fla(cx.fp as u64 + 82688, 216);
					v300 = any(&v262);
					if v300 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v303 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 82688), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v252, 216);
						break 'b39;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v307 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 82688), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v252, 216);
						break 'b39;
					}
				}
				'b42: {
					v310 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
					v311 = fla(cx.fp as u64 + 89600, 216);
					if v300 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v314 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v252, 216);
						break 'b42;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v318 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v252, 216);
						break 'b42;
					}
				}
				v322 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v323 = add_r(v310, v322);
				cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v252, 64);
				v325 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v327 = lda_u32(add64(v325, splat64(4u64 as u64)), v252);
				v329 = i0a76b5be847c2f32(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v278, mul_r(v323, v327), v79);
				sta_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v329)), R([vdupq_n_u32(0); 1]))), v252, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfc5c5c0533ef4c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: u64;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	v9 = k;
	v48 = (l64(a3)[first(&v9)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v9, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 55296);
		{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v9, v62);
		v64 = bic_r(v9, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(16u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 208);
					v129 = fla(cx.fp as u64 + 26624, 208);
					v130 = (l64(v77)[first(&v125)] as u64);
					v131 = (l64(v83)[first(&v125)] as u64);
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v54, v130, v131, true);
					v133 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v125, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v125, 208);
					v136 = fla(cx.fp as u64 + 33280, 64);
					v137 = add64(v77, splat64(4u64 as u64));
					v138 = lda_u32(v137, v125);
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 20172, 208);
					v141 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v142 = fla(cx.fp as u64 + 35328, 64);
					v143 = (l64(v139)[first(&v125)] as u64);
					v145 = eq64(v139, splat64(v143 as u64));
					v146 = bic_r(v125, v145);
					v147 = any(&v146);
					if v147 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v139, v141);
						v151 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v125, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v143, v141);
						v155 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v125, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v125, 64);
					v159 = lda_u32(v137, v125);
					v160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v54, v159);
					v161 = fla(cx.fp as u64 + 20144, 208);
					v162 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
					v164 = lda_u32(add64(v162, splat64(340u64 as u64)), v125);
					v167 = bsl_r(v125, cne_r(v164, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
					v168 = and_r(v125, v167);
					v169 = any(&v168);
					if v169 {
						v171 = fla(cx.fp as u64 + 38400, 64);
						cpy(at((cx.fp as u64 + 38400), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v168, 64);
						v173 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
						{ let a = l64(add64(v173, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v168); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v178 = fla(cx.fp as u64 + 38400, 64);
					cpy(at((cx.fp as u64 + 38400), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v125, 64);
					v180 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					v182 = lda_u32(add64(v180, splat64(8u64 as u64)), v125);
					v185 = ceq_r(cne_r(v182, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v186 = and_r(v125, v185);
					v187 = any(&v186);
					if v187 {
						v189 = (l64(v160)[first(&v186)] as u64);
						ic05ae9df3dce311d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v186, v128, v189);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v194 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v195 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v54, v194);
					v196 = (l64(v160)[first(&v125)] as u64);
					v197 = (l64(v195)[first(&v125)] as u64);
					i4dde868807d89ff0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, v128, v136, v196, v197);
					cpy(at((cx.fp as u64 + 38400), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v125, 64);
					v200 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					v202 = lda_u32(add64(v200, splat64(8u64 as u64)), v125);
					v205 = ceq_r(cne_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v206 = and_r(v125, v205);
					v207 = any(&v206);
					if v207 {
						v209 = add64(v93, splat64(372u64 as u64));
						v211 = lda_u64(add64(v160, splat64(320u64 as u64)), v206);
						sta_u32(v209, v206, (lo::<1, 2>(v211)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				cpy(at((cx.fp as u64 + 38400), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v125, 64);
				v217 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v219 = lda_u32(add64(v217, splat64(8u64 as u64)), v125);
				v221 = cne_r(v219, splat(0u32 as u32));
				v222 = and_r(v125, v221);
				v223 = any(&v222);
				if v223 {
					v225 = add64(v93, splat64(360u64 as u64));
					v226 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v228 = lda_u32(add64(v226, splat64(8u64 as u64)), v222);
					sta_u32(v225, v222, orr_r(splat(2147483648u32 as u32), v228));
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
	} else {
		i4288cdb53b0eb2d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe03b7f850ce04b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(20u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
	} else {
		i821a7f1f28c5c4d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe14e65ffb0b2d41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = if833a8fff13ccf5f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe391e235b19dddc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v85: R<2>;
	v0 = k;
	v12 = fla(cx.fp as u64 + 7680, 208);
	cpy(at((cx.fp as u64 + 7680), iota(0), 208), l64(a0), &v0, 176);
	v14 = fla(cx.fp as u64 + 7856, 208);
	v15 = lda_u64(a1, v0);
	v17 = eq64(v15, splat64(18446744073709551615u64 as u64));
	v18 = bic_r(v0, v17);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v18, (lo::<1, 2>(v15)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7856)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 7860, 208);
	v24 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v26 = eq64(v24, splat64(18446744073709551615u64 as u64));
	v27 = bic_r(v0, v26);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v27, (lo::<1, 2>(v24)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7860)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 7864, 208);
	v33 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v36, (lo::<1, 2>(v33)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7864)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 7868, 208);
	v42 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v44 = eq64(v42, splat64(18446744073709551615u64 as u64));
	v45 = bic_r(v0, v44);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v45, (lo::<1, 2>(v42)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7868)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7872, 208);
	v51 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v53 = eq64(v51, splat64(18446744073709551615u64 as u64));
	v54 = bic_r(v0, v53);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v54, (lo::<1, 2>(v51)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7872)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7876, 208);
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v63, (lo::<1, 2>(v60)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7876)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 7880, 208);
	v69 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v71 = eq64(v69, splat64(18446744073709551615u64 as u64));
	v72 = bic_r(v0, v71);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v72, (lo::<1, 2>(v69)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7880)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 7884, 208);
	v78 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v80 = eq64(v78, splat64(18446744073709551615u64 as u64));
	v81 = bic_r(v0, v80);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v81, (lo::<1, 2>(v78)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7884)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 14336, 208);
	cpy(at((cx.fp as u64 + 14336), iota(0), 208), at((cx.fp as u64 + 7680), iota(0), 208), &v0, 208);
	return ;
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe6f33311c6df925(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe8a18578f4364f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	v7 = k;
	v48 = (l64(a3)[first(&v7)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v7, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 53760);
		{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v7, v62);
		v64 = bic_r(v7, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(16u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 168);
					v129 = fla(cx.fp as u64 + 25344, 168);
					v130 = (l64(v77)[first(&v125)] as u64);
					v131 = (l64(v83)[first(&v125)] as u64);
					ifef2ae929929d6a0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v130, v131);
					v133 = fla(cx.fp as u64 + 49664, 168);
					cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v125, 168);
					cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v125, 168);
					v136 = fla(cx.fp as u64 + 30720, 16);
					v138 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 37120, 16);
					zro(at((cx.fp as u64 + 37120), iota(0), 16), &v125, 16);
					{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 37128, 16);
					v145 = lda_u32(add64(v139, splat64(40u64 as u64)), v125);
					{ let i = words1(iota(0)); stj_u32(v125, v145, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v147 = fla(cx.fp as u64 + 37888, 16);
					cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v125, 16);
					v149 = fla(cx.fp as u64 + 31232, 16);
					cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v125, 16);
					cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v125, 16);
					v152 = fla(cx.fp as u64 + 31744, 56);
					v153 = fla(cx.fp as u64 + 33536, 56);
					v154 = (l64(v128)[first(&v125)] as u64);
					v156 = eq64(v128, splat64(v154 as u64));
					v157 = bic_r(v125, v156);
					v158 = any(&v157);
					if v158 {
						i7b94f94818702cb9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v128, v96);
						v162 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v125, 56);
						break 'b12;
					} else {
						idf6c9c3da145bd6a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v154, v96);
						v166 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v125, 56);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v125, 56);
					v170 = fla(cx.fp as u64 + 31792, 56);
					v171 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v172 = v171;
					v173 = and_r(v125, v172);
					v174 = any(&v173);
					if v174 {
						v176 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v152);
						v177 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v136, v152, v176);
						v178 = bsl_r(v173, v177, splat(0u32 as u32));
						v180 = ceq_r(v178, splat(4294967295u32 as u32));
						v181 = and_r(v173, v180);
						v182 = fla(cx.fp as u64 + 31793, 56);
						v183 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
						v184 = v183;
						v185 = bic_r(v181, v184);
						v187 = bsl_r(v181, bsl_r(v185, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v178);
						v190 = v187;
						break 'b15;
					} else {
						v190 = splat(0u32 as u32);
						break 'b15;
					}
				}
				'b18: {
					v191 = fla(cx.fp as u64 + 31794, 56);
					v192 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v193 = v192;
					v194 = and_r(v125, v193);
					v195 = any(&v194);
					if v195 {
						v197 = add64(v152, splat64(24u64 as u64));
						v198 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v194, v197);
						v199 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v194, v136, v197, v198);
						v200 = bsl_r(v194, v199, splat(0u32 as u32));
						v202 = ceq_r(v200, splat(4294967295u32 as u32));
						v203 = and_r(v194, v202);
						v204 = bsl_r(v203, splat(4294967295u32 as u32), v200);
						v207 = v204;
						break 'b18;
					} else {
						v207 = splat(0u32 as u32);
						break 'b18;
					}
				}
				v209 = lda_u32(add64(v77, splat64(12u64 as u64)), v125);
				v210 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v209);
				v212 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				sta_u32(add64(v210, cat_w(v212, R([vdupq_n_u32(0); 1]))), v125, v190);
				sta_u32(add64(v210, add64(v213, splat64(4u64 as u64))), v125, v207);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9c58220e4cba4e2d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe996ff0b0b81363(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v159: R<2>;
	let mut v163: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v183: R<1>;
	let mut v185: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41472);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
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
			v127 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, splat64(v119 as u64), splat64(v125 as u64), splat64(v122 as u64), v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				'b15: {
					v136 = fla(cx.fp as u64 + 20736, 48);
					v137 = v72.wrapping_add(24u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
					v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
					v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v147 = fla(cx.fp as u64 + 22272, 48);
					v149 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v150 = bic_r(v132, v149);
					v152 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
					v153 = bic_r(v132, v152);
					v154 = orr_r(v150, v153);
					v155 = any(&v154);
					if v155 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, splat64(v139 as u64), splat64(v142 as u64), 8u32, v144, v146);
						v159 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v132, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
						v163 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v163 as u64); 16], &v132, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v132, 48);
				v168 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v168);
				v171 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v171);
				v173 = (((v123 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v173);
				v175 = (((v137 as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v175);
				v177 = i4820d6c9af9e6472(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, splat64(v58 as u64), splat64(v119 as u64), splat64(v169 as u64), splat64(v172 as u64), splat64(v174 as u64), splat64(v176 as u64), v136, splat64(v122 as u64), v86, v127, 2u32, splat64(0u64 as u64), splat(0u32 as u32));
				v179 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v183 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v179 as u32), v86), splat(3u32 as u32))));
				v185 = add64(splat64(v122 as u64), cat_w(v183, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v183); stj_u32(v132, orr_r(splat(536870912u32 as u32), v177), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebaf8747c4870c5(cx: Cx) {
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
	id51990d4f8616067(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebb5cfbfea26198(cx: Cx, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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
}

