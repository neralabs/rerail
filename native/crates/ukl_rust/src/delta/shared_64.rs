//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_run_walk`, called.
pub(super) unsafe fn id199426da4784ca6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v128: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v3, 56);
		v30 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = i0e6e27015b4e5ad2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = (cx.fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v63 as u64) as *mut u8, 56);
				v65 = (((v63 as u64)) as *const u64).read_unaligned();
				v66 = (cx.fp as u64).wrapping_add(19488);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = add_r(splat(v67 as u32), a2);
				v72 = ld_u32((0u64.wrapping_add((v65 as u64))) as *const u8, ix_on(v57, v68), 4);
				v73 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, splat(a6 as u32), splat(a6 as u32));
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = ic378ea87ccefceef(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 2])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v124, 56);
											v132 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = i8d758ab8a3c853d3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = i2adc7c8a75c02368(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v170, a0, a1, orr_r(v102, splat(2147483648u32 as u32)), (1i64 as i32), a4, a5, v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									v188 = bsl_r(v147, v187, v84);
									(v83, v84, v85, v86, v87) = (v147, v188, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = splat(a6 as u32);
				break 'b5;
			}
		} else {
			v61 = splat(a6 as u32);
			break 'b5;
		}
	}
	return v61;
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn id1ab588b6ab67fcb(cx: Cx) {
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
	i27a9dacb0ca02af4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_semi_inner`, called.
pub(super) unsafe fn id1aebe5c99974662(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i0056016e4375372c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `order_passes_inner`, called.
pub(super) unsafe fn id1b87115601db7e5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i3d72772757c8c659(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = ie4fe79b120927e2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = i7f127556540232ea(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words2(v116)[first(&v93) & 7] as u32);
			v122 = (words2(v117)[first(&v93) & 7] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			i2edfdafd680b05b0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
pub(super) unsafe fn id21ffa2fb7faed4a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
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
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe fn id2275f79c83e4f82(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `state_live`, called.
pub(super) unsafe fn id22d9cdad8cf4eb8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i61b3b8fe66304199(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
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

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn id29dba2a45348079(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_bucket`, called.
pub(super) unsafe fn id29ec4579c474cfe(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v104: bool;
	let mut v93: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v106: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	'b3: {
		v2 = k;
		v24 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v24.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v30 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = iebc7af6948950cc6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v28, a1);
			v36 = 328u32.wrapping_add(4u32.wrapping_mul(v30));
			v39 = (((v26.wrapping_add(((v36 as u64))) as u64)) as *const u32).read_unaligned();
			(v43, v44, v45) = (v2, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l4: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v55 = clt_r(v44, splat(v39 as u32));
						v58 = and_r(v55, ceq_r(v45, splat(4294967295u32 as u32)));
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = v36.wrapping_add(4u32);
								v64 = mul_r(splat(5u32 as u32), v44);
								v67 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(0u32 as u32))));
								v70 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v67), 1);
								v71 = ceq_r(v70, a2);
								v72 = v71;
								v73 = and_r(v59, v72);
								v74 = any(&v73);
								if v74 {
									v79 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(1u32 as u32))));
									v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v73, v79), 1);
									v84 = bsl_r(v73, ceq_r(v82, v34), v71);
									v87 = v84;
									break 'b14;
								} else {
									v87 = v71;
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v59, v88);
							v90 = bsl_r(v89, v44, v45);
							if v60 {
								v93 = bsl_r(v59, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v59, v93, v90);
								continue 'l4;
							} else {
								v48 = v90;
								break 'b9;
							}
						} else {
							v48 = v45;
							break 'b9;
						}
					} else {
						v48 = v45;
						break 'b9;
					}
				}
				v50 = ceq_r(v48, splat(4294967295u32 as u32));
				v51 = and_r(v2, v50);
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					v98 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v101, v102, v103) = (v52, splat(0u32 as u32), v98);
					'l15: loop {
						'b22: {
							v104 = any(&v101);
							if v104 {
								v136 = add_r(a1, splat(8u32 as u32));
								v139 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v101, v136), 1);
								v141 = clt_r(v102, v139);
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									'b25: {
										v149 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v102.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v158 = i9c8f216c0ed5ae16(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v150, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102)))));
											v159 = v158;
											v163 = bsl_r(v150, mul_r(eor_r(v103, (lo::<2, 4>(v159))), splat(2246822519u32 as u32)), v103);
											v168 = bsl_r(v150, mul_r(eor_r(v163, (lo::<2, 4>(shr64(v159, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v103);
											v171 = v168;
											break 'b25;
										} else {
											v171 = v103;
											break 'b25;
										}
									}
									v172 = bic_r(v142, v51);
									v173 = any(&v172);
									if v173 {
										v176 = bsl_r(v172, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103) = (v172, v176, v171);
										continue 'l15;
									} else {
										v106 = v171;
										break 'b22;
									}
								} else {
									v106 = v103;
									break 'b22;
								}
							} else {
								v106 = v103;
								break 'b22;
							}
						}
						v108 = eor_r(v106, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v109 = v36.wrapping_add(4u32);
						v110 = mul_r(splat(5u32 as u32), v48);
						v113 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(4u32 as u32))));
						v116 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v113), 1);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(v116)[last(&v52)] as u32));
						v120 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(3u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v120), 1);
						v126 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(2u32 as u32))));
						v129 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v126), 1);
						v134 = bsl_r(v52, add_r(v123, mul_r(splat(4u32 as u32), and_r(v108, sub_r(v129, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v41 = v134;
						break 'b3;
					}
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b3;
				}
			}
		}
	}
	return v41;
}

/// `fx_own`, called.
pub(super) unsafe fn id30f4e7ee48f685f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `delta_start`, called.
pub(super) unsafe fn id346ce58fba75d72(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, splat(a1 as u32), splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `rl_col`, called.
pub(super) unsafe fn id34828185720a773(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `chains_place_items`'s chunk of every lane.
pub(super) unsafe fn id35b0bb291a90183(cx: Cx) {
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
	if797a3434fb623b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_measure`, called.
pub(super) unsafe fn id3e970a3c6456075(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v5: R<2>;
	let mut v15: R<2>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v231: i64;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<4>;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	'b3: {
		v5 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), a2));
		v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v36 = add_r(v32, splat(4u32 as u32));
		v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v40 = add_r(v32, splat(8u32 as u32));
		v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v44 = add_r(v32, splat(12u32 as u32));
		v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v48 = (v28 == 4294967295u32);
		if v48 {
			v54 = splat(if v48 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v51 = ia28861ce82a7fdd3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v5, a0, v28);
			v52 = cge_r(a2, v51);
			v54 = v52;
			break 'b3;
		}
	}
	'b6: {
		v55 = v54;
		v56 = bic_r(v5, v55);
		v57 = any(&v56);
		if v57 {
			v59 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v56, a0, v28, a2);
			v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 2])), v54);
			v64 = v61;
			break 'b6;
		} else {
			v64 = v54;
			break 'b6;
		}
	}
	v65 = v64;
	v66 = and_r(v5, v65);
	v67 = bic_r(v5, v66);
	v70 = ceq_r(bsl_r(v67, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
	v71 = and_r(v5, v70);
	v72 = bic_r(v5, v71);
	v73 = any(&v72);
	if v73 {
		v75 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v28, a2);
		v76 = fla((cx.fp as u64).wrapping_add(18688), 80);
		ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v75);
		v78 = fla((cx.fp as u64).wrapping_add(30720), 80);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v72, 80);
		v80 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, v76, a2, splat(0u32 as u32));
		v81 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v28, a2);
		ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v81);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v72, 80);
		v84 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, v76, a2, splat(1u32 as u32));
		v85 = i6ff4b43275bfae7d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, a1, v80, v84);
		v86 = ia0867e30c7c0f04f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, v80, v84, true, (0i64 as i64), (0i64 as i64));
		(v89, v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v72, v86, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v99 = any(&v89);
				if v99 {
					v108 = cne_r(v90, splat(4294967295u32 as u32));
					v109 = and_r(v89, v108);
					v110 = any(&v109);
					if v110 {
						'b21: {
							v113 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v90);
							v114 = bsl_w(v109, v113, v91);
							v115 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v90);
							v116 = bsl_w(v109, v115, v92);
							v117 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v93);
							v118 = i8a466901cc97258a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v80, v84, v114, v116);
							v120 = bsl_r(v109, add_r(v94, splat(1u32 as u32)), v94);
							v121 = cgt_r(v118, splat(16u32 as u32));
							v124 = and_r(v121, ceq_r(v95, splat(0u32 as u32)));
							v125 = and_r(v109, v124);
							v126 = bsl_r(v125, splat(2u32 as u32), v95);
							v127 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, a0, v30, v90);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, a0, v127);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v109, 80);
							v130 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, v76, v90, splat(4u32 as u32));
							v132 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
							v135 = eq64(v130, splat64(((v132 as i64)) as u64));
							v136 = and_r(v109, v135);
							v137 = any(&v136);
							if v137 {
								'b24: {
									v140 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, a0, v30, v90);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, a0, v140);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v136, 80);
									v143 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, v76, v90, splat(5u32 as u32));
									v145 = ceq_r(v118, splat(0u32 as u32));
									v146 = bic_r(v136, v145);
									v149 = ic25d16ae55148404(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v136, a1, v143, bsl_r(v146, sub_r(v118, splat(1u32 as u32)), splat(0u32 as u32)));
									v151 = cne_r(v149, splat(4294967295u32 as u32));
									v152 = and_r(v136, v151);
									v153 = bic_r(v136, v151);
									v154 = any(&v152);
									if v154 {
										v164 = i0b57bf1c520b7b8d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v152, a1, v149);
										v166 = cgt_r(v164, v118);
										v167 = bic_r(v152, v166);
										v170 = bsl_r(v152, add_r(v96, bsl_r(v167, v118, v164)), v96);
										v173 = v170;
										break 'b24;
									} else {
										v173 = v96;
										break 'b24;
									}
								}
								v175 = ceq_r(v126, splat(0u32 as u32));
								v176 = and_r(v153, v175);
								v177 = bsl_r(v176, splat(10u32 as u32), v126);
								(v157, v158, v159) = (v136, v173, v177);
								break 'b21;
							} else {
								(v157, v158, v159) = (v15, v96, v126);
								break 'b21;
							}
						}
						'b30: {
							v160 = bic_r(v109, v157);
							v161 = bic_r(v160, v71);
							v162 = any(&v161);
							if v162 {
								v180 = bsl_r(v161, add_r(v158, v118), v158);
								v181 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, a0, v30, v90);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, a0, v181);
								cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v161, 80);
								v184 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, v76, v90, splat(4u32 as u32));
								v186 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
								v189 = eq64(v184, splat64(((v186 as i64)) as u64));
								v190 = and_r(v161, v189);
								v191 = orr_r(v157, v190);
								v192 = bic_r(v161, v191);
								v193 = bic_r(v192, v71);
								v194 = any(&v193);
								if v194 {
									v205 = bsl_r(v193, add_r(v97, splat(1u32 as u32)), v97);
									v206 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, a0, v30, v90);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, a0, v206);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v193, 80);
									v209 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, v76, v90, splat(5u32 as u32));
									v210 = ib62d0b154d4782c4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v193, a1, v209, v118);
									v212 = ceq_r(v210, splat(4294967295u32 as u32));
									v213 = and_r(v193, v212);
									v214 = bic_r(v193, v212);
									v216 = bsl_r(v213, add_r(v98, splat(1u32 as u32)), v98);
									v217 = ceq_r(v85, R([vdupq_n_u32(0); 2]));
									v219 = and_r(v217, cne_r(v210, splat(6u32 as u32)));
									v222 = and_r(v219, ceq_r(v159, splat(0u32 as u32)));
									v223 = and_r(v214, v222);
									v224 = bsl_r(v223, splat(3u32 as u32), v159);
									(v197, v198, v199, v200) = (v224, v180, v205, v216);
									break 'b30;
								} else {
									(v197, v198, v199, v200) = (v159, v180, v97, v98);
									break 'b30;
								}
							} else {
								(v197, v198, v199, v200) = (v159, v158, v97, v98);
								break 'b30;
							}
						}
						v201 = bic_r(v109, v71);
						v202 = any(&v201);
						if v202 {
							v227 = iff89a64e3e6ac74d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v201, a0, v80, v84, v117, v114, v116);
							v228 = bsl_r(v201, v227, v90);
							(v89, v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v201, v228, v114, v116, v117, v120, v197, v198, v199, v200);
							continue 'l9;
						} else {
							(v101, v102, v103, v104, v105) = (v120, v197, v198, v199, v200);
							break 'b14;
						}
					} else {
						(v101, v102, v103, v104, v105) = (v94, v95, v96, v97, v98);
						break 'b14;
					}
				} else {
					(v101, v102, v103, v104, v105) = (v94, v95, v96, v97, v98);
					break 'b14;
				}
			}
			if v73 {
				'b27: {
					v231 = ((-1i64 as i32) as i64);
					v232 = ia02f6f41be149642(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, v80, v84, v231, v231);
					v234 = cgt_r(v101, splat(64u32 as u32));
					v235 = and_r(v72, v234);
					v236 = bic_r(v72, v234);
					v237 = bsl_r(v235, splat(1u32 as u32), v102);
					v238 = cgt_r(v232, splat(16u32 as u32));
					v241 = and_r(v238, ceq_r(v237, splat(0u32 as u32)));
					v242 = and_r(v236, v241);
					v243 = bsl_r(v242, splat(2u32 as u32), v237);
					v245 = cne_r(v243, splat(0u32 as u32));
					v246 = and_r(v72, v245);
					v247 = any(&v246);
					if v247 {
						{ let i = words2(v44); stj_u32(v246, v243, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = orr_r(v71, v246);
						v254 = v251;
						break 'b27;
					} else {
						v254 = v71;
						break 'b27;
					}
				}
				v255 = bic_r(v72, v254);
				v256 = any(&v255);
				if v256 {
					v258 = v85;
					v259 = bic_r(v255, v258);
					v261 = add_r(v101, bsl_r(v259, splat(1u32 as u32), splat(0u32 as u32)));
					v264 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v261, splat(1u32 as u32))));
					{ let i = words2(v32); stj_u32(v255, add_r(v264, mul_r(splat(4u32 as u32), add_r(v103, v232))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v36); stj_u32(v255, bsl_r(v259, add_r(splat(2u32 as u32), v104), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v40); stj_u32(v255, orr_r(v261, R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
}

/// `wv_xbound`, called.
pub(super) unsafe fn id3f735f85760fb63(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v68: bool;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v113: u32;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v309: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(a1, splat(4u32 as u32));
		v35 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v32), 1);
		v36 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v25, v35);
		v37 = add_r(a1, splat(12u32 as u32));
		v39 = add64(splat64(v27 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
		v40 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v37), 1);
		v42 = and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v44 = ceq_r(v36, splat(4294967295u32 as u32));
		v45 = and_r(v1, v44);
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v50 = ceq_r(v42, splat(2u32 as u32));
				v51 = and_r(v46, v50);
				v52 = bic_r(v46, v50);
				v53 = any(&v51);
				if v53 {
					'b9: {
						v58 = a0.wrapping_add(208u64);
						v59 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v51, v25, v58, v36);
						v61 = cne_r(v59, splat(4294967295u32 as u32));
						v62 = and_r(v51, v61);
						v63 = any(&v62);
						if v63 {
							v70 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), [(v58 as u64); 8], &v62, 56);
							v72 = fla((cx.fp as u64).wrapping_add(35848), 56);
							v73 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v78 = lda_u32(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 2]))), v62);
							v79 = ic0e818d5678b31c8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v62, v58, v59);
							v81 = clt_r(v78, v79);
							v82 = bic_r(v62, v81);
							v85 = bsl_r(v62, bsl_r(v82, splat(0u32 as u32), sub_r(v79, v78)), splat(0u32 as u32));
							v86 = orr_r(v45, v62);
							(v89, v90) = (v86, v85);
							break 'b9;
						} else {
							(v89, v90) = (v45, splat(0u32 as u32));
							break 'b9;
						}
					}
					v91 = bic_r(v51, v89);
					v92 = any(&v91);
					if v92 {
						v94 = fla((cx.fp as u64).wrapping_add(35840), 56);
						cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), [(v58 as u64); 8], &v91, 56);
						v96 = fla((cx.fp as u64).wrapping_add(35880), 56);
						v97 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v98 = cle_r(v97, splat(1u32 as u32));
						v99 = v98;
						v100 = bic_r(v91, v99);
						v101 = fla((cx.fp as u64).wrapping_add(35884), 56);
						v102 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v106 = ceq_r(orr_r(v98, ceq_r(v102, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v107 = and_r(v91, v106);
						v108 = bsl_r(v107, splat(0u32 as u32), v90);
						v109 = orr_r(v89, v107);
						(v66, v67) = (v108, v109);
						break 'b8;
					} else {
						(v66, v67) = (v90, v89);
						break 'b8;
					}
				} else {
					(v66, v67) = (splat(0u32 as u32), v45);
					break 'b8;
				}
			}
			'b16: {
				v68 = any(&v52);
				if v68 {
					'b17: {
						v113 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v120 = (((v29.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v113.wrapping_mul(v31).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v122 = ib2dfb50495877b6b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, a0, v36, v42, ((v120 as i32)));
						v124 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, v25, a0.wrapping_add(208u64), v36);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v52, v126);
						v128 = bic_r(v52, v126);
						v129 = any(&v127);
						if v129 {
							v137 = ieb49be28425d9e9b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v127, a0, a1, v124);
							v140 = v137;
							break 'b17;
						} else {
							v140 = splat(v12 as u32);
							break 'b17;
						}
					}
					v141 = bsl_r(v128, splat(0u32 as u32), v140);
					v143 = ceq_r(v122, splat(4294967295u32 as u32));
					v144 = and_r(v52, v143);
					v145 = bsl_r(v144, v141, v66);
					v146 = orr_r(v67, v144);
					v147 = bic_r(v52, v146);
					v148 = any(&v147);
					if v148 {
						'b29: {
							v150 = ceq_r(v42, splat(4u32 as u32));
							v151 = v150;
							v152 = and_r(v147, v151);
							v153 = any(&v152);
							if v153 {
								v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
								v162 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v152, v159), 1);
								v164 = bsl_r(v152, ceq_r(v162, splat(4294967295u32 as u32)), v150);
								v167 = v164;
								break 'b29;
							} else {
								v167 = v150;
								break 'b29;
							}
						}
						v168 = v167;
						v169 = and_r(v147, v168);
						v170 = bsl_r(v169, splat(0u32 as u32), v145);
						v171 = orr_r(v146, v169);
						v172 = bic_r(v147, v171);
						v173 = any(&v172);
						if v173 {
							v175 = fla((cx.fp as u64).wrapping_add(10752), 368);
							v176 = fla((cx.fp as u64).wrapping_add(22528), 368);
							i9e2d2ee1afa77603(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, a0, a1, v36, v122);
							v178 = fla((cx.fp as u64).wrapping_add(70656), 368);
							cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v172, 368);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v172, 368);
							idd3a5cf378cf6e22(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, splat64(a0 as u64), v175, v36, v124);
							v182 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, v175);
							v184 = bsl_r(v172, add_r(v182, v141), v170);
							v185 = orr_r(v171, v172);
							(v132, v133) = (v185, v184);
							break 'b16;
						} else {
							(v132, v133) = (v171, v170);
							break 'b16;
						}
					} else {
						(v132, v133) = (v146, v145);
						break 'b16;
					}
				} else {
					(v132, v133) = (v67, v66);
					break 'b16;
				}
			}
			v134 = bic_r(v46, v132);
			v135 = any(&v134);
			if v135 {
				'b28: {
					v188 = mul_r(splat(8u32 as u32), v36);
					v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(2u32 as u32))));
					v194 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v191), 1);
					v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(3u32 as u32))));
					v200 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v197), 1);
					v201 = ie97e584a0d4606ad(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0, v194);
					v202 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v134, v37), 1);
					v206 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v202.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v207 = bic_r(v134, v206);
					v208 = bsl_r(v207, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v209 = i4c107dae5ab22c67(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0);
					v210 = a0.wrapping_add(208u64);
					v211 = i81d62687cfb27141(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, v208, splat(if v209 { u32::MAX } else { 0 }));
					v213 = i81d62687cfb27141(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, sub_r(R([vdupq_n_u32(0); 2]), v208), splat(if v209 { u32::MAX } else { 0 }));
					v215 = ceq_r(v200, splat(4294967295u32 as u32));
					v216 = and_r(v134, v215);
					v217 = any(&v216);
					if v217 {
						v220 = ceq_r(v194, splat(4294967295u32 as u32));
						v223 = orr_r(v220, ceq_r(v213, R([vdupq_n_u32(0); 2])));
						v224 = and_r(v216, v223);
						v225 = bsl_r(v224, splat(0u32 as u32), v133);
						v226 = orr_r(v132, v224);
						v227 = bic_r(v216, v226);
						v228 = any(&v227);
						if v228 {
							v236 = fla((cx.fp as u64).wrapping_add(11776), 368);
							v237 = fla((cx.fp as u64).wrapping_add(23552), 368);
							ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, a0, v194);
							v239 = fla((cx.fp as u64).wrapping_add(53760), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v227, 368);
							cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v227, 368);
							v242 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, v236);
							v243 = bsl_r(v227, v242, v225);
							v244 = orr_r(v226, v227);
							(v231, v232) = (v244, v243);
							break 'b28;
						} else {
							(v231, v232) = (v226, v225);
							break 'b28;
						}
					} else {
						(v231, v232) = (v132, v133);
						break 'b28;
					}
				}
				v233 = bic_r(v134, v231);
				v234 = any(&v233);
				if v234 {
					'b36: {
						v247 = v211;
						v248 = and_r(v233, v247);
						v249 = bic_r(v233, v247);
						v250 = any(&v248);
						if v250 {
							v253 = ie97e584a0d4606ad(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v248, a0, v200);
							v254 = sub_r(v253, v201);
							v257 = v254;
							break 'b36;
						} else {
							v257 = splat(v12 as u32);
							break 'b36;
						}
					}
					v258 = bsl_r(v249, splat(0u32 as u32), v257);
					v259 = ceq_r(v194, splat(4294967295u32 as u32));
					v262 = orr_r(v259, ceq_r(v213, R([vdupq_n_u32(0); 2])));
					v263 = and_r(v233, v262);
					v264 = bsl_r(v263, v258, v232);
					v265 = orr_r(v231, v263);
					v266 = bic_r(v233, v265);
					v267 = any(&v266);
					if v267 {
						(v271, v272) = (v266, v200);
						'l39: loop {
							'b44: {
								v273 = any(&v271);
								if v273 {
									v284 = cne_r(v272, splat(4294967295u32 as u32));
									v287 = and_r(v284, cne_r(v272, v194));
									v288 = and_r(v271, v287);
									v289 = any(&v288);
									if v289 {
										v292 = fla((cx.fp as u64).wrapping_add(12288), 80);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v288, a0, v272);
										v294 = fla((cx.fp as u64).wrapping_add(44544), 80);
										cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v288, 80);
										v297 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v298 = bsl_r(v288, v297, v272);
										v299 = bic_r(v288, v265);
										(v271, v272) = (v299, v298);
										continue 'l39;
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							v276 = cne_r(v272, v194);
							v277 = and_r(v266, v276);
							v279 = bsl_r(v277, add_r(v258, v201), v264);
							v280 = orr_r(v265, v277);
							v281 = bic_r(v266, v280);
							v282 = any(&v281);
							if v282 {
								(v304, v305, v306) = (v281, v200, v258);
								'l47: loop {
									'b52: {
										v307 = any(&v304);
										if v307 {
											v312 = cne_r(v305, v194);
											v313 = and_r(v304, v312);
											v314 = any(&v313);
											if v314 {
												v317 = fla((cx.fp as u64).wrapping_add(12288), 80);
												v318 = fla((cx.fp as u64).wrapping_add(14848), 80);
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v313, a0, v305);
												v320 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v313, 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v313, 80);
												v323 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v313, v317);
												v325 = bsl_r(v313, add_r(v306, v323), v306);
												v326 = fla((cx.fp as u64).wrapping_add(12340), 80);
												v327 = ld_u32(((cx.fp as u64).wrapping_add(12340)) as *const u8, iota(0), 80);
												v328 = bsl_r(v313, v327, v305);
												v329 = bic_r(v313, v280);
												(v304, v305, v306) = (v329, v328, v325);
												continue 'l47;
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v309 = bsl_r(v281, v306, v279);
									v56 = v309;
									break 'b5;
								}
							} else {
								v56 = v279;
								break 'b5;
							}
						}
					} else {
						v56 = v264;
						break 'b5;
					}
				} else {
					v56 = v232;
					break 'b5;
				}
			} else {
				v56 = v133;
				break 'b5;
			}
		} else {
			v56 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `po_holds`, called.
pub(super) unsafe fn id40c98527dc1391d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v46: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v65: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a1)[first(&v3) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = idf54cab85b659963(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a1, splat(a2 as u32));
			(v29, v30, v31, v32) = (v3, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, v23);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = fla((cx.fp as u64).wrapping_add(9984), 8);
							{ let i = words2(iota(0)); stj_u64(v42, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v48 = (words2(v30)[first(&v42) & 7] as u32);
							v49 = id662a9712fc125ce(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, a1, splat(a2 as u32), v48, v46);
							v50 = ceq_r(v49, splat(1u32 as u32));
							v51 = v50;
							v52 = and_r(v42, v51);
							v53 = ld64n((cx.fp as u64).wrapping_add(9984) as u64);
							v56 = and_r(v50, eq64(v53, a3));
							v57 = and_r(v42, v56);
							v58 = bsl_r(v57, splat(if true { u32::MAX } else { 0 }), v31);
							v59 = orr_r(v32, v57);
							v60 = bic_r(v42, v59);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v60, v65, v58, v59);
								continue 'l3;
							} else {
								(v35, v36) = (v59, v58);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v3, v35);
				v38 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = id7181c688a67294d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, v16, a2, a3);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `row_is`, called.
pub(super) unsafe fn id468495cee358bc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, v19);
					v36 = i1b209e01bb4ccf6c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `k0_pass_docs_inner`, called.
pub(super) unsafe fn id46dfbbfe26240e9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v20: R<2>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v130: R<2>;
	let mut v127: u32;
	let mut v128: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v144: R<2>;
	let mut v172: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<4>;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v191: u32;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v216: u64;
	let mut v217: R<2>;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v239: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v246: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	v20 = k;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(8704);
	v79 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, a5, a3, a29);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v88 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v104 = a29.wrapping_sub(v88);
			v105 = ceq_r(a30, splat(0u32 as u32));
			v106 = v105;
			v107 = and_r(v20, v106);
			v108 = any(&v107);
			if v108 {
				'b8: {
					v110 = a27.wrapping_add(0u64);
					v115 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v116 = (v104 >= v115);
					if v116 {
						v130 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v127 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v128 = (v127 != 0u32);
							if v128 {
								v143 = splat(if v128 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v139 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v141 = bsl_r(v107, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
								v143 = v141;
								break 'b13;
							}
						}
						v144 = bsl_r(v107, v143, splat(if v116 { u32::MAX } else { 0 }));
						v130 = v144;
						break 'b8;
					}
				}
				v131 = v130;
				v132 = bic_r(v107, v131);
				v134 = (words2(bsl_r(v132, splat(0u32 as u32), splat(1u32 as u32)))[first(&v107) & 7] as u32);
				(((v110 as u64)) as *mut u32).write_unaligned(v134);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v121 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v122 = (v121 != 0u32);
		if v122 {
			return ;
		} else {
			v148 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, v78, v148);
			v150 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v78 as u64) as *const u8, (v150 as u64) as *mut u8, 176);
			v152 = (((v95 as u64)) as *const u64).read_unaligned();
			v154 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v20, v150, ((v152 as u32)));
			v156 = (((v92.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, v78, v156);
			v159 = (((v154.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v165 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v20, v103, 2u32, splat64(((436u32.wrapping_add(4u32.wrapping_mul((((v159 as u32)).wrapping_add(1u32)))) as u64)) as u64));
			v167 = ceq_r(v165, R([vdupq_n_u32(0); 2]));
			v168 = and_r(v20, v167);
			v169 = bic_r(v20, v168);
			v170 = any(&v169);
			if v170 {
				'b18: {
					v172 = (v104 == 0u32);
					if v172 {
						v177 = v105;
						break 'b18;
					} else {
						v177 = splat(if v172 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b21: {
					v178 = v177;
					v179 = and_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						v182 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v184 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v78, v184);
						v186 = fla((cx.fp as u64).wrapping_add(35072), 16);
						zrob((cx.fp as u64).wrapping_add(35072), &v179, 16);
						{ let i = words2(iota(0)); stj_u64(v179, splat64(v185 as u64), |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(35080), 16);
						v191 = (((v185.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v179, splat(v191 as u32), |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(35840), 16);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(35072), &v179, 16);
						v195 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35840), &v179, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v179, 16);
						v198 = v149.wrapping_add(388u64);
						v199 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 27u32);
						(((v198 as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v179)] as u32));
						v201 = v149.wrapping_add(392u64);
						v202 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 28u32);
						(((v201 as u64)) as *mut u32).write_unaligned((words2(v202)[last(&v179)] as u32));
						v204 = v149.wrapping_add(396u64);
						v205 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 29u32);
						(((v204 as u64)) as *mut u32).write_unaligned((words2(v205)[last(&v179)] as u32));
						v207 = v149.wrapping_add(400u64);
						v208 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 21u32);
						(((v207 as u64)) as *mut u32).write_unaligned((words2(v208)[last(&v179)] as u32));
						v210 = v149.wrapping_add(404u64);
						v211 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 22u32);
						(((v210 as u64)) as *mut u32).write_unaligned((words2(v211)[last(&v179)] as u32));
						v213 = v149.wrapping_add(408u64);
						v214 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 23u32);
						(((v213 as u64)) as *mut u32).write_unaligned((words2(v214)[last(&v179)] as u32));
						v216 = v149.wrapping_add(412u64);
						v217 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 30u32);
						(((v216 as u64)) as *mut u32).write_unaligned((words2(v217)[last(&v179)] as u32));
						v219 = v149.wrapping_add(416u64);
						v220 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 7u32);
						(((v219 as u64)) as *mut u32).write_unaligned((words2(v220)[last(&v179)] as u32));
						v222 = v149.wrapping_add(420u64);
						v223 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 24u32);
						(((v222 as u64)) as *mut u32).write_unaligned((words2(v223)[last(&v179)] as u32));
						v225 = v149.wrapping_add(424u64);
						v226 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 25u32);
						(((v225 as u64)) as *mut u32).write_unaligned((words2(v226)[last(&v179)] as u32));
						v228 = v149.wrapping_add(428u64);
						v229 = i80b8e2c5e55618d5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v179, v182, v157, 26u32);
						(((v228 as u64)) as *mut u32).write_unaligned((words2(v229)[last(&v179)] as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v233 = fla((cx.fp as u64).wrapping_add(22016), 176);
				v234 = fla((cx.fp as u64).wrapping_add(27648), 176);
				ibae59aa6edfbcdd7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v169, v78, v154, v157, v104);
				v236 = fla((cx.fp as u64).wrapping_add(47104), 176);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(47104), &v169, 176);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27648), &v169, 176);
				v239 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v169, v78, v154, v104);
				(v241, v242, v243) = (v169, a30, splat(0u32 as u32));
				'l22: loop {
					'b27: {
						v244 = any(&v241);
						if v244 {
							v252 = clt_r(v242, splat(v239 as u32));
							v253 = and_r(v241, v252);
							v254 = any(&v253);
							if v254 {
								'b32: {
									v257 = cne_r(v242, splat(0u32 as u32));
									v258 = v257;
									v259 = and_r(v253, v258);
									v260 = any(&v259);
									if v260 {
										v263 = add64(v233, splat64(8u64 as u64));
										v264 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v265 = add64(v233, splat64(40u64 as u64));
										v266 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v267 = i3446394ac60eb88b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v259, v264, v265, v266, v242);
										v269 = bsl_r(v259, ceq_r(v267, splat(0u32 as u32)), v257);
										v272 = v269;
										break 'b32;
									} else {
										v272 = v257;
										break 'b32;
									}
								}
								'b35: {
									v273 = v272;
									v274 = and_r(v253, v273);
									v275 = any(&v274);
									if v275 {
										v277 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v274, v233, v242);
										v278 = bsl_r(v274, v277, v272);
										v281 = v278;
										break 'b35;
									} else {
										v281 = v272;
										break 'b35;
									}
								}
								v282 = v281;
								v283 = bic_r(v253, v282);
								v286 = bsl_r(v253, add_r(v243, bsl_r(v283, splat(0u32 as u32), splat(1u32 as u32))), v243);
								v287 = bic_r(v253, v168);
								v288 = any(&v287);
								if v288 {
									v291 = bsl_r(v287, add_r(v242, splat(a31 as u32)), v242);
									(v241, v242, v243) = (v287, v291, v286);
									continue 'l22;
								} else {
									v246 = v286;
									break 'b27;
								}
							} else {
								v246 = v243;
								break 'b27;
							}
						} else {
							v246 = v243;
							break 'b27;
						}
					}
					v247 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v169, v246, a30, a31, a27);
					v248 = and_r(v169, v106);
					v249 = any(&v248);
					if v249 {
						(((v149.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v104)) as u64))) as u64)) as *mut u32).write_unaligned(v247);
						return ;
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

/// `wave_map_write_items_inner`, called.
pub(super) unsafe fn id47aa47ee7756db9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

