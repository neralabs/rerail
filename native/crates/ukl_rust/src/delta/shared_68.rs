//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_serves`, called.
pub(super) unsafe fn ied430c09b80e804e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: bool;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v113: u32;
	let mut v111: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v145: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v166: R<2>;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v200: R<2>;
	let mut v204: R<2>;
	'b4: {
		v7 = k;
		v22 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v30 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v31 = (((a0 as u64)) as *const u64).read_unaligned();
		v33 = ceq_r(a2, splat(0u32 as u32));
		v34 = and_r(v7, v33);
		v35 = bic_r(v7, v34);
		v36 = any(&v35);
		if v36 {
			v38 = cle_r(a2, splat(v22 as u32));
			(v43, v44, v45) = (v35, splat(0u32 as u32), v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v58 = and_r(clt_r(v44, a2), v45);
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							v65 = ld_u8((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v59, v44), 1);
							v66 = v65;
							v73 = bsl_r(v59, ceq_r(v66, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v44), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v45);
							v74 = bic_r(v59, v34);
							v75 = any(&v74);
							if v75 {
								v79 = bsl_r(v74, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v74, v79, v73);
								continue 'l3;
							} else {
								v48 = v73;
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
				v49 = v48;
				v50 = and_r(v35, v49);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v52 = orr_r(v34, v50);
				v53 = bic_r(v35, v52);
				v54 = any(&v53);
				if v54 {
					'b16: {
						v82 = ceq_r(a2, splat(1u32 as u32));
						v84 = and_r(v82, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
						v86 = and_r(v84, splat(if ((v28 != 2u32)) { u32::MAX } else { 0 }));
						v87 = v86;
						v88 = and_r(v53, v87);
						v89 = any(&v88);
						if v89 {
							v94 = iac4e731d5a718a47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v88, v26, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
							v96 = bsl_r(v88, ne64(v94, splat64(0u64 as u64)), v86);
							v99 = v96;
							break 'b16;
						} else {
							v99 = v86;
							break 'b16;
						}
					}
					v100 = v99;
					v101 = and_r(v53, v100);
					v102 = bsl_r(v101, splat(if true { u32::MAX } else { 0 }), v51);
					v103 = orr_r(v52, v101);
					v104 = bic_r(v53, v103);
					v105 = any(&v104);
					if v105 {
						'b21: {
							if v30 {
								v113 = 0u32;
								break 'b21;
							} else {
								v111 = (((v31.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v113 = v111;
								break 'b21;
							}
						}
						(v115, v116, v117, v118) = (v104, splat(0u32 as u32), v103, v102);
						'l22: loop {
							'b27: {
								v119 = any(&v115);
								if v119 {
									v127 = clt_r(v116, splat(v113 as u32));
									v128 = and_r(v115, v127);
									v129 = any(&v128);
									if v129 {
										'b30: {
											v132 = (words2(v116)[first(&v128) & 7] as u32);
											v133 = ife144802480c39d8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v128, a0, v132);
											v135 = (((v133.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
											v137 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
											v138 = (v137 == 2u32);
											if v138 {
												v145 = splat(if v138 { u32::MAX } else { 0 });
												break 'b30;
											} else {
												v143 = bsl_r(v128, splat(if ((v137 == 3u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
												v145 = v143;
												break 'b30;
											}
										}
										'b33: {
											v146 = v145;
											v147 = bic_r(v128, v146);
											v149 = and_r(cge_r(splat(v135 as u32), a2), splat(1));
											v150 = (v137 == 0u32);
											if v150 {
												v153 = bsl_r(v147, ceq_r(splat(v135 as u32), a2), splat(if v150 { u32::MAX } else { 0 }));
												v156 = v153;
												break 'b33;
											} else {
												v156 = splat(if v150 { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v159 = cne_r(bsl_r(v147, and_r(v156, splat(1)), v149), R([vdupq_n_u32(0); 2]));
										(v161, v162, v163) = (v128, splat(0u32 as u32), v159);
										'l34: loop {
											'b39: {
												v164 = any(&v161);
												if v164 {
													v177 = and_r(clt_r(v162, a2), v163);
													v178 = and_r(v161, v177);
													v179 = any(&v178);
													if v179 {
														v182 = v133.wrapping_add(8u64);
														v183 = mul_r(splat(2u32 as u32), v162);
														v186 = ld_u16((0u64.wrapping_add((v182 as u64))) as *const u8, ix_on(v178, v183), 1);
														v187 = v186;
														v194 = bsl_r(v178, ceq_r(v187, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v162), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v163);
														v195 = bic_r(v178, v117);
														v196 = any(&v195);
														if v196 {
															v200 = bsl_r(v195, add_r(v162, splat(1u32 as u32)), v162);
															(v161, v162, v163) = (v195, v200, v194);
															continue 'l34;
														} else {
															v166 = v194;
															break 'b39;
														}
													} else {
														v166 = v163;
														break 'b39;
													}
												} else {
													v166 = v163;
													break 'b39;
												}
											}
											v167 = bic_r(v128, v117);
											v168 = v166;
											v169 = and_r(v167, v168);
											v170 = bsl_r(v169, splat(if true { u32::MAX } else { 0 }), v118);
											v171 = orr_r(v117, v169);
											v172 = bic_r(v128, v171);
											v173 = any(&v172);
											if v173 {
												v204 = bsl_r(v172, add_r(v116, splat(1u32 as u32)), v116);
												(v115, v116, v117, v118) = (v172, v204, v171, v170);
												continue 'l22;
											} else {
												(v121, v122) = (v171, v170);
												break 'b27;
											}
										}
									} else {
										(v121, v122) = (v117, v118);
										break 'b27;
									}
								} else {
									(v121, v122) = (v117, v118);
									break 'b27;
								}
							}
							v123 = bic_r(v104, v121);
							v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v122);
							v41 = v124;
							break 'b4;
						}
					} else {
						v41 = v102;
						break 'b4;
					}
				} else {
					v41 = v51;
					break 'b4;
				}
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `rr_child`, called.
pub(super) unsafe fn ied853b141440aa12(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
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
	let mut v48: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, splat(a1 as u32));
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i7525e0fed5e173fa(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i20d48d1c4c2ba564(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, splat(a1 as u32), v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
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

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn ied90df6f8cbb9eb6(cx: Cx) {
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
	i662642198431b34c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_diff`, called.
pub(super) unsafe fn iedb66c7ca983a311(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v36: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v8 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v36 = v21;
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
			v24 = fla((cx.fp as u64).wrapping_add(7168), 4);
			v25 = fla((cx.fp as u64).wrapping_add(7424), 1);
			v26 = fla((cx.fp as u64).wrapping_add(10240), 80);
			ic7bd6a0b383620dd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
			v28 = fla((cx.fp as u64).wrapping_add(29696), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v2, 80);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
			v31 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = bic_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v38 = fla((cx.fp as u64).wrapping_add(7744), 80);
					v39 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v40 = v39;
					v41 = and_r(v33, v40);
					v42 = bic_r(v33, v40);
					v43 = any(&v41);
					if v43 {
						v46 = ld_u64(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 80);
						v47 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
						v48 = fla((cx.fp as u64).wrapping_add(7724), 80);
						v49 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
						v50 = sub_r(v47, v49);
						v52 = lda_u64(add64(v46, splat64(600u64 as u64)), v41);
						v58 = lda_u32(add64(v46, add64(v52, cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2])))), v41);
						v61 = v58;
						break 'b8;
					} else {
						v61 = splat(v8 as u32);
						break 'b8;
					}
				}
				v63 = bsl_r(v33, bsl_r(v42, splat((1i64 as i32) as u32), v61), splat((-1i64 as i32) as u32));
				v36 = v63;
				break 'b3;
			} else {
				v36 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

/// `wave_source_count_inner`, called.
pub(super) unsafe fn iee334fc2f1e7c3b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = i4487d61982dcc91c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 1u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v167); stj_u32(v131, orr_r(splat(268435456u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn iee809d185b44aca0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn iee839e404e3b2b66(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ib174f54207d6cef4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_filter_scan`'s chunk of every lane.
pub(super) unsafe fn ieec3e12eab3f4a3b(cx: Cx) {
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
	i7c456a271fe3e228(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_of`, called.
pub(super) unsafe fn ieedc0d83da0fb700(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i6520cbf02770c0e5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan`'s chunk of every lane.
pub(super) unsafe fn ief2aa0f0a9dcb74d(cx: Cx) {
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
	ifec60b61b04f8fa9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn ief84cfbb8df23e2d(cx: Cx) {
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
	i0c2e2d764cf3c230(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_of`, called.
pub(super) unsafe fn ief8ce1b284e38e4f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v73: u32;
	let mut v84: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: bool;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v97: u64;
	let mut v129: u32;
	v6 = k;
	v18 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v18 as u64) as *mut u8, 176);
	v20 = (cx.fp as u64).wrapping_add(6584);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	(((v20 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(432u64));
	if a3 {
		'b7: {
			v27 = (cx.fp as u64).wrapping_add(6576);
			v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
			(((v27 as u64)) as *mut u64).write_unaligned(v30);
			v32 = (cx.fp as u64).wrapping_add(6592);
			v33 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v32 as u64)) as *mut u64).write_unaligned(v33.wrapping_add(344u64));
			v36 = (cx.fp as u64).wrapping_add(6608);
			v37 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(v37);
			v39 = (cx.fp as u64).wrapping_add(6612);
			v40 = (((v27 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v40.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v73 = v42;
				break 'b7;
			} else {
				v73 = v44;
				break 'b7;
			}
		}
		(((v39 as u64)) as *mut u32).write_unaligned(v73);
		v75 = (cx.fp as u64).wrapping_add(6600);
		(((v75 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v77 = (cx.fp as u64).wrapping_add(6604);
		(((v77 as u64)) as *mut u32).write_unaligned(0u32);
		v79 = (cx.fp as u64).wrapping_add(19968);
		core::ptr::copy((v18 as u64) as *const u8, (v79 as u64) as *mut u8, 216);
		return ;
	} else {
		'b8: {
			v47 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (cx.fp as u64).wrapping_add(6576);
			(((v49 as u64)) as *mut u64).write_unaligned(0u64);
			v51 = (cx.fp as u64).wrapping_add(6600);
			v52 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6604);
			v55 = (cx.fp as u64).wrapping_add(13316);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			(((v54 as u64)) as *mut u32).write_unaligned(v56);
			v58 = (cx.fp as u64).wrapping_add(6608);
			v59 = (cx.fp as u64).wrapping_add(13320);
			v60 = (((v59 as u64)) as *const u32).read_unaligned();
			(((v58 as u64)) as *mut u32).write_unaligned(v60);
			v62 = (cx.fp as u64).wrapping_add(6592);
			v63 = (((v47 as u64)) as *const u32).read_unaligned();
			v64 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v63);
			v65 = (((v47 as u64)) as *const u32).read_unaligned();
			v66 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v65);
			v68 = (((v66.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v68 == 810440018u32)) {
				v84 = 344u32;
				break 'b8;
			} else {
				v84 = 432u32;
				break 'b8;
			}
		}
		(((v62 as u64)) as *mut u64).write_unaligned(v64.wrapping_add(((v84 as u64))));
		v88 = (cx.fp as u64).wrapping_add(6612);
		(((v88 as u64)) as *mut u32).write_unaligned(0u32);
		v90 = (((v47 as u64)) as *const u32).read_unaligned();
		(v92, v93, v94) = (v6, 0u32, v90);
		'l9: loop {
			'b14: {
				v95 = any(&v92);
				if v95 {
					v100 = (((v55 as u64)) as *const u32).read_unaligned();
					v102 = splat(if ((v93 < v100)) { u32::MAX } else { 0 });
					v103 = and_r(v92, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (cx.fp as u64).wrapping_add(14592);
						v108 = (cx.fp as u64).wrapping_add(17152);
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, a0, splat(v94 as u32));
						v110 = fla((cx.fp as u64).wrapping_add(35840), 80);
						{ let f = at((cx.fp as u64).wrapping_add(35840), iota(0), 80); core::ptr::copy(f[first(&v103) & 7] as *const u8, (v108 as u64) as *mut u8, 80); }
						core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 80);
						v113 = (cx.fp as u64).wrapping_add(14640);
						v114 = (((v113 as u64)) as *const u32).read_unaligned();
						v115 = (cx.fp as u64).wrapping_add(14636);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = v114.wrapping_sub(v116);
						v118 = i29b7045ec04d71fe(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, v107);
						v119 = v117.wrapping_add(v118);
						v120 = (((v88 as u64)) as *const u32).read_unaligned();
						(((v88 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(v119));
						v123 = (cx.fp as u64).wrapping_add(14644);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v125 = if any(&v103) { v124 } else { v94 };
						if v104 {
							v129 = if any(&v103) { v93.wrapping_add(1u32) } else { v93 };
							(v92, v93, v94) = (v103, v129, v125);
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
			v97 = (cx.fp as u64).wrapping_add(19968);
			core::ptr::copy((v18 as u64) as *const u8, (v97 as u64) as *mut u8, 216);
			return ;
		}
	}
}

/// `wv_step`, called.
pub(super) unsafe fn iefa72b96f797351a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = v17.wrapping_add(48u32);
	(v24, v25, v26) = (v2, splat(0u32 as u32), splat(v22 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, splat(v21 as u32)));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ix_entry`, called.
pub(super) unsafe fn iefa9d542df137fc0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `k0_item`, called.
pub(super) unsafe fn iefeb156d61e2d8cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v11: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: u32;
	let mut v123: u32;
	let mut v129: u32;
	v11 = k;
	v36 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v36);
	v38 = (((a2 as u64)) as *const u64).read_unaligned();
	v40 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, ((v38 as u32)));
	v42 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v43 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v42);
	v45 = (((v40.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v46 = (v45 as u32);
	v49 = 420u32.wrapping_add(4u32.wrapping_mul(v46.wrapping_add(1u32)));
	v53 = v37.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v46)) as u64)));
	v54 = (((v53 as u64)) as *const u32).read_unaligned();
	v56 = v49.wrapping_add(36u32.wrapping_mul(v54));
	v57 = 2u32.wrapping_mul(a3);
	v63 = (((v37.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v63);
	v65 = (((a5 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	i59bd42bd6e897cf9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v40, v43, v65);
	v68 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 168);
	core::ptr::copy((v66 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v71 = a4.wrapping_add(168u64);
	v72 = (((a5 as u64)) as *const u32).read_unaligned();
	v79 = (((v40.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v72).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v71 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(176u64);
	v84 = (((v37.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = a4.wrapping_add(184u64);
	v89 = (((v37.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v87 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(192u64);
	v94 = (((v37.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(200u64);
	v99 = (((v37.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(208u64);
	v104 = (((v37.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(216u64);
	v109 = (((v37.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	(((a4.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v37);
	(((a4.wrapping_add(232u64) as u64)) as *mut u32).write_unaligned(v46);
	(((a4.wrapping_add(236u64) as u64)) as *mut u32).write_unaligned(a3);
	v118 = a4.wrapping_add(240u64);
	v119 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v118 as u64)) as *mut u32).write_unaligned(v119);
	v121 = (((v53 as u64)) as *const u32).read_unaligned();
	v123 = v49.wrapping_add(36u32.wrapping_mul(v121));
	v129 = (((v37.wrapping_add(((v123.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v129;
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn if0146984107f3959(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26880);
				ief8ce1b284e38e4f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
				v120 = (cx.fp as u64).wrapping_add(33792);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20180);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35840);
				id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(38144);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(41472);
				i1d4b3a5617a6b065(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44800);
				i2dd2d0a27d4593e9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 360);
				i876dcf6ced44b4f9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_word`, called.
pub(super) unsafe fn if0675e615f3dee5e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v221: bool;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v223: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v181: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v302: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v265: R<4>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v314: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v278: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v701: R<4>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v714: R<2>;
	let mut v715: R<4>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v316: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v506: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v515: R<4>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v726: R<4>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v732: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<4>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v350: bool;
	let mut v537: bool;
	let mut v516: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v744: bool;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v352: R<4>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v746: R<4>;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v801: R<2>;
	let mut v802: R<4>;
	let mut v804: R<4>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v558: R<4>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v573: R<4>;
	let mut v581: R<4>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v597: R<4>;
	let mut v598: R<4>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v758: R<4>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v765: R<4>;
	let mut v767: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v780: R<4>;
	let mut v788: R<4>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v747: R<2>;
	let mut v748: R<4>;
	let mut v749: R<2>;
	let mut v816: bool;
	let mut v384: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v410: R<4>;
	let mut v587: R<2>;
	let mut v604: R<2>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v794: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v818: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v619: bool;
	let mut v828: R<4>;
	let mut v829: R<4>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v819: R<4>;
	let mut v820: R<2>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v490: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v621: R<4>;
	let mut v835: bool;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v644: R<4>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v649: R<2>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v656: R<4>;
	let mut v659: R<4>;
	let mut v660: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v673: R<4>;
	let mut v681: R<4>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v444: bool;
	let mut v687: R<2>;
	let mut v873: R<2>;
	let mut v877: R<4>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v837: R<2>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v842: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v855: R<4>;
	let mut v863: R<4>;
	let mut v864: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v890: R<2>;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v472: R<4>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v486: R<2>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v153, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v153))), R([vdupq_n_u32(0); 2]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v181 = bsl_r(v177, add_r(v107, splat(1u32 as u32)), v107);
									(v106, v107, v108) = (v177, v181, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v185 = ceq_r(v41, splat(2u32 as u32));
				v186 = and_r(v87, v185);
				v187 = any(&v186);
				if v187 {
					v193 = ceq_r(a4, splat(0u32 as u32));
					v194 = bic_r(v186, v193);
					v195 = bsl_r(v194, v53, v45);
					v197 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v198 = cat_w(v195, R([vdupq_n_u32(0); 2]));
					v200 = lo::<2, 4>(bsl_w(v186, { let w0 = l64(v197); let w1 = l64(v198); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v201 = add64(v197, splat64(63u64 as u64));
					v203 = add64(bsl_w(v186, { let w0 = l64(v201); let w1 = l64(v198); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v206 = lt64(v203, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v207 = bic_r(v186, v206);
					v209 = bsl_r(v207, v57, (lo::<2, 4>(v203)));
					(v218, v219, v220) = (v186, v200, v85);
					'l17: loop {
						'b28: {
							v221 = any(&v218);
							if v221 {
								v229 = clt_r(v219, v209);
								v230 = and_r(v218, v229);
								v231 = any(&v230);
								if v231 {
									'b38: {
										v234 = i0f2e5ce211234269(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v230, a0, a3, v219);
										v235 = and_r(v230, v193);
										v236 = bic_r(v230, v193);
										v237 = any(&v235);
										if v237 {
											v240 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, a0, a3, v234);
											v241 = v240;
											v243 = sub64(v241, v61);
											v246 = v243;
											break 'b38;
										} else {
											v246 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v248 = bsl_w(v236, cat_w(v234, R([vdupq_n_u32(0); 2])), v246);
									v250 = mul64(cat_w(v219, R([vdupq_n_u32(0); 2])), v198);
									v252 = ge64(v250, add64(v197, splat64(64u64 as u64)));
									v256 = orr_r(v252, ge64(v197, add64(v250, v198)));
									v257 = and_r(v230, v256);
									v258 = bic_r(v230, v257);
									v260 = ge64(v250, v197);
									v261 = bic_r(v258, v260);
									v265 = shlv64(v248, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v250, v197))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v273 = bsl_w(v230, orr_r(v220, bsl_w(v258, bsl_w(v261, shrv64(v248, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v197, v250))), R([vdupq_n_u32(0); 2]))), splat(63))), v265), splat64(0u64 as u64))), v220);
									v274 = bic_r(v230, v84);
									v275 = any(&v274);
									if v275 {
										v278 = bsl_r(v274, add_r(v219, splat(1u32 as u32)), v219);
										(v218, v219, v220) = (v274, v278, v273);
										continue 'l17;
									} else {
										v223 = v273;
										break 'b28;
									}
								} else {
									v223 = v220;
									break 'b28;
								}
							} else {
								v223 = v220;
								break 'b28;
							}
						}
						v224 = bic_r(v186, v84);
						v225 = bsl_w(v224, v223, v86);
						v226 = orr_r(v84, v224);
						(v212, v213, v214) = (v226, v223, v225);
						break 'b18;
					}
				} else {
					(v212, v213, v214) = (v84, v85, v86);
					break 'b18;
				}
			}
			v215 = bic_r(v87, v212);
			v216 = any(&v215);
			if v216 {
				'b37: {
					v282 = ceq_r(v41, splat(4u32 as u32));
					v283 = and_r(v215, v282);
					v284 = any(&v283);
					if v284 {
						'b40: {
							v288 = lda_u64(add64(a0, splat64(248u64 as u64)), v283);
							v290 = ceq_r(a4, splat(0u32 as u32));
							v291 = and_r(v283, v290);
							v292 = any(&v291);
							if v292 {
								v302 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v311, v312, v313) = (v291, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v314 = any(&v311);
										if v314 {
											v320 = cgt_r(sub_r(v312, v313), splat(1u32 as u32));
											v321 = and_r(v311, v320);
											v322 = any(&v321);
											if v322 {
												v326 = R(core::array::from_fn(|r| vshlq_u32(add_r(v313, v312).0[r], vdupq_n_s32(-1))));
												v328 = lda_u32(add64(a3, splat64(24u64 as u64)), v321);
												v330 = lda_u32(add64(a3, splat64(28u64 as u64)), v321);
												v336 = lda_u64(add64(v288, cat_w(add_r(add_r(v328, mul_r(v326, v330)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v321);
												v338 = ge64(v302, v336);
												v339 = and_r(v321, v338);
												v340 = bic_r(v321, v338);
												v341 = bsl_r(v339, v326, v313);
												v342 = bsl_r(v340, v326, v312);
												v343 = bic_r(v321, v212);
												(v311, v312, v313) = (v343, v342, v341);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v316 = bic_r(v291, v212);
									(v346, v347, v348, v349) = (v316, v313, v24, v213);
									'l59: loop {
										'b76: {
											v350 = any(&v346);
											if v350 {
												v357 = clt_r(v347, v57);
												v358 = and_r(v346, v357);
												v359 = any(&v358);
												if v359 {
													'b96: {
														v363 = lda_u32(add64(a3, splat64(24u64 as u64)), v358);
														v365 = lda_u32(add64(a3, splat64(28u64 as u64)), v358);
														v367 = add_r(v363, mul_r(v347, v365));
														v371 = lda_u64(add64(v288, cat_w(add_r(v367, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v358);
														v372 = add64(v302, splat64(64u64 as u64));
														v374 = ge64(v371, v372);
														v375 = and_r(v358, v374);
														v376 = orr_r(v348, v375);
														v377 = bic_r(v358, v376);
														v378 = bic_r(v377, v212);
														v379 = any(&v378);
														if v379 {
															v384 = lda_u64(add64(v288, cat_w(v367, R([vdupq_n_u32(0); 2]))), v378);
															v388 = lda_u64(add64(v288, cat_w(add_r(v367, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v378);
															v389 = v388;
															v390 = v384;
															v391 = sub64(v389, v390);
															v392 = { let w0 = l64(v391); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v394 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v392)));
															v395 = mul_r(v347, splat(128u32 as u32));
															v396 = sub_r(v49, v395);
															v398 = clt_r(splat(128u32 as u32), v396);
															v399 = bic_r(v378, v398);
															v400 = bsl_r(v399, v396, splat(128u32 as u32));
															v402 = ceq_r(v394, splat(0u32 as u32));
															v403 = and_r(v378, v402);
															v404 = bic_r(v378, v376);
															v405 = bic_r(v404, v403);
															v406 = bic_r(v405, v212);
															v407 = any(&v406);
															if v407 {
																'b108: {
																	v413 = ge64(v371, v302);
																	v414 = bic_r(v406, v413);
																	v415 = any(&v414);
																	if v415 {
																		v418 = sub64(v302, v371);
																		v419 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																		v422 = bsl_r(v414, (lo::<2, 4>(bsl_w(v414, { let w0 = l64(v418); let w1 = l64(v419); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v425 = v422;
																		break 'b108;
																	} else {
																		v425 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v426 = add64(v302, splat64(63u64 as u64));
																v427 = sub64(v426, v371);
																v428 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																v431 = add_r((lo::<2, 4>(bsl_w(v406, { let w0 = l64(v427); let w1 = l64(v428); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v433 = clt_r(v400, v431);
																v434 = bic_r(v406, v433);
																v435 = bsl_r(v434, v431, v400);
																v437 = lt64(v426, v371);
																v438 = and_r(v406, v437);
																v439 = bsl_r(v438, splat(0u32 as u32), v435);
																(v441, v442, v443) = (v406, v425, v349);
																'l114: loop {
																	v444 = any(&v441);
																	if v444 {
																		v447 = clt_r(v442, v439);
																		v448 = and_r(v441, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v448, a0, a3, add_r(v395, v442));
																			v455 = sub64(v453, v390);
																			v458 = add64(v371, mul64(cat_w(v442, R([vdupq_n_u32(0); 2])), v428));
																			v459 = ge64(v458, v372);
																			v463 = orr_r(v459, ge64(v302, add64(v458, v428)));
																			v464 = and_r(v448, v463);
																			v465 = bic_r(v448, v464);
																			v467 = ge64(v458, v302);
																			v468 = bic_r(v465, v467);
																			v472 = shlv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v458, v302))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v480 = bsl_w(v448, orr_r(v443, bsl_w(v465, bsl_w(v468, shrv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v302, v458))), R([vdupq_n_u32(0); 2]))), splat(63))), v472), splat64(0u64 as u64))), v443);
																			v481 = bic_r(v448, v212);
																			v482 = any(&v481);
																			if v482 {
																				v486 = bsl_r(v481, add_r(v442, splat(1u32 as u32)), v442);
																				(v441, v442, v443) = (v481, v486, v480);
																				continue 'l114;
																			} else {
																				v410 = v480;
																				break 'b96;
																			}
																		} else {
																			v410 = v443;
																			break 'b96;
																		}
																	} else {
																		v410 = v443;
																		break 'b96;
																	}
																}
															} else {
																v410 = v349;
																break 'b96;
															}
														} else {
															v410 = v349;
															break 'b96;
														}
													}
													if v379 {
														v490 = bsl_r(v378, add_r(v347, splat(1u32 as u32)), v347);
														(v346, v347, v348, v349) = (v378, v490, v376, v410);
														continue 'l59;
													} else {
														v352 = v410;
														break 'b76;
													}
												} else {
													v352 = v349;
													break 'b76;
												}
											} else {
												v352 = v349;
												break 'b76;
											}
										}
										v353 = bsl_w(v316, v352, v214);
										v354 = orr_r(v212, v316);
										(v305, v306, v307) = (v354, v352, v353);
										break 'b40;
									}
								}
							} else {
								(v305, v306, v307) = (v212, v213, v214);
								break 'b40;
							}
						}
						v308 = bic_r(v283, v305);
						v309 = any(&v308);
						if v309 {
							'b61: {
								v494 = cgt_r(v45, splat(0u32 as u32));
								v495 = and_r(v308, v494);
								v496 = any(&v495);
								if v496 {
									v500 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v501 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v503 = lo::<2, 4>(bsl_w(v495, { let w0 = l64(v500); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v504 = add64(v500, splat64(63u64 as u64));
									v506 = add64(bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v509 = lt64(v506, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v510 = bic_r(v495, v509);
									v512 = bsl_r(v510, v57, (lo::<2, 4>(v506)));
									(v534, v535, v536) = (v495, v503, v306);
									'l60: loop {
										v537 = any(&v534);
										if v537 {
											v540 = clt_r(v535, v512);
											v541 = and_r(v534, v540);
											v542 = any(&v541);
											if v542 {
												v546 = mul64(cat_w(v535, R([vdupq_n_u32(0); 2])), v501);
												v548 = lda_u32(add64(a3, splat64(24u64 as u64)), v541);
												v550 = lda_u32(add64(a3, splat64(28u64 as u64)), v541);
												v555 = lda_u64(add64(v288, cat_w(add_r(v548, mul_r(v535, v550)), R([vdupq_n_u32(0); 2]))), v541);
												v556 = v555;
												v558 = sub64(v556, v61);
												v560 = ge64(v546, add64(v500, splat64(64u64 as u64)));
												v564 = orr_r(v560, ge64(v500, add64(v546, v501)));
												v565 = and_r(v541, v564);
												v566 = bic_r(v541, v565);
												v568 = ge64(v546, v500);
												v569 = bic_r(v566, v568);
												v573 = shlv64(v558, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v546, v500))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v581 = bsl_w(v541, orr_r(v536, bsl_w(v566, bsl_w(v569, shrv64(v558, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v500, v546))), R([vdupq_n_u32(0); 2]))), splat(63))), v573), splat64(0u64 as u64))), v536);
												v582 = bic_r(v541, v305);
												v583 = any(&v582);
												if v583 {
													v587 = bsl_r(v582, add_r(v535, splat(1u32 as u32)), v535);
													(v534, v535, v536) = (v582, v587, v581);
													continue 'l60;
												} else {
													v515 = v581;
													break 'b61;
												}
											} else {
												v515 = v536;
												break 'b61;
											}
										} else {
											v515 = v536;
											break 'b61;
										}
									}
								} else {
									v515 = v306;
									break 'b61;
								}
							}
							v516 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v522 = mul64(add64(shr64(add64(mul64(v516, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v524 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v525 = add64(v524, splat64(64u64 as u64));
							v527 = ge64(v522, v525);
							v528 = and_r(v308, v527);
							v529 = bsl_w(v528, v515, v307);
							v530 = orr_r(v305, v528);
							v531 = bic_r(v308, v530);
							v532 = any(&v531);
							if v532 {
								'b89: {
									v591 = lt64(v522, v524);
									v592 = and_r(v531, v591);
									v593 = bic_r(v531, v591);
									v594 = any(&v592);
									if v594 {
										v597 = sub64(v524, v522);
										v598 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v600 = lo::<2, 4>(bsl_w(v592, { let w0 = l64(v597); let w1 = l64(v598); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v603 = v600;
										break 'b89;
									} else {
										v603 = splat(v28 as u32);
										break 'b89;
									}
								}
								v604 = bsl_r(v593, splat(0u32 as u32), v603);
								v606 = sub64(add64(v524, splat64(63u64 as u64)), v522);
								v607 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v610 = add_r((lo::<2, 4>(bsl_w(v531, { let w0 = l64(v606); let w1 = l64(v607); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v612 = clt_r(v57, v610);
								v613 = bic_r(v531, v612);
								v614 = bsl_r(v613, v610, v57);
								(v616, v617, v618) = (v531, v604, v515);
								'l97: loop {
									'b111: {
										v619 = any(&v616);
										if v619 {
											v626 = clt_r(v617, v614);
											v627 = and_r(v616, v626);
											v628 = any(&v627);
											if v628 {
												v632 = lda_u32(add64(a3, splat64(24u64 as u64)), v627);
												v634 = lda_u32(add64(a3, splat64(28u64 as u64)), v627);
												v636 = add_r(v632, mul_r(v617, v634));
												v640 = lda_u64(add64(v288, cat_w(add_r(v636, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v627);
												v641 = v640;
												v644 = lda_u64(add64(v288, cat_w(v636, R([vdupq_n_u32(0); 2]))), v627);
												v646 = sub64(v641, v644);
												v647 = { let w0 = l64(v646); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v649 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v647)));
												v653 = lda_u64(add64(v288, cat_w(add_r(v636, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v627);
												v654 = shl64(v653, (7u64 as u32) % 64);
												v656 = orr_r(v654, cat_w(v649, R([vdupq_n_u32(0); 2])));
												v659 = add64(v522, mul64(cat_w(v617, R([vdupq_n_u32(0); 2])), v607));
												v660 = ge64(v659, v525);
												v664 = orr_r(v660, ge64(v524, add64(v659, v607)));
												v665 = and_r(v627, v664);
												v666 = bic_r(v627, v665);
												v668 = ge64(v659, v524);
												v669 = bic_r(v666, v668);
												v673 = shlv64(v656, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v659, v524))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v681 = bsl_w(v627, orr_r(v618, bsl_w(v666, bsl_w(v669, shrv64(v656, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v524, v659))), R([vdupq_n_u32(0); 2]))), splat(63))), v673), splat64(0u64 as u64))), v618);
												v682 = bic_r(v627, v530);
												v683 = any(&v682);
												if v683 {
													v687 = bsl_r(v682, add_r(v617, splat(1u32 as u32)), v617);
													(v616, v617, v618) = (v682, v687, v681);
													continue 'l97;
												} else {
													v621 = v681;
													break 'b111;
												}
											} else {
												v621 = v618;
												break 'b111;
											}
										} else {
											v621 = v618;
											break 'b111;
										}
									}
									v622 = bsl_w(v531, v621, v529);
									v623 = orr_r(v530, v531);
									(v295, v296, v297) = (v623, v621, v622);
									break 'b37;
								}
							} else {
								(v295, v296, v297) = (v530, v515, v529);
								break 'b37;
							}
						} else {
							(v295, v296, v297) = (v305, v306, v307);
							break 'b37;
						}
					} else {
						(v295, v296, v297) = (v212, v213, v214);
						break 'b37;
					}
				}
				v298 = bic_r(v215, v295);
				v299 = any(&v298);
				if v299 {
					'b58: {
						v691 = ceq_r(v41, splat(5u32 as u32));
						v692 = and_r(v298, v691);
						v693 = any(&v692);
						if v693 {
							'b63: {
								v697 = lda_u64(add64(a0, splat64(248u64 as u64)), v692);
								v699 = lda_u32(add64(a0, splat64(304u64 as u64)), v692);
								v701 = add64(v697, cat_w(v699, R([vdupq_n_u32(0); 2])));
								v702 = mul_r(splat(8u32 as u32), a5);
								v704 = lda_u32(add64(a0, splat64(312u64 as u64)), v692);
								v707 = add64(v701, cat_w(mul_r(v702, v704), R([vdupq_n_u32(0); 2])));
								v709 = ceq_r(a4, splat(1u32 as u32));
								v710 = and_r(v692, v709);
								v711 = any(&v710);
								if v711 {
									v720 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v721 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v723 = lo::<2, 4>(bsl_w(v710, { let w0 = l64(v720); let w1 = l64(v721); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v724 = add64(v720, splat64(63u64 as u64));
									v726 = add64(bsl_w(v710, { let w0 = l64(v724); let w1 = l64(v721); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v729 = lt64(v726, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v730 = bic_r(v710, v729);
									v732 = bsl_r(v730, v57, (lo::<2, 4>(v726)));
									(v741, v742, v743) = (v710, v723, v296);
									'l62: loop {
										'b83: {
											v744 = any(&v741);
											if v744 {
												v752 = clt_r(v742, v732);
												v753 = and_r(v741, v752);
												v754 = any(&v753);
												if v754 {
													v758 = mul64(cat_w(v742, R([vdupq_n_u32(0); 2])), v721);
													v762 = lda_u64(add64(v707, cat_w(mul_r(splat(8u32 as u32), v742), R([vdupq_n_u32(0); 2]))), v753);
													v763 = v762;
													v765 = sub64(v763, v61);
													v767 = ge64(v758, add64(v720, splat64(64u64 as u64)));
													v771 = orr_r(v767, ge64(v720, add64(v758, v721)));
													v772 = and_r(v753, v771);
													v773 = bic_r(v753, v772);
													v775 = ge64(v758, v720);
													v776 = bic_r(v773, v775);
													v780 = shlv64(v765, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v758, v720))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v788 = bsl_w(v753, orr_r(v743, bsl_w(v773, bsl_w(v776, shrv64(v765, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v720, v758))), R([vdupq_n_u32(0); 2]))), splat(63))), v780), splat64(0u64 as u64))), v743);
													v789 = bic_r(v753, v295);
													v790 = any(&v789);
													if v790 {
														v794 = bsl_r(v789, add_r(v742, splat(1u32 as u32)), v742);
														(v741, v742, v743) = (v789, v794, v788);
														continue 'l62;
													} else {
														v746 = v788;
														break 'b83;
													}
												} else {
													v746 = v743;
													break 'b83;
												}
											} else {
												v746 = v743;
												break 'b83;
											}
										}
										v747 = bic_r(v710, v295);
										v748 = bsl_w(v747, v746, v297);
										v749 = orr_r(v295, v747);
										(v735, v736, v737) = (v749, v746, v748);
										break 'b63;
									}
								} else {
									(v735, v736, v737) = (v295, v296, v297);
									break 'b63;
								}
							}
							v738 = bic_r(v692, v735);
							v739 = any(&v738);
							if v739 {
								v798 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v799 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v801 = lo::<2, 4>(bsl_w(v738, { let w0 = l64(v798); let w1 = l64(v799); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v802 = add64(v798, splat64(63u64 as u64));
								v804 = add64(bsl_w(v738, { let w0 = l64(v802); let w1 = l64(v799); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v807 = lt64(v804, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v808 = bic_r(v738, v807);
								v810 = bsl_r(v808, v49, (lo::<2, 4>(v804)));
								(v813, v814, v815) = (v738, v801, v736);
								'l84: loop {
									'b100: {
										v816 = any(&v813);
										if v816 {
											v823 = clt_r(v814, v810);
											v824 = and_r(v813, v823);
											v825 = any(&v824);
											if v825 {
												v828 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v824, a0, a3, v814);
												v829 = v828;
												(v832, v833, v834) = (v824, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v835 = any(&v832);
														if v835 {
															v867 = clt_r(v833, v834);
															v868 = and_r(v832, v867);
															v869 = any(&v868);
															if v869 {
																v873 = R(core::array::from_fn(|r| vshlq_u32(add_r(v833, v834).0[r], vdupq_n_s32(-1))));
																v877 = lda_u64(add64(v707, cat_w(mul_r(splat(8u32 as u32), v873), R([vdupq_n_u32(0); 2]))), v868);
																v880 = lt64s(v877, v829);
																v881 = and_r(v868, v880);
																v882 = bic_r(v868, v880);
																v884 = bsl_r(v881, add_r(v873, splat(1u32 as u32)), v833);
																v885 = bsl_r(v882, v873, v834);
																v886 = bic_r(v868, v735);
																(v832, v833, v834) = (v886, v884, v885);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v837 = bic_r(v824, v735);
													v839 = mul64(cat_w(v814, R([vdupq_n_u32(0); 2])), v799);
													v840 = cat_w(v833, R([vdupq_n_u32(0); 2]));
													v842 = ge64(v839, add64(v798, splat64(64u64 as u64)));
													v846 = orr_r(v842, ge64(v798, add64(v839, v799)));
													v847 = and_r(v837, v846);
													v848 = bic_r(v837, v847);
													v850 = ge64(v839, v798);
													v851 = bic_r(v848, v850);
													v855 = shlv64(v840, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v839, v798))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v863 = bsl_w(v837, orr_r(v815, bsl_w(v848, bsl_w(v851, shrv64(v840, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v798, v839))), R([vdupq_n_u32(0); 2]))), splat(63))), v855), splat64(0u64 as u64))), v815);
													v864 = any(&v837);
													if v864 {
														v890 = bsl_r(v837, add_r(v814, splat(1u32 as u32)), v814);
														(v813, v814, v815) = (v837, v890, v863);
														continue 'l84;
													} else {
														v818 = v863;
														break 'b100;
													}
												}
											} else {
												v818 = v815;
												break 'b100;
											}
										} else {
											v818 = v815;
											break 'b100;
										}
									}
									v819 = bsl_w(v738, v818, v737);
									v820 = orr_r(v735, v738);
									(v714, v715) = (v820, v819);
									break 'b58;
								}
							} else {
								(v714, v715) = (v735, v737);
								break 'b58;
							}
						} else {
							(v714, v715) = (v295, v297);
							break 'b58;
						}
					}
					v716 = bic_r(v298, v714);
					v717 = bsl_w(v716, splat64(0u64 as u64), v715);
					v190 = v717;
					break 'b13;
				} else {
					v190 = v297;
					break 'b13;
				}
			} else {
				v190 = v214;
				break 'b13;
			}
		} else {
			v190 = v86;
			break 'b13;
		}
	}
	return v190;
}

/// `ch_kf`, called.
pub(super) unsafe fn if090ee4e42f84352(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8112);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8116);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8120);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8124);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8128);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8132);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8136);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8140);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8144);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(14848);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

