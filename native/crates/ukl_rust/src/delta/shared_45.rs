//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_ixmarks`, called.
pub(super) unsafe fn i69260cc553d031f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v143: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v201: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v202: R<2>;
	let mut v205: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = (l64(a1)[first(&v3)] as u64);
	v29 = eq64(a1, splat64(v27 as u64));
	v30 = bic_r(v3, v29);
	v31 = orr_r(v26, v30);
	v32 = (l64(a2)[first(&v3)] as u64);
	v34 = eq64(a2, splat64(v32 as u64));
	v35 = bic_r(v3, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		v39 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v3, 472);
		v41 = fla(cx.fp as u64 + 3804, 472);
		v42 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v43 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v42); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v44 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v45 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v44); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v46 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v48 = cge_r(v43, v46);
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v55 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v50, a0, v39, v43);
			v56 = fla(cx.fp as u64 + 22272, 472);
			cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 3584), &v50, 472);
			v58 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v50, a0, v56, v43);
			v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
			v64 = cne_r(v62, splat(0u32 as u32));
			v65 = and_r(v50, v64);
			v66 = orr_r(v49, v65);
			v67 = bic_r(v50, v66);
			v68 = any(&v67);
			if v68 {
				v71 = lda_u64(a1, v67);
				v76 = lda_u32(add64(v71, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v67);
				v77 = lda_u64(a1, v67);
				v78 = add64(a1, splat64(20u64 as u64));
				v79 = lda_u32(v78, v67);
				v84 = lda_u64(add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v67);
				v85 = add_r(v55, splat(32u32 as u32));
				v86 = (!3u32);
				v88 = cat_w(and_r(v85, splat(v86 as u32)), R([vdupq_n_u32(0); 2]));
				v91 = lda_u32(add64(a0, cat_w(v85, R([vdupq_n_u32(0); 2]))), v67);
				v95 = lo::<2, 4>(add64(v88, mul64(sx64(v91), splat64((4i64 as i64) as u64))));
				v96 = lo::<2, 4>(v84);
				v97 = fla(cx.fp as u64 + 3812, 472);
				v98 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 472);
				v105 = lda_u32(add64(a0, cat_w(add_r(v95, mul_r(splat(4u32 as u32), and_r(v96, sub_r(v98, splat(1u32 as u32))))), R([vdupq_n_u32(0); 2]))), v67);
				v107 = lo::<2, 4>(shr64(v84, (32u64 as u32) % 64));
				v108 = (!1u32);
				v109 = and_r(v107, splat(v108 as u32));
				(v112, v113, v114, v115) = (v67, v45, v9, splat(v10 as u32));
				'l7: loop {
					v116 = any(&v112);
					if v116 {
						v118 = cgt_r(v113, v105);
						v122 = and_r(v118, cgt_r(add_r(v113, splat(8u32 as u32)), v45));
						v123 = and_r(v112, v122);
						v124 = any(&v123);
						if v124 {
							'b16: {
								v127 = lda_u64(a1, v123);
								v128 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
								v136 = lda_u32(add64(v127, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v43, v128), v113), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v123);
								v137 = lda_u64(a1, v123);
								v138 = lda_u32(v78, v123);
								v143 = lda_u64(add64(v137, cat_w(add_r(v138, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 2]))), v123);
								v148 = cne_r(and_r((lo::<2, 4>(shr64(v143, (32u64 as u32) % 64))), splat(v108 as u32)), v109);
								v149 = and_r(v123, v148);
								v150 = bic_r(v123, v114);
								v151 = bic_r(v150, v149);
								v152 = bic_r(v151, v66);
								v153 = any(&v152);
								if v153 {
									'b17: {
										v156 = add64(v39, splat64(232u64 as u64));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v158 = bsl_r(v152, { let w0 = words2(v136); let w1 = words2(v157); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v159 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v160 = bsl_r(v152, { let w0 = words2(v76); let w1 = words2(v159); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v161 = add64(v39, splat64(56u64 as u64));
										v162 = cat_w(v43, R([vdupq_n_u32(0); 2]));
										v164 = add64(v161, mul64(v162, splat64(32u64 as u64)));
										v165 = add64(v39, splat64(16u64 as u64));
										v168 = lda_u32(add64(v165, mul64(v162, splat64(4u64 as u64))), v152);
										v169 = i54a1e2cf883a563a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v152, v156, v158, v160, v164, v168);
										v170 = v169;
										v171 = and_r(v152, v170);
										v172 = any(&v171);
										if v172 {
											v181 = add_r(v55, splat(48u32 as u32));
											v183 = cat_w(and_r(v181, splat(v86 as u32)), R([vdupq_n_u32(0); 2]));
											v186 = lda_u32(add64(a0, cat_w(v181, R([vdupq_n_u32(0); 2]))), v171);
											v191 = bsl_r(v171, (lo::<2, 4>(add64(v183, mul64(sx64(v186), splat64((4i64 as i64) as u64))))), v115);
											v195 = add64(a0, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 2])));
											v196 = lda_u32(v195, v171);
											sta_u32(v195, v171, orr_r(v196, splat(1u32 as u32)));
											v201 = v191;
											break 'b17;
										} else {
											v201 = v115;
											break 'b17;
										}
									}
									v202 = orr_r(v114, v152);
									(v175, v176) = (v202, v201);
									break 'b16;
								} else {
									(v175, v176) = (v114, v115);
									break 'b16;
								}
							}
							v177 = bic_r(v123, v175);
							v178 = bic_r(v177, v66);
							v179 = any(&v178);
							if v179 {
								v205 = bsl_r(v178, sub_r(v113, splat(1u32 as u32)), v113);
								(v112, v113, v114, v115) = (v178, v205, v175, v176);
								continue 'l7;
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
	} else {
		i905744087f37237b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, v27, v32, a3, a4);
		return ;
	}
}

/// `order_passes_again_inner`, called.
pub(super) unsafe fn i6933b71ead963111(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v173: R<2>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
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
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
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
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 2])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i59100548089a0189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words2(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words2(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
										v163 = i844fcb98eb031045(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words2(v168)[first(&v120)] as u32);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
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
				i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `merge_pscan_items_n`, called.
pub(super) unsafe fn i69559e8b8fd60f3f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v36);
	v38 = fla(cx.fp as u64 + 25600, 64);
	cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v2, 64);
	v40 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
	v44 = cne_r(v42, splat(0u32 as u32));
	v45 = bic_r(v2, v44);
	return bsl_r(v45, splat(1u32 as u32), splat(0u32 as u32));
}

/// `phase_enc`, called.
pub(super) unsafe fn i695ba94becbd06eb(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: i64;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v169: bool;
	let mut v159: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v171: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v199: bool;
	let mut v353: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: u64;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v389: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v396: R<2>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v408: R<4>;
	let mut v410: R<2>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<4>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v305: R<4>;
	let mut v309: u64;
	let mut v346: R<2>;
	let mut v438: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<4>;
	let mut v326: u64;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<2>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v33 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v37 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v38 = a0.wrapping_add(240u64);
	v39 = (((v38 as u64)) as *const u64).read_unaligned();
	v40 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v33 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v41 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v33 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v42 = ib77c9eae1029ec0f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v38, v35, v40);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v49 = fla(cx.fp as u64 + 12288, 32);
			if ((v37 == 2u32)) {
				v54 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v41, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v57 = v54;
				break 'b5;
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v58 = fla(cx.fp as u64 + 13312, 32);
			i50885ce63e1889be(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, v38, v40, 0u32, v57);
			v60 = fla(cx.fp as u64 + 41984, 32);
			cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v46, 32);
			cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v46, 32);
			v63 = mul_r(v41, splat(128u32 as u32));
			v64 = fla(cx.fp as u64 + 12304, 32);
			v65 = ld_u32(((cx.fp as u64 + 12304)) as *const u8, iota(0), 32);
			v66 = sub_r(v63, v65);
			v67 = fla(cx.fp as u64 + 12308, 32);
			v68 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v69 = add_r(v66, splat(128u32 as u32));
			v71 = clt_r(v68, v69);
			v72 = bic_r(v46, v71);
			v73 = bsl_r(v72, v69, v68);
			v74 = ceq_r(v42, splat(6u32 as u32));
			v75 = i63ac4050b9e7bd3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32));
			v76 = ia2f8bdcdbb3a6148(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32), v74);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v79 = i63ac4050b9e7bd3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v77, splat(1u32 as u32)));
			v80 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v82 = ia2f8bdcdbb3a6148(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v80, splat(1u32 as u32)), v74);
			v83 = cgt_r(v66, splat(0u32 as u32));
			v84 = v83;
			v85 = and_r(v46, v84);
			v86 = bic_r(v46, v84);
			v87 = any(&v85);
			if v87 {
				v90 = i63ac4050b9e7bd3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)));
				v93 = v90;
				break 'b8;
			} else {
				v93 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v94 = bsl_w(v86, splat64((0i64 as i64) as u64), v93);
			if v87 {
				v97 = ia2f8bdcdbb3a6148(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)), v74);
				v100 = v97;
				break 'b11;
			} else {
				v100 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v101 = bsl_w(v86, splat64((0i64 as i64) as u64), v100);
		(v103, v104) = (v46, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v105 = any(&v103);
				if v105 {
					v108 = clt_r(v104, v42);
					v109 = and_r(v103, v108);
					v110 = any(&v109);
					if v110 {
						v113 = fla(cx.fp as u64 + 15104, 48);
						v114 = cat_w(v104, R([vdupq_n_u32(0); 2]));
						v115 = mul64(v114, splat64(8u64 as u64));
						v116 = add64(v113, v115);
						v117 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v75, v76);
						sta_u64(v116, v109, v117);
						v119 = fla(cx.fp as u64 + 16640, 48);
						v120 = add64(v119, v115);
						v121 = lda_u64(v116, v109);
						v122 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v79, v82);
						v123 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v124 = i1622d7272cb015c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v121, v122, v123);
						sta_u64(v120, v109, v124);
						v126 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v126, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v129 = fla(cx.fp as u64 + 19712, 48);
						v130 = add64(v129, v115);
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v130, v109, splat64(v131 as u64));
						v133 = fla(cx.fp as u64 + 21248, 48);
						v134 = add64(v133, v115);
						v135 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v94, v101);
						sta_u64(v134, v109, v135);
						v137 = fla(cx.fp as u64 + 22784, 48);
						v138 = add64(v137, v115);
						sta_u64(v138, v109, splat64(((!0u64)) as u64));
						v141 = fla(cx.fp as u64 + 25856, 48);
						sta_u64(add64(v141, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v144 = fla(cx.fp as u64 + 24320, 48);
						sta_u64(add64(v144, v115), v109, splat64(0u64 as u64));
						v147 = fla(cx.fp as u64 + 27392, 48);
						sta_u64(add64(v147, v115), v109, splat64(v131 as u64));
						v150 = fla(cx.fp as u64 + 28928, 24);
						sta_u32(add64(v150, mul64(v114, splat64(4u64 as u64))), v109, splat(0u32 as u32));
						v154 = bic_r(v109, v45);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104) = (v154, v159);
							continue 'l12;
						} else {
							(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
							break 'b17;
						}
					} else {
						(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
						break 'b17;
					}
				} else {
					(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v169 = any(&v162);
					if v169 {
						v174 = clt_r(v163, v73);
						v175 = and_r(v162, v174);
						v176 = any(&v175);
						if v176 {
							v179 = i63ac4050b9e7bd3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163);
							v180 = ia2f8bdcdbb3a6148(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163, v74);
							v181 = v179;
							v184 = sub64(v181, v180);
							v185 = eor_r(v179, v180);
							v191 = bsl_r(v175, orr_r(v164, and_r(v74, lt64s(and_r(v185, eor_r(v179, v184)), splat64((0i64 as i64) as u64)))), v164);
							(v194, v195, v196, v197, v198) = (v175, splat(0u32 as u32), v165, v166, v168);
							'l25: loop {
								'b33: {
									v199 = any(&v194);
									if v199 {
										v209 = clt_r(v195, v42);
										v210 = and_r(v194, v209);
										v211 = any(&v210);
										if v211 {
											'b42: {
												v214 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v195, v179, v180);
												v215 = fla(cx.fp as u64 + 18176, 48);
												v216 = cat_w(v195, R([vdupq_n_u32(0); 2]));
												v217 = mul64(v216, splat64(8u64 as u64));
												v218 = add64(v215, v217);
												v219 = lda_u64(v218, v210);
												v221 = lt64s(v214, v219);
												v222 = and_r(v210, v221);
												v223 = bic_r(v210, v221);
												v224 = bsl_w(v222, v214, v196);
												v225 = lda_u64(v218, v223);
												v226 = bsl_w(v223, v225, v224);
												sta_u64(v218, v210, v226);
												v228 = fla(cx.fp as u64 + 19712, 48);
												v229 = add64(v228, v217);
												v230 = lda_u64(v229, v210);
												v232 = lt64s(v230, v214);
												v233 = and_r(v210, v232);
												v234 = bic_r(v210, v232);
												v235 = bsl_w(v233, v214, v197);
												v236 = lda_u64(v229, v234);
												v237 = bsl_w(v234, v236, v235);
												sta_u64(v229, v210, v237);
												v239 = fla(cx.fp as u64 + 28928, 24);
												v241 = add64(v239, mul64(v216, splat64(4u64 as u64)));
												v242 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
												v243 = v242;
												v244 = bic_r(v210, v243);
												v245 = fla(cx.fp as u64 + 21248, 48);
												v246 = add64(v245, v217);
												v247 = lda_u64(v246, v244);
												v250 = orr_r(v242, ne64(v214, v247));
												v251 = and_r(v210, v250);
												v252 = bic_r(v210, v250);
												v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v198));
												v255 = lda_u32(v241, v210);
												sta_u32(v241, v210, add_r(v255, v254));
												sta_u64(v246, v210, v214);
												v259 = fla(cx.fp as u64 + 33280, 16);
												v260 = fla(cx.fp as u64 + 15104, 48);
												v262 = lda_u64(add64(v260, v217), v210);
												v263 = fla(cx.fp as u64 + 16640, 48);
												v265 = lda_u64(add64(v263, v217), v210);
												v266 = fla(cx.fp as u64 + 33792, 16);
												ifbdd87677c106cdb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v214, v262, v163, v265);
												v268 = fla(cx.fp as u64 + 41472, 16);
												cpyb((cx.fp as u64 + 33792), (cx.fp as u64 + 41472), &v210, 16);
												cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 33792), &v210, 16);
												v271 = fla(cx.fp as u64 + 34304, 16);
												v272 = fla(cx.fp as u64 + 22784, 48);
												v273 = add64(v272, v217);
												v274 = lda_u64(v273, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v274, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v276 = fla(cx.fp as u64 + 34312, 16);
												v277 = fla(cx.fp as u64 + 25856, 48);
												v278 = add64(v277, v217);
												v279 = lda_u64(v278, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v279, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v281 = fla(cx.fp as u64 + 34816, 16);
												v282 = fla(cx.fp as u64 + 24320, 48);
												v283 = add64(v282, v217);
												v284 = lda_u64(v283, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v284, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v286 = fla(cx.fp as u64 + 34824, 16);
												v287 = fla(cx.fp as u64 + 27392, 48);
												v288 = add64(v287, v217);
												v289 = lda_u64(v288, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v289, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v291 = fla(cx.fp as u64 + 35328, 16);
												v292 = (l64(v271)[first(&v210)] as u64);
												v294 = eq64(v271, splat64(v292 as u64));
												v295 = bic_r(v210, v294);
												v296 = (l64(v259)[first(&v210)] as u64);
												v298 = eq64(v259, splat64(v296 as u64));
												v299 = bic_r(v210, v298);
												v300 = orr_r(v295, v299);
												v301 = any(&v300);
												if v301 {
													iae225d6f2e189d82(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v271, v259);
													v305 = fla(cx.fp as u64 + 38400, 16);
													cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 38400), &v210, 16);
													break 'b42;
												} else {
													i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v292, v296);
													v309 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), [(v309 as u64); 8], &v210, 16);
													break 'b42;
												}
											}
											'b45: {
												cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 35328), &v210, 16);
												v313 = fla(cx.fp as u64 + 35840, 16);
												v314 = (l64(v281)[first(&v210)] as u64);
												v316 = eq64(v281, splat64(v314 as u64));
												v317 = bic_r(v210, v316);
												v318 = orr_r(v317, v299);
												v319 = any(&v318);
												if v319 {
													if24ff9eaeff06486(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v281, v259);
													v322 = fla(cx.fp as u64 + 38400, 16);
													cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 38400), &v210, 16);
													break 'b45;
												} else {
													if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v314, v296);
													v326 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), [(v326 as u64); 8], &v210, 16);
													break 'b45;
												}
											}
											cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35840), &v210, 16);
											v330 = ld_u64(((cx.fp as u64 + 34304)) as *const u8, iota(0), 16);
											sta_u64(v273, v210, v330);
											v332 = ld_u64(((cx.fp as u64 + 34312)) as *const u8, iota(0), 16);
											sta_u64(v278, v210, v332);
											v334 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 16);
											sta_u64(v283, v210, v334);
											v336 = ld_u64(((cx.fp as u64 + 34824)) as *const u8, iota(0), 16);
											sta_u64(v288, v210, v336);
											v338 = bic_r(v210, v45);
											v339 = any(&v338);
											if v339 {
												v342 = bsl_r(v338, add_r(v195, splat(1u32 as u32)), v195);
												(v194, v195, v196, v197, v198) = (v338, v342, v226, v237, v254);
												continue 'l25;
											} else {
												(v201, v202, v203) = (v226, v237, v254);
												break 'b33;
											}
										} else {
											(v201, v202, v203) = (v196, v197, v198);
											break 'b33;
										}
									} else {
										(v201, v202, v203) = (v196, v197, v198);
										break 'b33;
									}
								}
								v204 = bic_r(v175, v45);
								v205 = bsl_r(v204, splat(if true { u32::MAX } else { 0 }), v167);
								v206 = any(&v204);
								if v206 {
									v346 = bsl_r(v204, add_r(v163, splat(1u32 as u32)), v163);
									(v162, v163, v164, v165, v166, v167, v168) = (v204, v346, v191, v201, v202, v205, v203);
									continue 'l17;
								} else {
									v171 = v191;
									break 'b24;
								}
							}
						} else {
							v171 = v164;
							break 'b24;
						}
					} else {
						v171 = v164;
						break 'b24;
					}
				}
				(v349, v350, v351, v352) = (v46, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v353 = any(&v349);
					if v353 {
						v356 = clt_r(v350, v42);
						v357 = and_r(v349, v356);
						v358 = any(&v357);
						if v358 {
							v361 = fla(cx.fp as u64 + 36864, 104);
							cpy(at((cx.fp as u64 + 36864), iota(0), 104), [(v38 as u64); 8], &v357, 104);
							v363 = fla(cx.fp as u64 + 36900, 104);
							v364 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 104);
							v365 = fla(cx.fp as u64 + 36952, 104);
							v366 = ld_u32(((cx.fp as u64 + 36952)) as *const u8, iota(0), 104);
							v373 = bsl_r(v357, add_r(v364, mul_r(add_r(mul_r(add_r(mul_r(v40, v366), v41), splat(6u32 as u32)), v350), splat(64u32 as u32))), v351);
							v375 = add64(splat64(v39 as u64), cat_w(v373, R([vdupq_n_u32(0); 2])));
							v376 = fla(cx.fp as u64 + 18176, 48);
							v377 = cat_w(v350, R([vdupq_n_u32(0); 2]));
							v378 = mul64(v377, splat64(8u64 as u64));
							v380 = lda_u64(add64(v376, v378), v357);
							{ let i = words2(v373); stj_u64(v357, v380, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v382 = add_r(v373, splat(8u32 as u32));
							v384 = add64(splat64(v39 as u64), cat_w(v382, R([vdupq_n_u32(0); 2])));
							v385 = fla(cx.fp as u64 + 19712, 48);
							v387 = lda_u64(add64(v385, v378), v357);
							{ let i = words2(v382); stj_u64(v357, v387, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v389 = add_r(v373, splat(16u32 as u32));
							v391 = add64(splat64(v39 as u64), cat_w(v389, R([vdupq_n_u32(0); 2])));
							v392 = fla(cx.fp as u64 + 22784, 48);
							v394 = lda_u64(add64(v392, v378), v357);
							{ let i = words2(v389); stj_u64(v357, v394, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v396 = add_r(v373, splat(24u32 as u32));
							v398 = add64(splat64(v39 as u64), cat_w(v396, R([vdupq_n_u32(0); 2])));
							v399 = fla(cx.fp as u64 + 25856, 48);
							v401 = lda_u64(add64(v399, v378), v357);
							{ let i = words2(v396); stj_u64(v357, v401, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v403 = add_r(v373, splat(32u32 as u32));
							v405 = add64(splat64(v39 as u64), cat_w(v403, R([vdupq_n_u32(0); 2])));
							v406 = fla(cx.fp as u64 + 24320, 48);
							v408 = lda_u64(add64(v406, v378), v357);
							{ let i = words2(v403); stj_u64(v357, v408, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v410 = add_r(v373, splat(40u32 as u32));
							v412 = add64(splat64(v39 as u64), cat_w(v410, R([vdupq_n_u32(0); 2])));
							v413 = fla(cx.fp as u64 + 27392, 48);
							v415 = lda_u64(add64(v413, v378), v357);
							{ let i = words2(v410); stj_u64(v357, v415, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v417 = add_r(v373, splat(56u32 as u32));
							v419 = add64(splat64(v39 as u64), cat_w(v417, R([vdupq_n_u32(0); 2])));
							v420 = fla(cx.fp as u64 + 28928, 24);
							v423 = lda_u32(add64(v420, mul64(v377, splat64(4u64 as u64))), v357);
							v426 = and_r(ceq_r(v350, splat(0u32 as u32)), v171);
							v427 = and_r(v357, v426);
							v428 = bic_r(v357, v426);
							v430 = bsl_r(v428, splat(0u32 as u32), bsl_r(v427, splat(65536u32 as u32), v352));
							{ let i = words2(v417); stj_u32(v357, orr_r(v423, v430), |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v433 = bic_r(v357, v45);
							v434 = any(&v433);
							if v434 {
								v438 = bsl_r(v433, add_r(v350, splat(1u32 as u32)), v350);
								(v349, v350, v351, v352) = (v433, v438, v373, v430);
								continue 'l26;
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
	} else {
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
pub(super) unsafe fn i69677c3b1a964144(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<4>;
	let mut v201: u64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v217: R<4>;
	let mut v221: u64;
	let mut v213: R<4>;
	let mut v214: bool;
	let mut v227: R<4>;
	let mut v231: u64;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v242: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v258: R<4>;
	let mut v259: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v272: R<4>;
	let mut v276: u64;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	v7 = k;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 99840);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v7, v59);
		v61 = bic_r(v7, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words2(v57)[first(&v61)] as u32);
				v67 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				'b12: {
					v125 = fla(cx.fp as u64 + 19968, 208);
					v126 = fla(cx.fp as u64 + 26624, 208);
					v127 = (l64(v74)[first(&v122)] as u64);
					v128 = (l64(v80)[first(&v122)] as u64);
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v127, v128, true);
					v130 = fla(cx.fp as u64 + 102400, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v122, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v122, 208);
					v133 = fla(cx.fp as u64 + 33280, 64);
					v134 = add64(v74, splat64(4u64 as u64));
					v135 = lda_u32(v134, v122);
					v136 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v135);
					v137 = fla(cx.fp as u64 + 20172, 208);
					v138 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v139 = fla(cx.fp as u64 + 35328, 64);
					v140 = (l64(v136)[first(&v122)] as u64);
					v142 = eq64(v136, splat64(v140 as u64));
					v143 = bic_r(v122, v142);
					v144 = any(&v143);
					if v144 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v136, v138);
						v148 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v122, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v140, v138);
						v152 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v122, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v122, 64);
					v156 = lda_u32(v134, v122);
					v157 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v156);
					v158 = fla(cx.fp as u64 + 37632, 104);
					v160 = lda_u32(add64(v74, splat64(12u64 as u64)), v122);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v160);
					v162 = fla(cx.fp as u64 + 82944, 64);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v122, 64);
					v164 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
					v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v122);
					v167 = fla(cx.fp as u64 + 40960, 104);
					v168 = (l64(v161)[first(&v122)] as u64);
					v170 = eq64(v161, splat64(v168 as u64));
					v171 = bic_r(v122, v170);
					v172 = (l64(v125)[first(&v122)] as u64);
					v174 = eq64(v125, splat64(v172 as u64));
					v175 = bic_r(v122, v174);
					v176 = orr_r(v171, v175);
					v177 = any(&v176);
					if v177 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v161, v125, v166);
						v180 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v122, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v168, v172, v166);
						v184 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v122, 104);
						break 'b15;
					}
				}
				'b20: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v122, 104);
					v188 = fla(cx.fp as u64 + 82944, 208);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v122, 208);
					v190 = fla(cx.fp as u64 + 83128, 208);
					v191 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
					v193 = lda_u32(add64(v191, splat64(0u64 as u64)), v122);
					v196 = clt_r(v93, add_r(v193, splat(8u32 as u32)));
					v197 = and_r(v122, v196);
					v198 = any(&v197);
					if v198 {
						'b21: {
							v200 = fla(cx.fp as u64 + 44288, 280);
							v201 = (l64(v125)[first(&v197)] as u64);
							v203 = eq64(v125, splat64(v201 as u64));
							v204 = bic_r(v197, v203);
							v205 = (l64(v157)[first(&v197)] as u64);
							v207 = eq64(v157, splat64(v205 as u64));
							v208 = bic_r(v197, v207);
							v209 = orr_r(v204, v208);
							v210 = any(&v209);
							if v210 {
								ia676fdd944c33950(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v125, v157);
								v217 = fla(cx.fp as u64 + 107008, 280);
								cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v197, 280);
								break 'b21;
							} else {
								ifedb31f3161a479b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v201, v205);
								v221 = (cx.fp as u64 + 107008);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v221 as u64); 8], &v197, 280);
								break 'b21;
							}
						}
						i55617c7c603e7558(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v157, v158, v200, v93);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v213 = fla(cx.fp as u64 + 53248, 216);
					v214 = any(&v175);
					if v214 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v125);
						v227 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v122, 216);
						break 'b24;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v172);
						v231 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v231 as u64); 8], &v122, 216);
						break 'b24;
					}
				}
				'b27: {
					v234 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
					v235 = fla(cx.fp as u64 + 60160, 216);
					if v214 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v125);
						v238 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v122, 216);
						break 'b27;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v172);
						v242 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v242 as u64); 8], &v122, 216);
						break 'b27;
					}
				}
				v246 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v247 = add_r(v234, v246);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v122, 64);
				v249 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v251 = lda_u32(add64(v249, splat64(4u64 as u64)), v122);
				v254 = clt_r(v93, mul_r(v247, v251));
				v255 = and_r(v122, v254);
				v256 = any(&v255);
				if v256 {
					'b32: {
						v258 = fla(cx.fp as u64 + 67072, 472);
						v259 = (l64(v125)[first(&v255)] as u64);
						v261 = eq64(v125, splat64(v259 as u64));
						v262 = bic_r(v255, v261);
						v263 = (l64(v157)[first(&v255)] as u64);
						v265 = eq64(v157, splat64(v263 as u64));
						v266 = bic_r(v255, v265);
						v267 = orr_r(v262, v266);
						v268 = any(&v267);
						if v268 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v125, v157);
							v272 = fla(cx.fp as u64 + 119808, 472);
							cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v255, 472);
							break 'b32;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v259, v263);
							v276 = (cx.fp as u64 + 119808);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v276 as u64); 8], &v255, 472);
							break 'b32;
						}
					}
					v279 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v280 = fla(cx.fp as u64 + 37656, 104);
					v281 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v282 = fla(cx.fp as u64 + 37660, 104);
					v283 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v285 = lda_u32(add64(v279, splat64(36u64 as u64)), v255);
					v287 = cne_r(v285, splat(0u32 as u32));
					v288 = bic_r(v255, v287);
					i69260cc553d031f2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v157, v158, v258, bsl_r(v288, v281, v283), v93);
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
		i6a602e887854714d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `own_of`, called.
pub(super) unsafe fn i69b643167bec5af4(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v42: u64;
	let mut v44: u64;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (cx.fp as u64 + 6912);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64 + 6920);
	(((v18 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
	v24 = (cx.fp as u64 + 6928);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
	v29 = (cx.fp as u64 + 6932);
	v30 = (cx.fp as u64 + 14592);
	ic16d842278ce6572(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v13);
	v32 = (cx.fp as u64 + 27648);
	{ let f = [(v32 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v30 as u64) as *mut u8, 64); }
	v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	(((v29 as u64)) as *mut u32).write_unaligned(v35);
	v37 = (cx.fp as u64 + 6936);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(((v37 as u64)) as *mut u8).write_unaligned((((v39 != 0u32)) as u8));
	v42 = v16.wrapping_add(32u64);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v42 as u64) as *mut u8, 208); }
	v44 = (cx.fp as u64 + 16896);
	{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v44 as u64) as *mut u8, 240); }
	return ;
}

/// `k0_pass_place_items_inner`, called.
pub(super) unsafe fn i69c1fa55bc7f6ac3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i36e66592074a9474(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_number`, called.
pub(super) unsafe fn i69d5633004154fc3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v149: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v162: R<2>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla(cx.fp as u64 + 768, 24);
					v41 = fla(cx.fp as u64 + 1536, 24);
					v42 = (l64(a0)[first(&v33)] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						ied76f8194c1520de(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla(cx.fp as u64 + 5632, 24);
						cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 5632), &v33, 24);
						break 'b8;
					} else {
						id510e4b58d347a38(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla(cx.fp as u64 + 5632, 24);
						cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 768), (cx.fp as u64 + 1536), &v33, 24);
				v58 = fla(cx.fp as u64 + 776, 24);
				v59 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				v60 = fla(cx.fp as u64 + 780, 24);
				v61 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 2]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 2]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 2]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = ib01045403377d460(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `probe_of2`, called.
pub(super) unsafe fn i6a2b9e5ad80ee925(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 6912, 352);
		v10 = fla(cx.fp as u64 + 18176, 352);
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, splat(a1 as u32));
			v18 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v1, 352);
			break 'b3;
		} else {
			i80c3f1e936a85965(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, v11, a1);
			v22 = (cx.fp as u64 + 58368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 352), [(v22 as u64); 8], &v1, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v1, 352);
	v26 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7192, 352);
	v29 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 7176, 352);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 7184, 352);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v1, 352);
	return ;
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe fn i6a381be495e14924(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = id599a5bf53911c5f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i4a706d3916a90ab5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i6a385537b31c0147(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `consolidate_ranges_inner`, called.
pub(super) unsafe fn i6a602e887854714d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v196: R<4>;
	let mut v200: u64;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v206: R<4>;
	let mut v210: u64;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v221: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v237: R<4>;
	let mut v238: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v250: R<4>;
	let mut v254: u64;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 99840);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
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
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 208);
				v110 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v64, v67, true);
				v112 = fla(cx.fp as u64 + 102400, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v97, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v97, 208);
				v115 = fla(cx.fp as u64 + 33280, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20172, 208);
				v120 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v121 = fla(cx.fp as u64 + 35328, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v97, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 37632, 104);
				v141 = (((v64.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 82944, 64);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 40960, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v97, 104);
					break 'b16;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v97, 104);
				v168 = fla(cx.fp as u64 + 82944, 208);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v97, 208);
				v170 = fla(cx.fp as u64 + 83128, 208);
				v171 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44288, 280);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							ia676fdd944c33950(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 107008, 280);
							cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v177, 280);
							break 'b22;
						} else {
							ifedb31f3161a479b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v181, v138);
							v200 = (cx.fp as u64 + 107008);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v200 as u64); 8], &v177, 280);
							break 'b22;
						}
					}
					i55617c7c603e7558(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 53248, 216);
				v193 = any(&v155);
				if v193 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v97, 216);
					break 'b25;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v210 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v210 as u64); 8], &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60160, 216);
				if v193 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v97, 216);
					break 'b28;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v221 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v221 as u64); 8], &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67072, 472);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 119808, 472);
						cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v234, 472);
						break 'b33;
					} else {
						i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v238, v138);
						v254 = (cx.fp as u64 + 119808);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v254 as u64); 8], &v234, 472);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 37656, 104);
				v259 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 37660, 104);
				v261 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				i69260cc553d031f2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn i6aa13db8acafb7c9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v194: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v270: bool;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v236: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v272: R<2>;
	let mut v238: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v299: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v254: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v369: u32;
	let mut v333: u32;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<2>;
	v10 = k;
	v40 = 0u32;
	v59 = (l64(a3)[first(&v10)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v10, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 40448);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v10, v73);
		v75 = bic_r(v10, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words2(v71)[first(&v75)] as u32);
				v81 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b14: {
					v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
					v141 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v136, v65, v140);
					v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
					v144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v136, v65, v143);
					v146 = lda_u32(add64(v94, splat64(12u64 as u64)), v136);
					v148 = lda_u32(add64(v94, splat64(8u64 as u64)), v136);
					v150 = lda_u32(add64(v144, splat64(320u64 as u64)), v136);
					v152 = ceq_r(v148, splat(4u32 as u32));
					v153 = and_r(v136, v152);
					v154 = any(&v153);
					if v154 {
						v158 = lda_u32(add64(v144, splat64(352u64 as u64)), v153);
						v159 = ceq_r(v158, splat(0u32 as u32));
						v160 = v159;
						v161 = bic_r(v153, v160);
						v163 = lda_u32(add64(v144, splat64(356u64 as u64)), v161);
						v166 = orr_r(v159, cne_r(v163, splat(0u32 as u32)));
						v167 = and_r(v153, v166);
						v168 = orr_r(v135, v167);
						v169 = bic_r(v153, v168);
						v170 = any(&v169);
						if v170 {
							v178 = lda_u32(add64(v144, splat64(364u64 as u64)), v169);
							v180 = lda_u32(add64(v144, splat64(368u64 as u64)), v169);
							(v183, v184, v185) = (v169, splat(0u32 as u32), splat(v40 as u32));
							'l15: loop {
								v186 = any(&v183);
								if v186 {
									v189 = clt_r(v184, v150);
									v190 = and_r(v183, v189);
									v191 = any(&v190);
									if v191 {
										'b31: {
											v194 = mul_r(splat(8u32 as u32), v184);
											v199 = add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
											v200 = lda_u32(v199, v190);
											v206 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v190);
											v207 = cne_r(v206, splat(0u32 as u32));
											v208 = ceq_r(v178, splat(1u32 as u32));
											v210 = and_r(v208, ceq_r(v200, splat(1u32 as u32)));
											v211 = v210;
											v212 = and_r(v190, v211);
											v218 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v212);
											v221 = and_r(v210, ceq_r(v218, v180));
											v222 = and_r(v190, v221);
											v223 = bic_r(v190, v221);
											v224 = any(&v222);
											if v224 {
												v227 = v207;
												v228 = and_r(v222, v227);
												v229 = bic_r(v222, v227);
												v231 = bsl_r(v229, splat(5u32 as u32), bsl_r(v228, splat(2u32 as u32), v185));
												sta_u32(v199, v222, v231);
												v235 = v231;
												break 'b31;
											} else {
												v235 = v185;
												break 'b31;
											}
										}
										'b41: {
											v236 = any(&v223);
											if v236 {
												v238 = ceq_r(v178, splat(2u32 as u32));
												v242 = and_r(and_r(v238, ceq_r(v200, splat(3u32 as u32))), v207);
												v243 = and_r(v223, v242);
												v244 = any(&v243);
												if v244 {
													sta_u32(v199, v243, splat(6u32 as u32));
													break 'b41;
												} else {
													break 'b41;
												}
											} else {
												break 'b41;
											}
										}
										v247 = bic_r(v190, v168);
										v248 = any(&v247);
										if v248 {
											v254 = bsl_r(v247, add_r(v184, splat(1u32 as u32)), v184);
											(v183, v184, v185) = (v247, v254, v235);
											continue 'l15;
										} else {
											v173 = v168;
											break 'b14;
										}
									} else {
										v173 = v168;
										break 'b14;
									}
								} else {
									v173 = v168;
									break 'b14;
								}
							}
						} else {
							v173 = v168;
							break 'b14;
						}
					} else {
						v173 = v135;
						break 'b14;
					}
				}
				v174 = bic_r(v136, v173);
				v175 = any(&v174);
				if v175 {
					'b25: {
						if v175 {
							(v259, v260, v261) = (0u32, splat(v40 as u32), splat64(0u64 as u64));
							'l24: loop {
								(v267, v268, v269) = (v174, splat(0u32 as u32), splat(0u32 as u32));
								'l28: loop {
									'b38: {
										v270 = any(&v267);
										if v270 {
											v281 = clt_r(v268, v150);
											v282 = and_r(v267, v281);
											v283 = any(&v282);
											if v283 {
												v286 = (words2(v146)[first(&v282)] as u32);
												v287 = (words2(v148)[first(&v282)] as u32);
												v288 = i98cf9f7e9b24dcd5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v282, v141, v144, v268, v286, v287);
												v290 = ceq_r(v288, splat(v259 as u32));
												v291 = and_r(v282, v290);
												v293 = bsl_r(v291, add_r(v269, splat(1u32 as u32)), v269);
												v294 = bic_r(v282, v173);
												v295 = any(&v294);
												if v295 {
													v299 = bsl_r(v294, add_r(v268, splat(1u32 as u32)), v268);
													(v267, v268, v269) = (v294, v299, v293);
													continue 'l28;
												} else {
													v272 = v293;
													break 'b38;
												}
											} else {
												v272 = v269;
												break 'b38;
											}
										} else {
											v272 = v269;
											break 'b38;
										}
									}
									'b49: {
										v274 = ceq_r(v272, splat(0u32 as u32));
										v275 = and_r(v174, v274);
										v276 = bic_r(v174, v275);
										v277 = bic_r(v276, v173);
										v278 = any(&v277);
										if v278 {
											v306 = lda_u32(add64(v88, splat64((((2u32.wrapping_add(v259) as u64)).wrapping_mul(4u64)) as u64)), v277);
											v307 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v277, v65, v306);
											v308 = (words2(v272)[first(&v277)] as u32);
											v309 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v277, v307, v308);
											v311 = ceq_r(v309, splat(4294967295u32 as u32));
											v312 = and_r(v277, v311);
											v313 = bic_r(v277, v311);
											v315 = bsl_r(v313, v309, bsl_r(v312, splat(268435455u32 as u32), v260));
											(v321, v322, v323, v324) = (v277, splat(0u32 as u32), v315, v261);
											'l48: loop {
												v325 = any(&v321);
												if v325 {
													v328 = clt_r(v322, v150);
													v329 = and_r(v321, v328);
													v330 = any(&v329);
													if v330 {
														'b62: {
															v333 = (words2(v146)[first(&v329)] as u32);
															v334 = (words2(v148)[first(&v329)] as u32);
															v335 = i98cf9f7e9b24dcd5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v329, v141, v144, v322, v333, v334);
															v337 = cne_r(v335, splat(v259 as u32));
															v338 = and_r(v329, v337);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v173);
															v341 = any(&v340);
															if v341 {
																sta_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v322), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v340, v323);
																v352 = cne_r(v323, splat(268435455u32 as u32));
																v353 = and_r(v340, v352);
																v355 = bsl_r(v353, add_r(v323, splat(1u32 as u32)), v323);
																v357 = bsl_w(v353, add64(v324, splat64(1u64 as u64)), v324);
																(v360, v361) = (v355, v357);
																break 'b62;
															} else {
																(v360, v361) = (v323, v324);
																break 'b62;
															}
														}
														v362 = bic_r(v329, v173);
														v363 = any(&v362);
														if v363 {
															v366 = bsl_r(v362, add_r(v322, splat(1u32 as u32)), v322);
															(v321, v322, v323, v324) = (v362, v366, v360, v361);
															continue 'l48;
														} else {
															(v318, v319) = (v315, v361);
															break 'b49;
														}
													} else {
														(v318, v319) = (v315, v324);
														break 'b49;
													}
												} else {
													(v318, v319) = (v315, v324);
													break 'b49;
												}
											}
										} else {
											(v318, v319) = (v260, v261);
											break 'b49;
										}
									}
									if v175 {
										v369 = v259.wrapping_add(1u32);
										if v175 {
											if ((v369 < 8u32)) {
												(v259, v260, v261) = (v369, v318, v319);
												continue 'l24;
											} else {
												v263 = v319;
												break 'b25;
											}
										} else {
											v263 = v319;
											break 'b25;
										}
									} else {
										v263 = v319;
										break 'b25;
									}
								}
							}
						} else {
							v263 = splat64(0u64 as u64);
							break 'b25;
						}
					}
					if v175 {
						v377 = add64(v144, splat64(344u64 as u64));
						v378 = lda_u64(v377, v174);
						sta_u64(v377, v174, add64(v378, v263));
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
			return ;
		}
	} else {
		i2ec6d55ff13271bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `item_digest`, called.
pub(super) unsafe fn i6ad1b4fcad838ca4(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v16: u32;
	let mut v22: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = ic45e006aba286ce9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, a1, v16);
				v19 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

