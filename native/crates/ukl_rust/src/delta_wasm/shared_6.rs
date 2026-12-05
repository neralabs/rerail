//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i126db3c1ed43f34a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i29b9ee489fd3a09a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12a579300b4f0b20(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v179: R<2>;
	let mut v182: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v22 = fla((cx.fp as u64).wrapping_add(3584), 480);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v3, 480);
	v24 = fla((cx.fp as u64).wrapping_add(3804), 480);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v26 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v25); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v27 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v28 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v29 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v31 = cge_r(v26, v29);
	v32 = and_r(v3, v31);
	v33 = bic_r(v3, v32);
	v34 = any(&v33);
	if v34 {
		v36 = ic4fa310eb524cb90(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v33, a0, v22, v26);
		v37 = fla((cx.fp as u64).wrapping_add(22784), 480);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(3584), &v33, 480);
		v39 = ic4fa310eb524cb90(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v33, a0, v37, v26);
		v43 = lda_u32(add64(a0, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v33);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = and_r(v33, v45);
		v47 = orr_r(v32, v46);
		v48 = bic_r(v33, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(a1, v48);
			v57 = lda_u32(add64(v52, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v48);
			v58 = lda_u64(a1, v48);
			v59 = add64(a1, splat64(20u64 as u64));
			v60 = lda_u32(v59, v48);
			v65 = lda_u64(add64(v58, cat_w(add_r(v60, mul_r(splat(8u32 as u32), v57)), R([vdupq_n_u32(0); 2]))), v48);
			v66 = add_r(v36, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 2]));
			v72 = lda_u32(add64(a0, cat_w(v66, R([vdupq_n_u32(0); 2]))), v48);
			v76 = lo::<2, 4>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<2, 4>(v65);
			v78 = fla((cx.fp as u64).wrapping_add(3812), 480);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(3812)) as *const u8, iota(0), 480);
			v86 = lda_u32(add64(a0, cat_w(add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, sub_r(v79, splat(1u32 as u32))))), R([vdupq_n_u32(0); 2]))), v48);
			v88 = lo::<2, 4>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95) = (v48, v28, v9);
			'l5: loop {
				v96 = any(&v93);
				if v96 {
					v98 = cgt_r(v94, v86);
					v102 = and_r(v98, cgt_r(add_r(v94, splat(8u32 as u32)), v28));
					v103 = and_r(v93, v102);
					v104 = any(&v103);
					if v104 {
						'b14: {
							v107 = lda_u64(a1, v103);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
							v116 = lda_u32(add64(v107, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v26, v108), v94), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v103);
							v117 = lda_u64(a1, v103);
							v118 = lda_u32(v59, v103);
							v123 = lda_u64(add64(v117, cat_w(add_r(v118, mul_r(splat(8u32 as u32), v116)), R([vdupq_n_u32(0); 2]))), v103);
							v128 = cne_r(and_r((lo::<2, 4>(shr64(v123, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v129 = and_r(v103, v128);
							v130 = bic_r(v103, v95);
							v131 = bic_r(v130, v129);
							v132 = bic_r(v131, v47);
							v133 = any(&v132);
							if v133 {
								'b15: {
									v136 = add64(v22, splat64(232u64 as u64));
									v137 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v138 = bsl_r(v132, { let w0 = words2(v116); let w1 = words2(v137); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v139 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v140 = bsl_r(v132, { let w0 = words2(v57); let w1 = words2(v139); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v141 = add64(v22, splat64(56u64 as u64));
									v142 = cat_w(v26, R([vdupq_n_u32(0); 2]));
									v144 = add64(v141, mul64(v142, splat64(32u64 as u64)));
									v145 = add64(v22, splat64(16u64 as u64));
									v148 = lda_u32(add64(v145, mul64(v142, splat64(4u64 as u64))), v132);
									v149 = ib9d1a4f6960b4f0b(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v132, v136, v138, v140, v144, v148);
									v150 = v149;
									v151 = and_r(v132, v150);
									v152 = any(&v151);
									if v152 {
										v160 = add_r(v36, splat(48u32 as u32));
										v162 = cat_w(and_r(v160, splat(v67 as u32)), R([vdupq_n_u32(0); 2]));
										v165 = lda_u32(add64(a0, cat_w(v160, R([vdupq_n_u32(0); 2]))), v151);
										v169 = lo::<2, 4>(add64(v162, mul64(sx64(v165), splat64((4i64 as i64) as u64))));
										v173 = add64(a0, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 2])));
										v174 = lda_u32(v173, v151);
										sta_u32(v173, v151, orr_r(v174, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v179 = orr_r(v95, v132);
								v155 = v179;
								break 'b14;
							} else {
								v155 = v95;
								break 'b14;
							}
						}
						v156 = bic_r(v103, v155);
						v157 = bic_r(v156, v47);
						v158 = any(&v157);
						if v158 {
							v182 = bsl_r(v157, sub_r(v94, splat(1u32 as u32)), v94);
							(v93, v94, v95) = (v157, v182, v155);
							continue 'l5;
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
	} else {
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12c3c1cb1cfd5b5f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(101376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, v58);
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
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(104448), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(87552), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87552), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(84480), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(110592), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110592), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v99);
				v150 = lda_u32(add64(v144, splat64(24u64 as u64)), v99);
				v152 = clt_r(v150, v148);
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, splat(0u32 as u32), v148);
				v156 = clt_r(v80, v154);
				v157 = and_r(v99, v156);
				v158 = bic_r(v99, v156);
				v159 = any(&v157);
				if v159 {
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v163 = fla((cx.fp as u64).wrapping_add(86528), 16);
					v164 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v157, v164, |j| (((cx.fp as u64).wrapping_add(86528)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v166 = fla((cx.fp as u64).wrapping_add(86536), 16);
					v167 = fla((cx.fp as u64).wrapping_add(84504), 64);
					v168 = ld_u32(((cx.fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v168, |j| (((cx.fp as u64).wrapping_add(86536)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v170 = fla((cx.fp as u64).wrapping_add(86540), 16);
					v171 = fla((cx.fp as u64).wrapping_add(84524), 64);
					v172 = ld_u32(((cx.fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v172, |j| (((cx.fp as u64).wrapping_add(86540)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v174 = fla((cx.fp as u64).wrapping_add(87040), 16);
					cpyb((cx.fp as u64).wrapping_add(87040), (cx.fp as u64).wrapping_add(86528), &v157, 16);
					v176 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(87040), &v157, 16);
					v178 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v179 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(33808), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(33812), 64);
					v183 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v185 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v187 = lda_u32(add64(v185, splat64(0u64 as u64)), v157);
					v188 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v157) as u64 * 64)) as *const u32).read_unaligned();
					i4818d469f13313b6(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v157, v176, v178, 24u32, v179, v188, v183, v187, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v192 = any(&v158);
			if v192 {
				v194 = fla((cx.fp as u64).wrapping_add(54784), 480);
				i8eb80cf5d282fc4b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111, splat64(v129 as u64));
				v196 = fla((cx.fp as u64).wrapping_add(121856), 480);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(121856), &v158, 480);
				v198 = fla((cx.fp as u64).wrapping_add(45568), 288);
				icad2e044c0427f41(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v130, v194, splat64(v129 as u64));
				v200 = fla((cx.fp as u64).wrapping_add(112640), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(112640), &v158, 288);
				v202 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v203 = ld_u64(((cx.fp as u64).wrapping_add(38144)) as *const u8, iota(0), 104);
				v204 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v205 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v206 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v207 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v208 = fla((cx.fp as u64).wrapping_add(70144), 216);
				id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				v210 = fla((cx.fp as u64).wrapping_add(100352), 216);
				cpyb((cx.fp as u64).wrapping_add(70144), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(77056), 216);
				id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				cpyb((cx.fp as u64).wrapping_add(77056), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v158, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v158);
				v223 = mul_r(v218, v222);
				i2485e3f8167491fb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v198, v202, 32u32, v203, v205, v207, v223, sub_r(v80, v154));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12cf81d14c106e05(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `po_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12e29afbdf160363(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v119: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	v1 = k;
	v14 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
	sta_u32(a4, v1, splat(1u32 as u32));
	v16 = fla((cx.fp as u64).wrapping_add(10752), 4);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v38 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
				v39 = clt_r(v38, v14);
				v40 = v39;
				v41 = and_r(v19, v40);
				v42 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
				v45 = and_r(v39, clt_r(v42, splat(16u32 as u32)));
				v46 = and_r(v19, v45);
				v47 = any(&v46);
				if v47 {
					'b13: {
						v50 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
						v51 = fla((cx.fp as u64).wrapping_add(11008), 8);
						v52 = (((cx.fp as u64).wrapping_add(10752).wrapping_add(first(&v46) as u64 * 4)) as *const u32).read_unaligned();
						v53 = i09b23338485d6462(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, a0, a1, a2, v52, v51);
						v54 = ceq_r(v53, splat(4u32 as u32));
						v57 = orr_r(v54, ceq_r(v53, splat(5u32 as u32)));
						v58 = and_r(v46, v57);
						v59 = bic_r(v46, v57);
						v60 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
						v63 = bsl_r(v58, orr_r(v20, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), v20);
						v64 = any(&v59);
						if v64 {
							'b16: {
								v67 = ceq_r(v53, splat(1u32 as u32));
								v68 = v67;
								v69 = and_r(v59, v68);
								v70 = any(&v69);
								if v70 {
									v77 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
									v78 = i1501065b85ae646d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v69, a0, a1, v77, a3);
									v79 = bsl_r(v69, v78, v67);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v67;
									break 'b16;
								}
							}
							v83 = v82;
							v84 = and_r(v59, v83);
							v85 = bic_r(v59, v83);
							v86 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
							v89 = bsl_r(v84, orr_r(v63, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v86.0[r], vdupq_n_u32(31))))))), v63);
							v90 = any(&v85);
							if v90 {
								'b24: {
									v92 = and_r(v85, v68);
									v93 = bic_r(v85, v68);
									v94 = any(&v92);
									if v94 {
										sta_u32(a4, v92, splat(0u32 as u32));
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v101 = ceq_r(v53, splat(6u32 as u32));
								v102 = and_r(v93, v101);
								v103 = bic_r(v93, v101);
								v104 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
								v107 = bsl_r(v102, orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v104.0[r], vdupq_n_u32(31))))))), v21);
								v108 = ceq_r(v53, splat(0u32 as u32));
								v109 = v108;
								v110 = and_r(v103, v109);
								v111 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
								v115 = and_r(v108, clt_r(add_r(v111, splat(1u32 as u32)), v14));
								v116 = and_r(v103, v115);
								v117 = bsl_r(v116, splat(1u32 as u32), v22);
								(v73, v74, v75) = (v89, v107, v117);
								break 'b13;
							} else {
								(v73, v74, v75) = (v89, v21, v22);
								break 'b13;
							}
						} else {
							(v73, v74, v75) = (v63, v21, v22);
							break 'b13;
						}
					}
					if v47 {
						v119 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
						{ let i = words2(iota(0)); stj_u32(v46, add_r(v119, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v19, v20, v21, v22) = (v46, v73, v74, v75);
						continue 'l1;
					} else {
						(v25, v26, v27) = (v75, v73, v74);
						break 'b6;
					}
				} else {
					(v25, v26, v27) = (v22, v20, v21);
					break 'b6;
				}
			} else {
				(v25, v26, v27) = (v22, v20, v21);
				break 'b6;
			}
		}
		v28 = i43b229b72c6dd82a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
		v29 = lda_u64(a1, v1);
		v31 = lda_u32(add64(v29, splat64(440u64 as u64)), v1);
		v34 = eq64(v28, cat_w(v31, R([vdupq_n_u32(0); 2])));
		v35 = and_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b19: {
				v124 = ceq_r(v25, splat(0u32 as u32));
				v125 = v124;
				v126 = and_r(v35, v125);
				v127 = any(&v126);
				if v127 {
					v130 = lda_u64(a1, v126);
					v131 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v126, a0, a1, a2);
					v132 = i031c068bf65ddffe(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v126, v130, v131, v14, v26, v27, v16);
					v134 = bsl_r(v126, cne_r(v132, splat(4294967295u32 as u32)), v124);
					v137 = v134;
					break 'b19;
				} else {
					v137 = v124;
					break 'b19;
				}
			}
			v138 = v137;
			v139 = bic_r(v35, v138);
			sta_u32(a4, v35, bsl_r(v139, splat(0u32 as u32), splat(1u32 as u32)));
			return v26;
		} else {
			return v26;
		}
	}
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12e98bbbdcbed9e9(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
						continue 'l1;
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
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `kill_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12ea01e42f0bd890(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = icf740f08a3e7d08a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `rows_init`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i12fd8080b015acc9(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i2335995508b7a39f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1324d127dace1fb0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: u32, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i134376f43358815c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1374ecc0fed53b98(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		if ((a3 == 0u32)) {
			v15 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v17, v18, v19, v20) = (v2, splat(a1 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v21 = any(&v17);
					if v21 {
						v27 = cne_r(v18, splat(4294967295u32 as u32));
						v28 = and_r(v17, v27);
						v29 = any(&v28);
						if v29 {
							v32 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v33 = fla((cx.fp as u64).wrapping_add(9216), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, a0, v18);
							v35 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v28, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v28, 80);
							v38 = i0782f6d7c3f93df2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, v32, splat64(a2 as u64), splat(a3 as u32));
							v40 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
							v41 = and_r(v28, v40);
							v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v19);
							v43 = orr_r(v20, v41);
							v44 = bic_r(v28, v43);
							v45 = fla((cx.fp as u64).wrapping_add(6708), 80);
							v46 = ld_u32(((cx.fp as u64).wrapping_add(6708)) as *const u8, iota(0), 80);
							v47 = bsl_r(v44, v46, v18);
							(v17, v18, v19, v20) = (v44, v47, v42, v43);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v23 = bic_r(v2, v20);
				v24 = bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v19);
				v15 = v24;
				break 'b3;
			}
		}
	}
	return v15;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i137f3ce3d6a7e860(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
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
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i3dc0299e7b14a593(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			if3fd86c7106770a3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13c1dfa429b5fefd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13c66105420bc500(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13e8d45713b5ef88(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i2b11162b33ac0135(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, splat(v12 as u32));
	return v13;
}

/// `ch_fn_state`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14226c16dd09a01b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<4>, a9: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v127: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	v3 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = false;
	sta_u32(a8, v3, splat(0u32 as u32));
	sta_u32(a9, v3, splat(0u32 as u32));
	(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v15);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = clt_r(v26, a7);
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = ife2feff13977afd4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v38, a0, a1, a4, a5, a6, v26);
						v43 = fla((cx.fp as u64).wrapping_add(9728), 8);
						{ let i = words2(iota(0)); stj_u64(v38, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9728)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v46 = ceq_r(v42, splat(4294967295u32 as u32));
						v47 = bic_r(v38, v46);
						v48 = any(&v47);
						if v48 {
							v52 = i11632f8288114900(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a0, a4, cat_w(v42, R([vdupq_n_u32(0); 2])), v43);
							v53 = bsl_r(v47, v52, splat(0u32 as u32));
							v56 = v53;
							break 'b9;
						} else {
							v56 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b12: {
						v57 = ceq_r(v56, splat(4u32 as u32));
						v60 = orr_r(v57, ceq_r(v56, splat(5u32 as u32)));
						v61 = and_r(v38, v60);
						v62 = bic_r(v38, v60);
						v63 = any(&v61);
						if v63 {
							v65 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v26.0[r], vdupq_n_u32(31))))));
							v66 = lda_u32(a8, v61);
							sta_u32(a8, v61, orr_r(v66, v65));
							break 'b12;
						} else {
							break 'b12;
						}
					}
					'b17: {
						v71 = any(&v62);
						if v71 {
							'b18: {
								v73 = ceq_r(v56, splat(1u32 as u32));
								v74 = v73;
								v75 = and_r(v62, v74);
								v76 = any(&v75);
								if v76 {
									v84 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v85 = i775ca6f33ffcab8f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v75, a1, a2, a3, v84);
									v87 = bsl_r(v75, cne_r(v85, splat(4294967295u32 as u32)), v73);
									v90 = v87;
									break 'b18;
								} else {
									v90 = v73;
									break 'b18;
								}
							}
							'b23: {
								v91 = v90;
								v92 = and_r(v62, v91);
								v93 = bic_r(v62, v91);
								v94 = any(&v92);
								if v94 {
									v96 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v26.0[r], vdupq_n_u32(31))))));
									v97 = lda_u32(a8, v92);
									sta_u32(a8, v92, orr_r(v97, v96));
									break 'b23;
								} else {
									break 'b23;
								}
							}
							v102 = any(&v93);
							if v102 {
								'b28: {
									v105 = ceq_r(v56, splat(6u32 as u32));
									v106 = and_r(v93, v105);
									v107 = bic_r(v93, v105);
									v108 = any(&v106);
									if v108 {
										v111 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v26.0[r], vdupq_n_u32(31))))));
										v112 = lda_u32(a9, v106);
										sta_u32(a9, v106, orr_r(v112, v111));
										break 'b28;
									} else {
										break 'b28;
									}
								}
								v117 = ceq_r(v56, splat(0u32 as u32));
								v121 = and_r(v117, clt_r(add_r(v26, splat(1u32 as u32)), a7));
								v122 = and_r(v107, v121);
								v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v27);
								v124 = orr_r(v28, v122);
								(v79, v80) = (v124, v123);
								break 'b17;
							} else {
								(v79, v80) = (v28, v27);
								break 'b17;
							}
						} else {
							(v79, v80) = (v28, v27);
							break 'b17;
						}
					}
					v81 = bic_r(v38, v79);
					v82 = any(&v81);
					if v82 {
						v127 = bsl_r(v81, add_r(v26, splat(1u32 as u32)), v26);
						(v25, v26, v27, v28) = (v81, v127, v80, v79);
						continue 'l1;
					} else {
						(v31, v32) = (v79, v80);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v3, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `probe_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14319add810f5e52(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v12: R<2>;
	let mut v24: u64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v166: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v168: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v169: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v263: bool;
	let mut v202: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v307: R<2>;
	let mut v322: bool;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v324: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v387: bool;
	let mut v347: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v389: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v399: u32;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v416: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v418: R<2>;
	let mut v490: R<4>;
	let mut v492: R<4>;
	let mut v496: R<4>;
	let mut v498: R<4>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v505: R<2>;
	let mut v433: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<4>;
	let mut v447: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v518: u64;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v526: R<4>;
	let mut v530: R<4>;
	let mut v543: bool;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v545: R<2>;
	let mut v464: R<2>;
	let mut v561: u32;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v578: bool;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v580: R<2>;
	let mut v595: R<4>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v602: R<4>;
	let mut v609: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v613: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<4>;
	let mut v618: R<2>;
	let mut v623: bool;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v625: R<4>;
	let mut v652: R<2>;
	let mut v639: R<4>;
	let mut v640: u32;
	let mut v641: R<4>;
	let mut v643: R<4>;
	let mut v644: R<4>;
	let mut v626: R<4>;
	let mut v627: u32;
	let mut v628: R<4>;
	let mut v630: R<2>;
	let mut v648: R<2>;
	'b4: {
		v12 = k;
		v24 = 0u64;
		v31 = (l64(a0)[first(&v12) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v12, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v44, v45, v46) = (v12, v38, splat(0u32 as u32));
			'l3: loop {
				v47 = any(&v44);
				if v47 {
					v50 = cne_r(v45, splat(4294967295u32 as u32));
					v51 = and_r(v44, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = fla((cx.fp as u64).wrapping_add(768), 80);
							v56 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v57 = (l64(a0)[first(&v51) & 7] as u64);
							v59 = eq64(a0, splat64(v57 as u64));
							v60 = bic_r(v51, v59);
							v61 = any(&v60);
							if v61 {
								idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, a0, v45);
								v65 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							} else {
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, v57, v45);
								v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v51, 80);
						v73 = fla((cx.fp as u64).wrapping_add(816), 80);
						v74 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
						v75 = fla((cx.fp as u64).wrapping_add(812), 80);
						v76 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
						v77 = sub_r(v74, v76);
						v78 = fla((cx.fp as u64).wrapping_add(820), 80);
						v79 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
						v80 = bsl_r(v51, v79, v45);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v51, 80);
						v84 = ceq_r(v77, splat(0u32 as u32));
						v85 = and_r(v51, v84);
						v86 = bic_r(v51, v85);
						v87 = any(&v86);
						if v87 {
							'b18: {
								v89 = fla((cx.fp as u64).wrapping_add(832), 80);
								v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v91 = v90;
								v92 = and_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									'b19: {
										v96 = add64(a0, splat64(304u64 as u64));
										v97 = lda_u32(v96, v92);
										v99 = cne_r(v97, splat(0u32 as u32));
										v100 = and_r(v92, v99);
										v101 = bic_r(v92, v99);
										v102 = any(&v100);
										if v102 {
											v110 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
											v112 = lda_u64(add64(a0, splat64(280u64 as u64)), v100);
											v120 = lda_u64(add64(v110, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v112, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v100);
											v123 = v120;
											break 'b19;
										} else {
											v123 = splat64(v24 as u64);
											break 'b19;
										}
									}
									v124 = bsl_w(v101, splat64(0u64 as u64), v123);
									v126 = eq64(v124, splat64(0u64 as u64));
									v127 = and_r(v92, v126);
									v129 = bsl_r(v127, add_r(v46, v77), v46);
									v130 = orr_r(v85, v127);
									v131 = bic_r(v92, v130);
									v132 = any(&v131);
									if v132 {
										v134 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v136 = lda_u32(add64(v134, splat64(632u64 as u64)), v131);
										v138 = v124;
										v145 = mul64(shr64(add64(add64(v138, mul64(splat64(4u64 as u64), add64(cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v146 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v147 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v131, a0, 0u32);
										v160 = lda_u32(add64(v146, add64(v124, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v136)), R([vdupq_n_u32(0); 2])))), v131);
										(v163, v164, v165) = (v131, v160, v129);
										'l26: loop {
											'b34: {
												v166 = any(&v163);
												if v166 {
													v172 = cne_r(v164, splat(0u32 as u32));
													v173 = and_r(v163, v172);
													v174 = any(&v173);
													if v174 {
														'b41: {
															v177 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
															v179 = sub_r(add_r(v177, v164), splat(1u32 as u32));
															v180 = lda_u32(v96, v173);
															v181 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v173, a0, v55, v179, v180);
															v182 = ceq_r(v181, splat((0i64 as i32) as u32));
															v183 = v182;
															v184 = and_r(v173, v183);
															v185 = any(&v184);
															if v185 {
																v188 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
																v191 = id07d7bfcd787ad74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, a0, v55, sub_r(add_r(v188, v164), splat(1u32 as u32)));
																v193 = bsl_r(v184, ceq_r(v191, R([vdupq_n_u32(0); 2])), v182);
																v196 = v193;
																break 'b41;
															} else {
																v196 = v182;
																break 'b41;
															}
														}
														v197 = v196;
														v198 = and_r(v173, v197);
														v200 = bsl_r(v198, add_r(v165, splat(1u32 as u32)), v165);
														if v174 {
															v202 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
															v209 = lda_u32(add64(v202, add64(v145, cat_w(mul_r(splat(4u32 as u32), sub_r(v164, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v173);
															v210 = bsl_r(v173, v209, v164);
															(v163, v164, v165) = (v173, v210, v200);
															continue 'l26;
														} else {
															v168 = v200;
															break 'b34;
														}
													} else {
														v168 = v165;
														break 'b34;
													}
												} else {
													v168 = v165;
													break 'b34;
												}
											}
											v169 = orr_r(v130, v131);
											(v105, v106) = (v169, v168);
											break 'b18;
										}
									} else {
										(v105, v106) = (v130, v129);
										break 'b18;
									}
								} else {
									(v105, v106) = (v85, v46);
									break 'b18;
								}
							}
							v107 = bic_r(v86, v105);
							v108 = any(&v107);
							if v108 {
								'b27: {
									v213 = add64(a0, splat64(304u64 as u64));
									v214 = lda_u32(v213, v107);
									v215 = cne_r(v214, splat(0u32 as u32));
									v216 = v215;
									v217 = and_r(v107, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i885a5c58f45c17d7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v217, a0, v45);
										v223 = bsl_r(v217, ceq_r(v221, R([vdupq_n_u32(0); 2])), v215);
										v226 = v223;
										break 'b27;
									} else {
										v226 = v215;
										break 'b27;
									}
								}
								v227 = v226;
								v228 = and_r(v107, v227);
								v229 = orr_r(v105, v228);
								v230 = bic_r(v107, v229);
								v231 = any(&v230);
								if v231 {
									v233 = i771b6599ea410188(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v230, a0, v55);
									v234 = v233;
									v235 = and_r(v230, v234);
									v236 = add64(a0, splat64(332u64 as u64));
									v237 = lda_u32(v236, v235);
									v238 = add64(a0, splat64(328u64 as u64));
									v239 = lda_u32(v238, v235);
									v242 = bsl_r(v235, add_r(v106, sub_r(v237, v239)), v106);
									v243 = orr_r(v229, v235);
									v244 = bic_r(v230, v243);
									v245 = any(&v244);
									if v245 {
										v248 = lda_u32(v213, v244);
										v250 = ceq_r(v248, splat(0u32 as u32));
										v251 = and_r(v244, v250);
										v253 = bsl_r(v251, add_r(v242, v77), v242);
										v254 = orr_r(v243, v251);
										v255 = bic_r(v244, v254);
										v256 = any(&v255);
										if v256 {
											(v261, v262) = (v255, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v263 = any(&v261);
													if v263 {
														'b50: {
															v271 = lda_u32(v213, v261);
															v272 = clt_r(v262, v271);
															v273 = v272;
															v274 = and_r(v261, v273);
															v275 = fla((cx.fp as u64).wrapping_add(824), 80);
															v276 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
															v278 = and_r(v272, clt_r(v262, v276));
															v279 = v278;
															v280 = and_r(v261, v279);
															v281 = any(&v280);
															if v281 {
																v284 = fla((cx.fp as u64).wrapping_add(792), 80);
																v285 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
																v288 = lda_u8(add64(v285, cat_w(v262, R([vdupq_n_u32(0); 2]))), v280);
																v289 = v288;
																v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v280);
																v298 = bsl_r(v280, ceq_r(v289, and_r((lo::<2, 4>(shrv64(v291, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v262), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v278);
																v301 = v298;
																break 'b50;
															} else {
																v301 = v278;
																break 'b50;
															}
														}
														v302 = v301;
														v303 = and_r(v261, v302);
														v304 = any(&v303);
														if v304 {
															v307 = bsl_r(v303, add_r(v262, splat(1u32 as u32)), v262);
															(v261, v262) = (v303, v307);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v265 = lda_u32(v213, v255);
													v267 = ceq_r(v262, v265);
													v268 = and_r(v255, v267);
													v269 = any(&v268);
													if v269 {
														v310 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v311 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v319, v320, v321) = (v268, v310, v311);
														'l55: loop {
															'b63: {
																v322 = any(&v319);
																if v322 {
																	v327 = clt_r(v320, v321);
																	v328 = and_r(v319, v327);
																	v329 = any(&v328);
																	if v329 {
																		v333 = R(core::array::from_fn(|r| vshlq_u32(add_r(v320, v321).0[r], vdupq_n_s32(-1))));
																		v334 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v328, a0, v55, v333, v262);
																		v336 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v334.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v337 = and_r(v328, v336);
																		v338 = bic_r(v328, v336);
																		v340 = bsl_r(v337, add_r(v333, splat(1u32 as u32)), v320);
																		v341 = bsl_r(v338, v333, v321);
																		(v319, v320, v321) = (v328, v340, v341);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v324 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
															(v344, v345, v346) = (v268, v320, v324);
															'l65: loop {
																'b75: {
																	v347 = any(&v344);
																	if v347 {
																		v355 = clt_r(v345, v346);
																		v356 = and_r(v344, v355);
																		v357 = any(&v356);
																		if v357 {
																			v361 = R(core::array::from_fn(|r| vshlq_u32(add_r(v345, v346).0[r], vdupq_n_s32(-1))));
																			v362 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v356, a0, v55, v361, v262);
																			v364 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v362.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v365 = and_r(v356, v364);
																			v366 = bic_r(v356, v364);
																			v368 = bsl_r(v365, add_r(v361, splat(1u32 as u32)), v345);
																			v369 = bsl_r(v366, v361, v346);
																			(v344, v345, v346) = (v356, v368, v369);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v351 = bsl_r(v268, add_r(v253, sub_r(v345, v320)), v253);
																v352 = orr_r(v254, v268);
																(v314, v315) = (v352, v351);
																break 'b56;
															}
														}
													} else {
														(v314, v315) = (v254, v253);
														break 'b56;
													}
												}
												v316 = bic_r(v255, v314);
												v317 = any(&v316);
												if v317 {
													v372 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
													v374 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v375 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v376 = v375;
													v377 = bic_r(v316, v376);
													v378 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v380 = lda_u32(add64(v378, splat64(36u64 as u64)), v377);
													v381 = bsl_r(v377, v380, splat(0u32 as u32));
													(v384, v385, v386) = (v316, splat(0u32 as u32), splat(4294967295u32 as u32));
													'l64: loop {
														'b72: {
															v387 = any(&v384);
															if v387 {
																v391 = clt_r(v385, v381);
																v394 = and_r(v391, ceq_r(v386, splat(4294967295u32 as u32)));
																v395 = and_r(v384, v394);
																v396 = any(&v395);
																if v396 {
																	v399 = (words2(v385)[first(&v395) & 7] as u32);
																	v400 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v395, v55, v399);
																	v402 = lda_u32(add64(v400, splat64(4u64 as u64)), v395);
																	v403 = ceq_r(v402, splat(2u32 as u32));
																	v404 = v403;
																	v405 = and_r(v395, v404);
																	v407 = lda_u32(add64(v400, splat64(0u64 as u64)), v405);
																	v408 = lda_u32(v213, v405);
																	v410 = and_r(v403, cge_r(v407, v408));
																	(v413, v414, v415) = (v395, splat(0u32 as u32), v410);
																	'l76: loop {
																		'b85: {
																			v416 = any(&v413);
																			if v416 {
																				v425 = lda_u32(v213, v413);
																				v428 = and_r(clt_r(v414, v425), v415);
																				v429 = and_r(v413, v428);
																				v430 = any(&v429);
																				if v430 {
																					v433 = add64(v400, splat64(8u64 as u64));
																					v437 = lda_u16(add64(v433, cat_w(mul_r(splat(2u32 as u32), v414), R([vdupq_n_u32(0); 2]))), v429);
																					v438 = v437;
																					v440 = lda_u64(add64(a0, splat64(280u64 as u64)), v429);
																					v447 = bsl_r(v429, ceq_r(v438, and_r((lo::<2, 4>(shrv64(v440, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v414), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v415);
																					if v430 {
																						v451 = bsl_r(v429, add_r(v414, splat(1u32 as u32)), v414);
																						(v413, v414, v415) = (v429, v451, v447);
																						continue 'l76;
																					} else {
																						v418 = v447;
																						break 'b85;
																					}
																				} else {
																					v418 = v415;
																					break 'b85;
																				}
																			} else {
																				v418 = v415;
																				break 'b85;
																			}
																		}
																		'b96: {
																			v420 = ceq_r(v418, R([vdupq_n_u32(0); 2]));
																			v421 = and_r(v395, v420);
																			v422 = bic_r(v395, v421);
																			v423 = any(&v422);
																			if v423 {
																				idc4f5c10970755b4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v422, a0, v400);
																				v455 = lda_u32(v236, v422);
																				v456 = lda_u32(v238, v422);
																				v458 = bsl_r(v422, sub_r(v455, v456), v386);
																				v461 = v458;
																				break 'b96;
																			} else {
																				v461 = v386;
																				break 'b96;
																			}
																		}
																		if v396 {
																			v464 = bsl_r(v395, add_r(v385, splat(1u32 as u32)), v385);
																			(v384, v385, v386) = (v395, v464, v461);
																			continue 'l64;
																		} else {
																			v389 = v461;
																			break 'b72;
																		}
																	}
																} else {
																	v389 = v386;
																	break 'b72;
																}
															} else {
																v389 = v386;
																break 'b72;
															}
														}
														if v317 {
															'b88: {
																v467 = ceq_r(v389, splat(4294967295u32 as u32));
																v468 = v467;
																v469 = and_r(v316, v468);
																v470 = lda_u32(v213, v469);
																v472 = and_r(v467, ceq_r(v470, splat(1u32 as u32)));
																v473 = v472;
																v474 = and_r(v316, v473);
																v475 = fla((cx.fp as u64).wrapping_add(800), 80);
																v476 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v478 = and_r(v472, ne64(v476, splat64(0u64 as u64)));
																v479 = v478;
																v480 = and_r(v316, v479);
																v481 = fla((cx.fp as u64).wrapping_add(808), 80);
																v482 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
																v485 = and_r(v478, cne_r(v482, splat(2u32 as u32)));
																v486 = and_r(v316, v485);
																v487 = any(&v486);
																if v487 {
																	v490 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																	v492 = lda_u64(add64(a0, splat64(280u64 as u64)), v486);
																	v496 = icc7541328887f151(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v486, v490, and_r((lo::<2, 4>(shr64(v492, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v498 = v496;
																	v500 = ne64(v498, splat64(0u64 as u64));
																	v501 = and_r(v486, v500);
																	v502 = any(&v501);
																	if v502 {
																		'b97: {
																			v515 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v516 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, a0, 0u32);
																			v517 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v518 = (l64(v498)[first(&v501) & 7] as u64);
																			v520 = eq64(v498, splat64(v518 as u64));
																			v521 = bic_r(v501, v520);
																			v522 = any(&v521);
																			if v522 {
																				i398580042e012710(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v498, v516);
																				v526 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			} else {
																				ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v518, v516);
																				v530 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v501, 8);
																		v534 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v535 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v536 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v538 = bsl_r(v501, sub_r(v535, v536), v389);
																		v505 = v538;
																		break 'b88;
																	} else {
																		v505 = v389;
																		break 'b88;
																	}
																} else {
																	v505 = v389;
																	break 'b88;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
															v507 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v508 = v507;
															v509 = bic_r(v316, v508);
															v510 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v512 = lda_u32(add64(v510, splat64(36u64 as u64)), v509);
															v513 = bsl_r(v509, v512, splat(0u32 as u32));
															(v540, v541, v542) = (v316, splat(0u32 as u32), v505);
															'l95: loop {
																'b104: {
																	v543 = any(&v540);
																	if v543 {
																		v553 = clt_r(v541, v513);
																		v556 = and_r(v553, ceq_r(v542, splat(4294967295u32 as u32)));
																		v557 = and_r(v540, v556);
																		v558 = any(&v557);
																		if v558 {
																			v561 = (words2(v541)[first(&v557) & 7] as u32);
																			v562 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v557, v55, v561);
																			v564 = lda_u32(add64(v562, splat64(4u64 as u64)), v557);
																			v565 = ceq_r(v564, splat(0u32 as u32));
																			v566 = v565;
																			v567 = and_r(v557, v566);
																			v569 = lda_u32(add64(v562, splat64(0u64 as u64)), v567);
																			v570 = lda_u32(v213, v567);
																			v572 = and_r(v565, ceq_r(v569, v570));
																			(v575, v576, v577) = (v557, splat(0u32 as u32), v572);
																			'l105: loop {
																				'b110: {
																					v578 = any(&v575);
																					if v578 {
																						v587 = lda_u32(v213, v575);
																						v590 = and_r(clt_r(v576, v587), v577);
																						v591 = and_r(v575, v590);
																						v592 = any(&v591);
																						if v592 {
																							v595 = add64(v562, splat64(8u64 as u64));
																							v599 = lda_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v576), R([vdupq_n_u32(0); 2]))), v591);
																							v600 = v599;
																							v602 = lda_u64(add64(a0, splat64(280u64 as u64)), v591);
																							v609 = bsl_r(v591, ceq_r(v600, and_r((lo::<2, 4>(shrv64(v602, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v576), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v577);
																							if v592 {
																								v613 = bsl_r(v591, add_r(v576, splat(1u32 as u32)), v576);
																								(v575, v576, v577) = (v591, v613, v609);
																								continue 'l105;
																							} else {
																								v580 = v609;
																								break 'b110;
																							}
																						} else {
																							v580 = v577;
																							break 'b110;
																						}
																					} else {
																						v580 = v577;
																						break 'b110;
																					}
																				}
																				'b116: {
																					v582 = ceq_r(v580, R([vdupq_n_u32(0); 2]));
																					v583 = and_r(v557, v582);
																					v584 = bic_r(v557, v583);
																					v585 = any(&v584);
																					if v585 {
																						(v620, v621, v622) = (v584, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v623 = any(&v620);
																								if v623 {
																									v632 = lda_u32(v213, v620);
																									v634 = clt_r(v621, v632);
																									v635 = and_r(v620, v634);
																									v636 = any(&v635);
																									if v636 {
																										v639 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																										v640 = (words2(v621)[first(&v635) & 7] as u32);
																										v641 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, a0, v640);
																										v643 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, v639, 0u32, v622, v641);
																										v644 = bsl_w(v635, v643, v622);
																										if v636 {
																											v648 = bsl_r(v635, add_r(v621, splat(1u32 as u32)), v621);
																											(v620, v621, v622) = (v635, v648, v644);
																											continue 'l115;
																										} else {
																											v625 = v644;
																											break 'b123;
																										}
																									} else {
																										v625 = v622;
																										break 'b123;
																									}
																								} else {
																									v625 = v622;
																									break 'b123;
																								}
																							}
																							v626 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																							v627 = (words2(v541)[first(&v584) & 7] as u32);
																							v628 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v584, v626, 0u32, v627, v625);
																							v630 = bsl_r(v584, (lo::<2, 4>(v628)), v542);
																							v618 = v630;
																							break 'b116;
																						}
																					} else {
																						v618 = v542;
																						break 'b116;
																					}
																				}
																				if v558 {
																					v652 = bsl_r(v557, add_r(v541, splat(1u32 as u32)), v541);
																					(v540, v541, v542) = (v557, v652, v618);
																					continue 'l95;
																				} else {
																					v545 = v618;
																					break 'b104;
																				}
																			}
																		} else {
																			v545 = v542;
																			break 'b104;
																		}
																	} else {
																		v545 = v542;
																		break 'b104;
																	}
																}
																v547 = ceq_r(v545, splat(4294967295u32 as u32));
																v548 = bic_r(v316, v547);
																v551 = bsl_r(v316, add_r(v315, bsl_r(v548, v545, v77)), v315);
																(v44, v45, v46) = (v51, v80, v551);
																continue 'l3;
															}
														} else {
															(v44, v45, v46) = (v51, v80, v315);
															continue 'l3;
														}
													}
												} else {
													(v44, v45, v46) = (v51, v80, v315);
													continue 'l3;
												}
											}
										} else {
											(v44, v45, v46) = (v51, v80, v253);
											continue 'l3;
										}
									} else {
										(v44, v45, v46) = (v51, v80, v242);
										continue 'l3;
									}
								} else {
									(v44, v45, v46) = (v51, v80, v106);
									continue 'l3;
								}
							} else {
								(v44, v45, v46) = (v51, v80, v106);
								continue 'l3;
							}
						} else {
							(v44, v45, v46) = (v51, v80, v46);
							continue 'l3;
						}
					} else {
						v42 = v46;
						break 'b4;
					}
				} else {
					v42 = v46;
					break 'b4;
				}
			}
		} else {
			v40 = ifdc856a08ea5b85a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v31);
			v42 = v40;
			break 'b4;
		}
	}
	return v42;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i148d04fcd96da425(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i149bd986a7b181d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<2>;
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

/// `rr_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i149c42b8a462d8aa(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14c413df723b6c83(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

