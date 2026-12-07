//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_run_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iac401d4ec8dbdd32(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: bool;
	let mut v39: bool;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v49: R<4>;
	let mut v190: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v125: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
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
	'b3: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
		v30 = (fp as u64).wrapping_add(13876);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 2u32);
		if v32 {
			v34 = (fp as u64).wrapping_add(13868);
			v35 = (((v34 as u64)) as *const u32).read_unaligned();
			v36 = (v35 == 1u32);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v32;
			break 'b3;
		}
	}
	'b6: {
		if v39 {
			v41 = (fp as u64).wrapping_add(13864);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (v42 != 0u32);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v39;
			break 'b6;
		}
	}
	'b9: {
		if v46 {
			v58 = splat(a6 as u32);
			break 'b9;
		} else {
			v49 = fla((fp as u64).wrapping_add(10752), 4);
			v190 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v51 = ib768ca9639193e01(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, v190);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v60 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v60 as u64) as *mut u8, 56);
				v62 = (((v60 as u64)) as *const u64).read_unaligned();
				v63 = (fp as u64).wrapping_add(19488);
				v64 = (((v63 as u64)) as *const u32).read_unaligned();
				v65 = add_r(splat(v64 as u32), a2);
				v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v62 as u64))) as *const u32, v65.0[r], v55.0[r]); r += 1; } R(_o) };
				v70 = ib095e4b410ba869d(cx, fp.wrapping_add(22016), v55, a0, v69);
				v72 = lda_u32(add64(v70, splat64(344u64 as u64)), v55);
				v73 = sub_r(v72, splat(1u32 as u32));
				v74 = ib5638b3030290b67(cx, fp.wrapping_add(13824), v55, a0);
				v77 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v55, v51), 1);
				(v80, v81, v82, v83, v84) = (v55, v77, v54, splat(a6 as u32), splat(a6 as u32));
				'l12: loop {
					'b17: {
						v85 = any(&v80);
						if v85 {
							v94 = cne_r(v81, splat(0u32 as u32));
							v95 = and_r(v80, v94);
							v96 = any(&v95);
							if v96 {
								'b22: {
									v99 = sub_r(v81, splat(1u32 as u32));
									v100 = ife7fa50732541088(cx, fp.wrapping_add(13824), v95, splat64(a0 as u64), a1, v70, v99);
									v101 = v100;
									v102 = and_r(v95, v101);
									v103 = any(&v102);
									if v103 {
										if ((v74 != 0u64)) {
											{ let b = bits(&v102); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v74.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v110 = lda_u64(add64(v70, splat64(600u64 as u64)), v95);
									v111 = mul_r(splat(4u32 as u32), v99);
									v116 = lda_u32(add64(v70, add64(v110, cat_w(v111, R([vdupq_n_u32(0); 2])))), v95);
									v118 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v116.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v119 = and_r(v95, v118);
									v120 = bic_r(v95, v119);
									v121 = bic_r(v120, v82);
									v122 = any(&v121);
									if v122 {
										'b28: {
											core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
											v129 = (((v30 as u64)) as *const u32).read_unaligned();
											v130 = (v129 == 4u32);
											if v130 {
												v139 = (fp as u64).wrapping_add(13868);
												v140 = (((v139 as u64)) as *const u32).read_unaligned();
												v142 = bsl_r(v121, splat(if ((v140 == 1u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
												v145 = v142;
												break 'b28;
											} else {
												v145 = splat(if v130 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v146 = v145;
											v147 = and_r(v121, v146);
											v148 = any(&v147);
											if v148 {
												v150 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v147, v70, v99, v73);
												v153 = bsl_r(v147, lt64s(splat64(((v26 as i64)) as u64), v150), v145);
												v156 = v153;
												break 'b33;
											} else {
												v156 = v145;
												break 'b33;
											}
										}
										v157 = v156;
										v158 = and_r(v121, v157);
										v159 = orr_r(v119, v158);
										v160 = bic_r(v121, v159);
										v161 = bic_r(v160, v82);
										v162 = any(&v161);
										if v162 {
											v164 = iea1956a2a68ccf2f(cx, fp.wrapping_add(13824), v161, splat64(a0 as u64), a1, v70, v99);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v82);
											v171 = any(&v170);
											if v171 {
												v175 = i72de91c4b04dbb05(cx, fp.wrapping_add(13824), v170, splat64(a0 as u64), a1, orr_r(v99, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v83);
												v176 = bsl_r(v170, v175, v83);
												if a3 {
													v179 = bsl_r(v170, v175, v84);
													v180 = orr_r(v82, v170);
													(v133, v134, v135) = (v180, v176, v179);
													break 'b27;
												} else {
													(v133, v134, v135) = (v82, v176, v84);
													break 'b27;
												}
											} else {
												(v133, v134, v135) = (v82, v83, v84);
												break 'b27;
											}
										} else {
											(v133, v134, v135) = (v82, v83, v84);
											break 'b27;
										}
									} else {
										(v133, v134, v135) = (v82, v83, v84);
										break 'b27;
									}
								}
								v136 = bic_r(v95, v133);
								v137 = any(&v136);
								if v137 {
									v183 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v184 = add_r(v183, v111);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v136, v184), 1);
									(v80, v81, v82, v83, v84) = (v136, v187, v133, v134, v135);
									continue 'l12;
								} else {
									(v87, v88, v89) = (v133, v134, v135);
									break 'b17;
								}
							} else {
								(v87, v88, v89) = (v82, v83, v84);
								break 'b17;
							}
						} else {
							(v87, v88, v89) = (v82, v83, v84);
							break 'b17;
						}
					}
					v90 = bic_r(v55, v87);
					v91 = bsl_r(v90, v88, v89);
					v58 = v91;
					break 'b9;
				}
			} else {
				v58 = splat(a6 as u32);
				break 'b9;
			}
		}
	}
	return v58;
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iac91558c3692cc49(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	'b3: {
		v3 = k;
		v12 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v3);
		v14 = lda_u64(add64(a1, splat64(24u64 as u64)), v3);
		v16 = lda_u64(add64(a1, splat64(32u64 as u64)), v3);
		v17 = i8a395ed1178926f9(cx, fp.wrapping_add(19968), v3, a0, v14, v16, a2);
		v18 = i85320335af5121a9(cx, fp.wrapping_add(29696), v3, a0, v12, v17);
		v19 = fla((fp as u64).wrapping_add(26368), 80);
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			ide1a6f8a5c2fea25(cx, fp.wrapping_add(29696), v3, a0, v18);
			v27 = fla((fp as u64).wrapping_add(38400), 80);
			cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		} else {
			ib8f1e233fd8b0629(cx, fp.wrapping_add(29696), v3, v20, v18);
			v31 = fla((fp as u64).wrapping_add(38400), 80);
			cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v34 = i7d64427bc1138725(cx, fp.wrapping_add(29696), v3, v19, v17, splat(4u32 as u32));
		v35 = lda_u64(a1, v3);
		v37 = lda_u32_o(add64(v35, splat64(436u64 as u64)), v3);
		v39 = ne64(v34, cat_w(v37, R([vdupq_n_u32(0); 2])));
		v40 = v39;
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			v46 = lda_u32_o(add64(v44, splat64(432u64 as u64)), v41);
			v49 = bsl_r(v41, ne64(v34, cat_w(v46, R([vdupq_n_u32(0); 2]))), v39);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v39;
			break 'b6;
		}
	}
	'b9: {
		v53 = v52;
		v54 = and_r(v3, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a1, v54);
			v59 = lda_u32_o(add64(v57, splat64(440u64 as u64)), v54);
			v62 = bsl_r(v54, ne64(v34, cat_w(v59, R([vdupq_n_u32(0); 2]))), v52);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v52;
			break 'b9;
		}
	}
	return v65;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iac9239254761cd94(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v99: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	'b5: {
		v0 = k;
		v12 = add64(a0, splat64(208u64 as u64));
		v13 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v12), &v0, 56);
		v15 = fla((fp as u64).wrapping_add(11828), 56);
		v16 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v17 = ceq_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = fla((fp as u64).wrapping_add(11820), 56);
		v21 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v23 = and_r(v17, ceq_r(v21, splat(1u32 as u32)));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = fla((fp as u64).wrapping_add(11816), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v30 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(9728), 4);
			v99 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v32, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v37 = ib768ca9639193e01(cx, fp.wrapping_add(11776), v32, a0, a1, a2, v99);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v32, v39);
			v41 = orr_r(v31, v40);
			v42 = bic_r(v32, v41);
			v43 = any(&v42);
			if v43 {
				v48 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v12), &v42, 56);
				v50 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v51 = fla((fp as u64).wrapping_add(17440), 56);
				v52 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v57 = lda_u32_o(add64(v50, mul64(cat_w(add_r(v52, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v42);
				v58 = i9331cb108c359e68(cx, fp.wrapping_add(19968), v42, a0, v57);
				v59 = add64(a0, splat64(224u64 as u64));
				v60 = lda_u64(v59, v42);
				v63 = lda_u32_o(add64(v60, cat_w(v37, R([vdupq_n_u32(0); 2]))), v42);
				(v66, v67, v68) = (v42, v63, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(0u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								v80 = sub_r(v67, splat(1u32 as u32));
								v81 = ife7fa50732541088(cx, fp.wrapping_add(11776), v76, a0, a1, v58, v80);
								v82 = v81;
								v83 = and_r(v76, v82);
								v85 = bsl_r(v83, add_r(v68, splat(1u32 as u32)), v68);
								v86 = bic_r(v76, v41);
								v87 = any(&v86);
								if v87 {
									v90 = lda_u64(v59, v86);
									v91 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v96 = lda_u32(add64(v90, cat_w(add_r(v91, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 2]))), v86);
									(v66, v67, v68) = (v86, v96, v85);
									continue 'l6;
								} else {
									v71 = v85;
									break 'b11;
								}
							} else {
								v71 = v68;
								break 'b11;
							}
						} else {
							v71 = v68;
							break 'b11;
						}
					}
					v72 = bsl_r(v42, v71, splat(0u32 as u32));
					v46 = v72;
					break 'b5;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `cands_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iacc608d8bdce22e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64) {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v27: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<4>;
	let mut v35: u64;
	let mut v49: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v52: R<4>;
	let mut v56: u64;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v104: R<2>;
	let mut v102: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v14 = (((a1 as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = (v14 == 4294967295u32);
		if v17 {
			v27 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b8: {
				v20 = fla((fp as u64).wrapping_add(19200), 80);
				v21 = (l64(a0)[first(&v0) & 7] as u64);
				v23 = eq64(a0, splat64(v21 as u64));
				v24 = bic_r(v0, v23);
				v25 = any(&v24);
				if v25 {
					ide1a6f8a5c2fea25(cx, fp.wrapping_add(22528), v0, a0, splat(v14 as u32));
					v31 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v0, 80);
					break 'b8;
				} else {
					ib0b879522bbc598d(cx, fp.wrapping_add(22528), v0, v21, v14);
					v35 = (fp as u64).wrapping_add(31232);
					cpy(at((fp as u64).wrapping_add(19200), iota(0), 80), [(v35 as u64); 8], &v0, 80);
					break 'b8;
				}
			}
			v39 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v27 = v39;
			break 'b3;
		}
	}
	'b9: {
		if ((v16 == 4294967295u32)) {
			v49 = splat(0u32 as u32);
			break 'b9;
		} else {
			'b13: {
				v42 = fla((fp as u64).wrapping_add(19200), 80);
				v43 = (l64(a0)[first(&v0) & 7] as u64);
				v45 = eq64(a0, splat64(v43 as u64));
				v46 = bic_r(v0, v45);
				v47 = any(&v46);
				if v47 {
					ide1a6f8a5c2fea25(cx, fp.wrapping_add(22528), v0, a0, splat(v16 as u32));
					v52 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v0, 80);
					break 'b13;
				} else {
					ib0b879522bbc598d(cx, fp.wrapping_add(22528), v0, v43, v16);
					v56 = (fp as u64).wrapping_add(31232);
					cpy(at((fp as u64).wrapping_add(19200), iota(0), 80), [(v56 as u64); 8], &v0, 80);
					break 'b13;
				}
			}
			v60 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v49 = v60;
			break 'b9;
		}
	}
	(v62, v63, v64) = (v0, splat(v16 as u32), splat(0u32 as u32));
	'l12: loop {
		'b18: {
			v65 = any(&v62);
			if v65 {
				v68 = cne_r(v63, splat(4294967295u32 as u32));
				v71 = and_r(v68, cne_r(v63, splat(v14 as u32)));
				v72 = and_r(v62, v71);
				v73 = any(&v72);
				if v73 {
					'b23: {
						v76 = fla((fp as u64).wrapping_add(7168), 80);
						v77 = fla((fp as u64).wrapping_add(9728), 80);
						v78 = (l64(a0)[first(&v72) & 7] as u64);
						v80 = eq64(a0, splat64(v78 as u64));
						v81 = bic_r(v72, v80);
						v82 = any(&v81);
						if v82 {
							ide1a6f8a5c2fea25(cx, fp.wrapping_add(13312), v72, a0, v63);
							v86 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v72, 80);
							break 'b23;
						} else {
							ib8f1e233fd8b0629(cx, fp.wrapping_add(13312), v72, v78, v63);
							v90 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v72, 80);
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v72, 80);
					v95 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v96 = ib43c08829b080cd1(cx, fp.wrapping_add(13312), v72, v76);
					v98 = bsl_r(v72, add_r(v64, v96), v64);
					v99 = bsl_r(v72, v95, v63);
					(v62, v63, v64) = (v72, v99, v98);
					continue 'l12;
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		'b24: {
			if v17 {
				v104 = splat(if v17 { u32::MAX } else { 0 });
				break 'b24;
			} else {
				v102 = cne_r(v63, splat(v14 as u32));
				v104 = v102;
				break 'b24;
			}
		}
		'b27: {
			v105 = v104;
			v106 = and_r(v0, v105);
			v107 = bic_r(v0, v105);
			v108 = any(&v106);
			if v108 {
				v111 = cgt_r(v27, v49);
				v112 = bic_r(v106, v111);
				v113 = bsl_r(v112, v49, v27);
				v116 = v113;
				break 'b27;
			} else {
				v116 = splat(v8 as u32);
				break 'b27;
			}
		}
		v119 = bsl_r(v107, add_r(sub_r(v49, v27), v64), v116);
		v120 = fla((fp as u64).wrapping_add(12288), 24);
		stj_u32(v0, splat(v14 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add(0u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, splat(v16 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add(4u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v27, |j| (((fp as u64).wrapping_add(12288).wrapping_add(8u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v49, |j| (((fp as u64).wrapping_add(12288).wrapping_add(12u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v119, |j| (((fp as u64).wrapping_add(12288).wrapping_add(16u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u8(v0, and_r(v104, splat(1)), |j| (((fp as u64).wrapping_add(12288).wrapping_add(20u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		return ;
	}
}

/// `rr_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iacd26faf97450be4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i8b2bee5a9d0a63ff(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i89e65c43e9412e1c(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i2580cb48d7a8b05a(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iacddd4afcb559d03(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iacf4a78c654d4d95(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v315: u64;
	let mut v317: u64;
	let mut v318: u64;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v340: u64;
	let mut v342: u64;
	let mut v343: u64;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v358: bool;
	let mut v414: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: bool;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v426: bool;
	let mut v422: u64;
	let mut v423: u32;
	let mut v424: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v373: u64;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v378: R<2>;
	let mut v429: R<2>;
	let mut v193: bool;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v390: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v461: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v411: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v498: R<4>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v232: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v509: bool;
	let mut v560: u64;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v244: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v571: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v289: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v574: R<4>;
	let mut v576: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v572: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v588: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v606: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v557: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v615: R<4>;
	let mut v617: R<4>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v682: bool;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v707: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v639: R<2>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v722: bool;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v845: R<2>;
	let mut v846: u32;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v734: R<4>;
	let mut v735: R<4>;
	let mut v737: R<4>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v746: R<2>;
	let mut v747: u32;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v850: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v751: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v665: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v868: R<2>;
	let mut v769: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v877: R<4>;
	let mut v879: R<4>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v885: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v787: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v792: R<4>;
	let mut v794: R<4>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v800: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v898: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v903: R<4>;
	let mut v905: R<4>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v919: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v819: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v929: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v840: u32;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v950: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i99181a855574700e(cx, fp.wrapping_add(37376), v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i529b1eebd93d36b4(cx, fp.wrapping_add(37376), v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(37376), v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = iac401d4ec8dbdd32(cx, fp.wrapping_add(37376), v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43264), 80);
										ib8f1e233fd8b0629(cx, fp.wrapping_add(46592), v141, a0, v123);
										v158 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(37376), v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 368);
							v180 = fla((fp as u64).wrapping_add(24320), 368);
							iebaeaeb9bcc56885(cx, fp.wrapping_add(37376), v130, a0, a1, v44, v78);
							v182 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v130, 368);
							i8acbc7e7ea4ce969(cx, fp.wrapping_add(37376), v130, splat64(a0 as u64), v179, v44, v147);
							v186 = i5c9919583350b937(cx, fp.wrapping_add(37376), v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b82: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															'b89: {
																v224 = iab00379c1fb96e87(cx, fp.wrapping_add(47104), v213, a0, v123, v189);
																v225 = cne_r(v224, splat(4294967295u32 as u32));
																v226 = v225;
																v227 = and_r(v213, v226);
																v228 = any(&v227);
																if v228 {
																	v234 = fla((fp as u64).wrapping_add(43776), 80);
																	ib8f1e233fd8b0629(cx, fp.wrapping_add(47104), v227, a0, v224);
																	v236 = fla((fp as u64).wrapping_add(55808), 80);
																	cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v227, 80);
																	v238 = iec775b709743af04(cx, fp.wrapping_add(47104), v227, splat64(a0 as u64), v123, v224, v234, v189);
																	v239 = bsl_r(v227, v238, v225);
																	v242 = v239;
																	break 'b89;
																} else {
																	v242 = v225;
																	break 'b89;
																}
															}
															v244 = bsl_r(v213, ceq_r(v242, R([vdupq_n_u32(0); 2])), v211);
															v231 = v244;
															break 'b82;
														} else {
															v231 = v211;
															break 'b82;
														}
													}
													v232 = bsl_r(v207, v231, v116);
													v217 = v232;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b92: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v246 = ie7b12756f8d84a77(cx, fp.wrapping_add(37376), v221, a0, a1, v44, v78, v189);
													v248 = ceq_r(v246, R([vdupq_n_u32(0); 2]));
													v249 = and_r(v221, v248);
													v250 = orr_r(v219, v249);
													v251 = bic_r(v221, v250);
													v252 = bic_r(v251, v190);
													v253 = any(&v252);
													if v253 {
														'b107: {
															v262 = cne_r(v147, splat(4294967295u32 as u32));
															v263 = v262;
															v264 = and_r(v252, v263);
															v265 = any(&v264);
															if v265 {
																v268 = i05d91fdc139e524b(cx, fp.wrapping_add(37376), v264, a0, v33, v79, v44, v147, v78, v189, v178);
																v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 2])), v262);
																v273 = v270;
																break 'b107;
															} else {
																v273 = v262;
																break 'b107;
															}
														}
														v274 = v273;
														v275 = and_r(v252, v274);
														v276 = orr_r(v250, v275);
														v277 = bic_r(v252, v276);
														v278 = bic_r(v277, v190);
														v279 = any(&v278);
														if v279 {
															v281 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v278, splat64(a0 as u64), a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v282 = bsl_r(v278, v281, v191);
															if a2 {
																v285 = bsl_r(v278, v281, v192);
																v286 = orr_r(v190, v278);
																(v256, v257, v258) = (v286, v282, v285);
																break 'b92;
															} else {
																(v256, v257, v258) = (v190, v282, v192);
																break 'b92;
															}
														} else {
															(v256, v257, v258) = (v190, v191, v192);
															break 'b92;
														}
													} else {
														(v256, v257, v258) = (v190, v191, v192);
														break 'b92;
													}
												} else {
													(v256, v257, v258) = (v190, v191, v192);
													break 'b92;
												}
											}
											v259 = bic_r(v203, v256);
											v260 = any(&v259);
											if v260 {
												v289 = i5c9919583350b937(cx, fp.wrapping_add(37376), v259, v179);
												(v188, v189, v190, v191, v192) = (v259, v289, v256, v257, v258);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v256, v257, v258);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b85: {
										v293 = cne_r(v147, splat(4294967295u32 as u32));
										v294 = and_r(v198, v293);
										v295 = bic_r(v198, v293);
										v296 = any(&v294);
										if v296 {
											v299 = i9056f9e70b261e1e(cx, fp.wrapping_add(37376), v294, a0, a1, v147, a2, a3, a4, v196);
											v302 = v299;
											break 'b85;
										} else {
											v302 = splat(v14 as u32);
											break 'b85;
										}
									}
									v304 = bsl_r(v198, bsl_r(v295, v196, v302), v197);
									v305 = orr_r(v195, v198);
									(v87, v88, v89) = (v305, v304, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v307 = a0.wrapping_add(208u64);
					v308 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(37376), v90, v33, v307, v44);
					v310 = cne_r(v308, splat(4294967295u32 as u32));
					v311 = and_r(v90, v310);
					v312 = any(&v311);
					if v312 {
						v315 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v315 as u64) as *mut u8, 56);
						v317 = (fp as u64).wrapping_add(37384);
						v318 = (((v317 as u64)) as *const u64).read_unaligned();
						v320 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v308));
						v323 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v311, v320), 1);
						v324 = i274addb51d01e067(cx, fp.wrapping_add(37376), v311, v307, v308);
						v326 = cge_r(v323, v324);
						v327 = and_r(v311, v326);
						v328 = bsl_r(v327, splat(0u32 as u32), v88);
						v329 = orr_r(v87, v327);
						v330 = bic_r(v311, v329);
						v331 = any(&v330);
						if v331 {
							v340 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v307 as u64) as *const u8, (v340 as u64) as *mut u8, 56);
							v342 = (((v340 as u64)) as *const u64).read_unaligned();
							v343 = (fp as u64).wrapping_add(43040);
							v344 = (((v343 as u64)) as *const u32).read_unaligned();
							v345 = add_r(splat(v344 as u32), v308);
							v349 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v342 as u64))) as *const u32, v345.0[r], v330.0[r]); r += 1; } R(_o) };
							v350 = ib095e4b410ba869d(cx, fp.wrapping_add(45568), v330, a0, v349);
							(v353, v354, v355, v356, v357) = (v330, v323, v329, v89, v328);
							'l26: loop {
								'b40: {
									v358 = any(&v353);
									if v358 {
										v368 = clt_r(v354, v324);
										v369 = and_r(v353, v368);
										v370 = any(&v369);
										if v370 {
											'b48: {
												v373 = ib5638b3030290b67(cx, fp.wrapping_add(37376), v369, a0);
												if ((v373 != 0u64)) {
													{ let b = bits(&v369); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v373.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v381 = iea1956a2a68ccf2f(cx, fp.wrapping_add(37376), v369, splat64(a0 as u64), a1, v350, v354);
												v383 = ceq_r(v381, R([vdupq_n_u32(0); 2]));
												v384 = and_r(v369, v383);
												v385 = bic_r(v369, v384);
												v386 = bic_r(v385, v355);
												v387 = any(&v386);
												if v387 {
													v390 = lda_u64(add64(v350, splat64(600u64 as u64)), v386);
													v396 = lda_u32(add64(v350, add64(v390, cat_w(mul_r(splat(4u32 as u32), v354), R([vdupq_n_u32(0); 2])))), v386);
													v397 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v386, splat64(a0 as u64), a1, v354, v396, a3, a4, v356);
													v398 = bsl_r(v386, v397, v356);
													if a2 {
														v407 = bsl_r(v386, v397, v357);
														v408 = orr_r(v355, v386);
														(v401, v402, v403) = (v408, v398, v407);
														break 'b62;
													} else {
														(v401, v402, v403) = (v355, v398, v357);
														break 'b62;
													}
												} else {
													(v401, v402, v403) = (v355, v356, v357);
													break 'b62;
												}
											}
											v404 = bic_r(v369, v401);
											v405 = any(&v404);
											if v405 {
												v411 = add_r(v354, splat(1u32 as u32));
												(v353, v354, v355, v356, v357) = (v404, v411, v401, v402, v403);
												continue 'l26;
											} else {
												(v360, v361, v362) = (v401, v402, v403);
												break 'b40;
											}
										} else {
											(v360, v361, v362) = (v355, v356, v357);
											break 'b40;
										}
									} else {
										(v360, v361, v362) = (v355, v356, v357);
										break 'b40;
									}
								}
								v363 = bic_r(v330, v360);
								v364 = bsl_r(v363, v361, v362);
								v365 = orr_r(v360, v363);
								(v334, v335, v336) = (v365, v364, v361);
								break 'b23;
							}
						} else {
							(v334, v335, v336) = (v329, v328, v89);
							break 'b23;
						}
					} else {
						(v334, v335, v336) = (v87, v88, v89);
						break 'b23;
					}
				}
				v337 = bic_r(v90, v334);
				v338 = any(&v337);
				if v338 {
					'b41: {
						v414 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v414 as u64) as *mut u8, 56);
						v416 = (fp as u64).wrapping_add(37416);
						v417 = (((v416 as u64)) as *const u32).read_unaligned();
						v418 = (v417 <= 1u32);
						if v418 {
							v426 = v418;
							break 'b41;
						} else {
							v422 = (fp as u64).wrapping_add(37420);
							v423 = (((v422 as u64)) as *const u32).read_unaligned();
							v424 = (v423 == 2u32);
							v426 = v424;
							break 'b41;
						}
					}
					if ((!v426)) {
						v429 = bsl_r(v337, splat(0u32 as u32), v335);
						v63 = v429;
						break 'b5;
					} else {
						if v338 {
							'b63: {
								v432 = mul_r(splat(8u32 as u32), v44);
								v435 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(2u32 as u32))));
								v438 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v435), 1);
								v441 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(3u32 as u32))));
								v444 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v441), 1);
								v445 = ceq_r(v438, splat(4294967295u32 as u32));
								v446 = v445;
								v447 = bic_r(v337, v446);
								v448 = any(&v447);
								if v448 {
									v451 = fla((fp as u64).wrapping_add(43264), 80);
									ib8f1e233fd8b0629(cx, fp.wrapping_add(46592), v447, a0, v438);
									v453 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v447, 80);
									v456 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v457 = bsl_r(v447, v456, splat(0u32 as u32));
									v460 = v457;
									break 'b63;
								} else {
									v460 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v461 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v337, v51), 1);
								v465 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v461.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v466 = bic_r(v337, v465);
								v468 = bsl_r(v466, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v469 = i019497bc75ef3785(cx, fp.wrapping_add(37376), v337, a0);
								v470 = v468;
								v471 = i4c87dfcee3c71876(cx, fp.wrapping_add(37376), v337, v307, v470, v469);
								v472 = sub_r(R([vdupq_n_u32(0); 2]), v470);
								v473 = i4c87dfcee3c71876(cx, fp.wrapping_add(37376), v337, v307, v472, v469);
								v475 = ceq_r(v444, splat(4294967295u32 as u32));
								v476 = and_r(v337, v475);
								v477 = any(&v476);
								if v477 {
									v481 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 2])));
									v482 = and_r(v476, v481);
									v483 = bsl_r(v482, splat(0u32 as u32), v335);
									v484 = orr_r(v334, v482);
									v485 = bic_r(v476, v484);
									v486 = any(&v485);
									if v486 {
										v495 = fla((fp as u64).wrapping_add(12800), 368);
										v496 = fla((fp as u64).wrapping_add(24576), 368);
										i132e64be3254b9d7(cx, fp.wrapping_add(37376), v485, a0, v438);
										v498 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v485, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v485, 368);
										v501 = i5c9919583350b937(cx, fp.wrapping_add(37376), v485, v495);
										(v504, v505, v506, v507, v508) = (v485, v501, v484, v336, v483);
										'l86: loop {
											'b103: {
												v509 = any(&v504);
												if v509 {
													v519 = cne_r(v505, splat(4294967295u32 as u32));
													v520 = and_r(v504, v519);
													v521 = any(&v520);
													if v521 {
														'b113: {
															v524 = ie7b12756f8d84a77(cx, fp.wrapping_add(37376), v520, a0, a1, v44, v438, v505);
															v525 = ceq_r(v524, R([vdupq_n_u32(0); 2]));
															v526 = v525;
															v527 = bic_r(v520, v526);
															v528 = any(&v527);
															if v528 {
																v531 = i9dc2ecc96cb565aa(cx, fp.wrapping_add(37376), v527, a0, a1, v44, v505, (-1i64 as i32));
																v533 = bsl_r(v527, ceq_r(v531, R([vdupq_n_u32(0); 2])), v525);
																v536 = v533;
																break 'b113;
															} else {
																v536 = v525;
																break 'b113;
															}
														}
														'b125: {
															v537 = v536;
															v538 = and_r(v520, v537);
															v539 = bic_r(v520, v538);
															v540 = bic_r(v539, v506);
															v541 = any(&v540);
															if v541 {
																v543 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v540, splat64(a0 as u64), a1, v505, v472, a3, a4, v507);
																v544 = bsl_r(v540, v543, v507);
																if a2 {
																	v553 = bsl_r(v540, v543, v508);
																	v554 = orr_r(v506, v540);
																	(v547, v548, v549) = (v554, v544, v553);
																	break 'b125;
																} else {
																	(v547, v548, v549) = (v506, v544, v508);
																	break 'b125;
																}
															} else {
																(v547, v548, v549) = (v506, v507, v508);
																break 'b125;
															}
														}
														v550 = bic_r(v520, v547);
														v551 = any(&v550);
														if v551 {
															v557 = i5c9919583350b937(cx, fp.wrapping_add(37376), v550, v495);
															(v504, v505, v506, v507, v508) = (v550, v557, v547, v548, v549);
															continue 'l86;
														} else {
															(v511, v512, v513) = (v547, v548, v549);
															break 'b103;
														}
													} else {
														(v511, v512, v513) = (v506, v507, v508);
														break 'b103;
													}
												} else {
													(v511, v512, v513) = (v506, v507, v508);
													break 'b103;
												}
											}
											v514 = bic_r(v485, v511);
											v515 = bsl_r(v514, v512, v513);
											v516 = orr_r(v511, v514);
											(v489, v490, v491) = (v516, v512, v515);
											break 'b79;
										}
									} else {
										(v489, v490, v491) = (v484, v336, v483);
										break 'b79;
									}
								} else {
									(v489, v490, v491) = (v334, v336, v335);
									break 'b79;
								}
							}
							v492 = bic_r(v337, v489);
							v493 = any(&v492);
							if v493 {
								'b106: {
									v560 = ib5638b3030290b67(cx, fp.wrapping_add(37376), v492, a0);
									v561 = v471;
									v562 = and_r(v492, v561);
									v563 = bic_r(v492, v561);
									v564 = any(&v562);
									if v564 {
										v567 = bic_r(v562, v475);
										v568 = any(&v567);
										if v568 {
											v574 = fla((fp as u64).wrapping_add(43264), 80);
											ib8f1e233fd8b0629(cx, fp.wrapping_add(46592), v567, a0, v444);
											v576 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v567, 80);
											v579 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v580 = bsl_r(v567, v579, splat(0u32 as u32));
											v571 = v580;
											break 'b106;
										} else {
											v571 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v571 = splat(v14 as u32);
										break 'b106;
									}
								}
								v572 = bsl_r(v563, v460, v571);
								(v583, v584, v585, v586, v587) = (v492, v460, v489, v490, v491);
								'l110: loop {
									'b122: {
										v588 = any(&v583);
										if v588 {
											v597 = clt_r(v584, v572);
											v598 = and_r(v583, v597);
											v599 = any(&v598);
											if v599 {
												'b132: {
													if ((v560 != 0u64)) {
														{ let b = bits(&v598); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b132;
													} else {
														break 'b132;
													}
												}
												'b138: {
													v609 = iab00379c1fb96e87(cx, fp.wrapping_add(47104), v598, a0, v444, v584);
													v610 = cne_r(v609, splat(4294967295u32 as u32));
													v611 = v610;
													v612 = and_r(v598, v611);
													v613 = any(&v612);
													if v613 {
														v615 = fla((fp as u64).wrapping_add(43776), 80);
														ib8f1e233fd8b0629(cx, fp.wrapping_add(47104), v612, a0, v609);
														v617 = fla((fp as u64).wrapping_add(55808), 80);
														cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v612, 80);
														v619 = iec775b709743af04(cx, fp.wrapping_add(47104), v612, splat64(a0 as u64), v444, v609, v615, v584);
														v620 = bsl_r(v612, v619, v610);
														v623 = v620;
														break 'b138;
													} else {
														v623 = v610;
														break 'b138;
													}
												}
												'b146: {
													v624 = ceq_r(v623, R([vdupq_n_u32(0); 2]));
													v625 = v624;
													v626 = bic_r(v598, v625);
													v627 = any(&v626);
													if v627 {
														v629 = ie7b12756f8d84a77(cx, fp.wrapping_add(37376), v626, a0, a1, v44, v444, v584);
														v631 = bsl_r(v626, ceq_r(v629, R([vdupq_n_u32(0); 2])), v624);
														v634 = v631;
														break 'b146;
													} else {
														v634 = v624;
														break 'b146;
													}
												}
												'b153: {
													v635 = v634;
													v636 = bic_r(v598, v635);
													v637 = any(&v636);
													if v637 {
														v639 = i9dc2ecc96cb565aa(cx, fp.wrapping_add(37376), v636, a0, a1, v44, v584, (1i64 as i32));
														v641 = bsl_r(v636, ceq_r(v639, R([vdupq_n_u32(0); 2])), v634);
														v644 = v641;
														break 'b153;
													} else {
														v644 = v634;
														break 'b153;
													}
												}
												'b166: {
													v645 = v644;
													v646 = and_r(v598, v645);
													v647 = bic_r(v598, v646);
													v648 = bic_r(v647, v585);
													v649 = any(&v648);
													if v649 {
														v651 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v648, splat64(a0 as u64), a1, v584, v470, a3, a4, v586);
														v652 = bsl_r(v648, v651, v586);
														if a2 {
															v661 = bsl_r(v648, v651, v587);
															v662 = orr_r(v585, v648);
															(v655, v656, v657) = (v662, v652, v661);
															break 'b166;
														} else {
															(v655, v656, v657) = (v585, v652, v587);
															break 'b166;
														}
													} else {
														(v655, v656, v657) = (v585, v586, v587);
														break 'b166;
													}
												}
												v658 = bic_r(v598, v655);
												v659 = any(&v658);
												if v659 {
													v665 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v658, v665, v655, v656, v657);
													continue 'l110;
												} else {
													(v590, v591, v592) = (v655, v656, v657);
													break 'b122;
												}
											} else {
												(v590, v591, v592) = (v585, v586, v587);
												break 'b122;
											}
										} else {
											(v590, v591, v592) = (v585, v586, v587);
											break 'b122;
										}
									}
									v593 = bic_r(v492, v590);
									v594 = any(&v593);
									if v594 {
										v670 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 2])));
										v671 = and_r(v593, v670);
										v672 = bsl_r(v671, v591, v592);
										v673 = orr_r(v590, v671);
										v674 = bic_r(v593, v673);
										v675 = any(&v674);
										if v675 {
											(v680, v681) = (v674, v444);
											'l137: loop {
												'b145: {
													v682 = any(&v680);
													if v682 {
														v689 = cne_r(v681, splat(4294967295u32 as u32));
														v692 = and_r(v689, cne_r(v681, v438));
														v693 = and_r(v680, v692);
														v694 = any(&v693);
														if v694 {
															v697 = fla((fp as u64).wrapping_add(13312), 80);
															ib8f1e233fd8b0629(cx, fp.wrapping_add(37376), v693, a0, v681);
															v699 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v693, 80);
															v702 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v703 = bsl_r(v693, v702, v681);
															v704 = bic_r(v693, v673);
															(v680, v681) = (v704, v703);
															continue 'l137;
														} else {
															break 'b145;
														}
													} else {
														break 'b145;
													}
												}
												'b152: {
													v685 = ceq_r(v681, v438);
													v686 = and_r(v674, v685);
													v687 = any(&v686);
													if v687 {
														v707 = bsl_r(v686, v444, v681);
														(v716, v717, v718, v719, v720, v721) = (v686, v707, splat(v14 as u32), v673, v591, v672);
														'l151: loop {
															'b162: {
																v722 = any(&v716);
																if v722 {
																	v729 = cne_r(v717, v438);
																	v730 = and_r(v716, v729);
																	v731 = any(&v730);
																	if v731 {
																		v734 = fla((fp as u64).wrapping_add(13312), 80);
																		v735 = fla((fp as u64).wrapping_add(15872), 80);
																		ib8f1e233fd8b0629(cx, fp.wrapping_add(37376), v730, a0, v717);
																		v737 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v730, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v730, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v730, v741, v718);
																		v743 = ib43c08829b080cd1(cx, fp.wrapping_add(37376), v730, v734);
																		(v746, v747, v748, v749, v750) = (v730, 0u32, v719, v720, v721);
																		'l167: loop {
																			'b179: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b185: {
																							if ((v560 != 0u64)) {
																								{ let b = bits(&v761); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b185;
																							} else {
																								break 'b185;
																							}
																						}
																						'b193: {
																							v772 = i074c5b153bb90af4(cx, fp.wrapping_add(37376), v761, splat64(a0 as u64), v734, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v460));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								'b196: {
																									v780 = iab00379c1fb96e87(cx, fp.wrapping_add(47104), v777, a0, v742, v772);
																									v781 = cne_r(v780, splat(4294967295u32 as u32));
																									v782 = v781;
																									v783 = and_r(v777, v782);
																									v784 = any(&v783);
																									if v784 {
																										v792 = fla((fp as u64).wrapping_add(43776), 80);
																										ib8f1e233fd8b0629(cx, fp.wrapping_add(47104), v783, a0, v780);
																										v794 = fla((fp as u64).wrapping_add(55808), 80);
																										cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v783, 80);
																										v796 = iec775b709743af04(cx, fp.wrapping_add(47104), v783, splat64(a0 as u64), v742, v780, v792, v772);
																										v797 = bsl_r(v783, v796, v781);
																										v800 = v797;
																										break 'b196;
																									} else {
																										v800 = v781;
																										break 'b196;
																									}
																								}
																								v802 = bsl_r(v777, ceq_r(v800, R([vdupq_n_u32(0); 2])), v775);
																								v787 = v802;
																								break 'b193;
																							} else {
																								v787 = v775;
																								break 'b193;
																							}
																						}
																						'b202: {
																							v788 = v787;
																							v789 = bic_r(v761, v788);
																							v790 = any(&v789);
																							if v790 {
																								v804 = ie7b12756f8d84a77(cx, fp.wrapping_add(37376), v789, a0, a1, v44, v438, v772);
																								v806 = bsl_r(v789, ceq_r(v804, R([vdupq_n_u32(0); 2])), v787);
																								v809 = v806;
																								break 'b202;
																							} else {
																								v809 = v787;
																								break 'b202;
																							}
																						}
																						'b209: {
																							v810 = v809;
																							v811 = bic_r(v761, v810);
																							v812 = any(&v811);
																							if v812 {
																								v814 = i9dc2ecc96cb565aa(cx, fp.wrapping_add(37376), v811, a0, a1, v44, v772, (-1i64 as i32));
																								v816 = bsl_r(v811, ceq_r(v814, R([vdupq_n_u32(0); 2])), v809);
																								v819 = v816;
																								break 'b209;
																							} else {
																								v819 = v809;
																								break 'b209;
																							}
																						}
																						'b217: {
																							v820 = v819;
																							v821 = and_r(v761, v820);
																							v822 = bic_r(v761, v821);
																							v823 = bic_r(v822, v748);
																							v824 = any(&v823);
																							if v824 {
																								v826 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v823, splat64(a0 as u64), a1, v772, v472, a3, a4, v749);
																								v827 = bsl_r(v823, v826, v749);
																								if a2 {
																									v836 = bsl_r(v823, v826, v750);
																									v837 = orr_r(v748, v823);
																									(v830, v831, v832) = (v837, v827, v836);
																									break 'b217;
																								} else {
																									(v830, v831, v832) = (v748, v827, v750);
																									break 'b217;
																								}
																							} else {
																								(v830, v831, v832) = (v748, v749, v750);
																								break 'b217;
																							}
																						}
																						v833 = bic_r(v761, v830);
																						v834 = any(&v833);
																						if v834 {
																							v840 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v833, v840, v830, v831, v832);
																							continue 'l167;
																						} else {
																							(v753, v754, v755) = (v830, v831, v832);
																							break 'b179;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b179;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b179;
																				}
																			}
																			v756 = bic_r(v730, v753);
																			v757 = bsl_r(v756, v742, v717);
																			(v716, v717, v718, v719, v720, v721) = (v756, v757, v742, v753, v754, v755);
																			continue 'l151;
																		}
																	} else {
																		break 'b162;
																	}
																} else {
																	break 'b162;
																}
															}
															v724 = bic_r(v686, v719);
															v725 = bsl_r(v724, v720, v721);
															v726 = orr_r(v719, v724);
															(v710, v711, v712) = (v726, v720, v725);
															break 'b152;
														}
													} else {
														(v710, v711, v712) = (v673, v591, v672);
														break 'b152;
													}
												}
												v713 = bic_r(v674, v710);
												v714 = any(&v713);
												if v714 {
													(v845, v846, v847, v848, v849) = (v713, 0u32, v710, v711, v712);
													'l163: loop {
														'b176: {
															v850 = any(&v845);
															if v850 {
																v859 = clt_r(splat(v846 as u32), v460);
																v860 = and_r(v845, v859);
																v861 = any(&v860);
																if v861 {
																	'b184: {
																		if ((v560 != 0u64)) {
																			{ let b = bits(&v860); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b184;
																		} else {
																			break 'b184;
																		}
																	}
																	'b190: {
																		v871 = iab00379c1fb96e87(cx, fp.wrapping_add(47104), v860, a0, v438, splat(v846 as u32));
																		v872 = cne_r(v871, splat(4294967295u32 as u32));
																		v873 = v872;
																		v874 = and_r(v860, v873);
																		v875 = any(&v874);
																		if v875 {
																			v877 = fla((fp as u64).wrapping_add(43776), 80);
																			ib8f1e233fd8b0629(cx, fp.wrapping_add(47104), v874, a0, v871);
																			v879 = fla((fp as u64).wrapping_add(55808), 80);
																			cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v874, 80);
																			v881 = iec775b709743af04(cx, fp.wrapping_add(47104), v874, splat64(a0 as u64), v438, v871, v877, splat(v846 as u32));
																			v882 = bsl_r(v874, v881, v872);
																			v885 = v882;
																			break 'b190;
																		} else {
																			v885 = v872;
																			break 'b190;
																		}
																	}
																	'b201: {
																		v886 = ceq_r(v885, R([vdupq_n_u32(0); 2]));
																		v887 = v886;
																		v888 = bic_r(v860, v887);
																		v889 = any(&v888);
																		if v889 {
																			'b203: {
																				v891 = iab00379c1fb96e87(cx, fp.wrapping_add(47104), v888, a0, v444, splat(v846 as u32));
																				v892 = cne_r(v891, splat(4294967295u32 as u32));
																				v893 = v892;
																				v894 = and_r(v888, v893);
																				v895 = any(&v894);
																				if v895 {
																					v903 = fla((fp as u64).wrapping_add(43776), 80);
																					ib8f1e233fd8b0629(cx, fp.wrapping_add(47104), v894, a0, v891);
																					v905 = fla((fp as u64).wrapping_add(55808), 80);
																					cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v894, 80);
																					v907 = iec775b709743af04(cx, fp.wrapping_add(47104), v894, splat64(a0 as u64), v444, v891, v903, splat(v846 as u32));
																					v908 = bsl_r(v894, v907, v892);
																					v911 = v908;
																					break 'b203;
																				} else {
																					v911 = v892;
																					break 'b203;
																				}
																			}
																			v912 = bsl_r(v888, v911, v886);
																			v898 = v912;
																			break 'b201;
																		} else {
																			v898 = v886;
																			break 'b201;
																		}
																	}
																	'b208: {
																		v899 = v898;
																		v900 = bic_r(v860, v899);
																		v901 = any(&v900);
																		if v901 {
																			v914 = i64d2df88112c494b(cx, fp.wrapping_add(37376), v900, a0, a1, v44, v438, v846);
																			v916 = bsl_r(v900, ceq_r(v914, R([vdupq_n_u32(0); 2])), v898);
																			v919 = v916;
																			break 'b208;
																		} else {
																			v919 = v898;
																			break 'b208;
																		}
																	}
																	'b214: {
																		v920 = v919;
																		v921 = bic_r(v860, v920);
																		v922 = any(&v921);
																		if v922 {
																			v924 = i29abc8f81ebf5921(cx, fp.wrapping_add(37376), v921, a0, a1, v44, v846, (-1i64 as i32));
																			v926 = bsl_r(v921, ceq_r(v924, R([vdupq_n_u32(0); 2])), v919);
																			v929 = v926;
																			break 'b214;
																		} else {
																			v929 = v919;
																			break 'b214;
																		}
																	}
																	'b224: {
																		v930 = v929;
																		v931 = and_r(v860, v930);
																		v932 = bic_r(v860, v931);
																		v933 = bic_r(v932, v847);
																		v934 = any(&v933);
																		if v934 {
																			v936 = i72de91c4b04dbb05(cx, fp.wrapping_add(37376), v933, splat64(a0 as u64), a1, splat(v846 as u32), v472, a3, a4, v848);
																			v937 = bsl_r(v933, v936, v848);
																			if a2 {
																				v946 = bsl_r(v933, v936, v849);
																				v947 = orr_r(v847, v933);
																				(v940, v941, v942) = (v947, v937, v946);
																				break 'b224;
																			} else {
																				(v940, v941, v942) = (v847, v937, v849);
																				break 'b224;
																			}
																		} else {
																			(v940, v941, v942) = (v847, v848, v849);
																			break 'b224;
																		}
																	}
																	v943 = bic_r(v860, v940);
																	v944 = any(&v943);
																	if v944 {
																		v950 = v846.wrapping_add(1u32);
																		(v845, v846, v847, v848, v849) = (v943, v950, v940, v941, v942);
																		continue 'l163;
																	} else {
																		(v852, v853, v854) = (v940, v941, v942);
																		break 'b176;
																	}
																} else {
																	(v852, v853, v854) = (v847, v848, v849);
																	break 'b176;
																}
															} else {
																(v852, v853, v854) = (v847, v848, v849);
																break 'b176;
															}
														}
														v855 = bic_r(v713, v852);
														v856 = bsl_r(v855, v853, v854);
														v63 = v856;
														break 'b5;
													}
												} else {
													v63 = v712;
													break 'b5;
												}
											}
										} else {
											v63 = v672;
											break 'b5;
										}
									} else {
										v63 = v592;
										break 'b5;
									}
								}
							} else {
								v63 = v491;
								break 'b5;
							}
						} else {
							v63 = v335;
							break 'b5;
						}
					}
				} else {
					v63 = v335;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

