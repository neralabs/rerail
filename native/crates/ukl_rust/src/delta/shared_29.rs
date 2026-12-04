//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_mark_groups`, called.
pub(super) unsafe fn i4d39d44a69557000(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v209: u32;
	let mut v67: u32;
	let mut v113: u32;
	let mut v82: u32;
	let mut v203: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v109: u32;
	let mut v117: u32;
	let mut v91: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b11: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = any(&v1);
						if v53 {
							if ((0u32 < v44)) {
								(v58, v59, v60) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v67 == 6u32)) {
											v82 = 1u32;
											break 'b26;
										} else {
											v82 = v59;
											break 'b26;
										}
									}
									'b35: {
										if ((v67 == 1u32)) {
											v86 = (v60 | 1u32.wrapping_shl(v58 as u32));
											v89 = v86;
											break 'b35;
										} else {
											v89 = v60;
											break 'b35;
										}
									}
									if v53 {
										v91 = v58.wrapping_add(1u32);
										if v53 {
											if ((v91 < v44)) {
												(v58, v59, v60) = (v91, v82, v89);
												continue 'l14;
											} else {
												(v70, v71) = (v82, v89);
												break 'b11;
											}
										} else {
											(v70, v71) = (v82, v89);
											break 'b11;
										}
									} else {
										(v70, v71) = (v82, v89);
										break 'b11;
									}
								}
							} else {
								(v70, v71) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v109 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v109 < 8u32)) {
												v117 = v109;
												break 'b40;
											} else {
												v117 = 8u32;
												break 'b40;
											}
										}
										if v53 {
											if ((1u32 <= v117)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v113 = v121;
																	break 'b23;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													}
													'b61: {
														if v53 {
															'b64: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i4809e0cb19bd3ce1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i9ba070ce1cd0be18(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i4809e0cb19bd3ce1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b64;
																					} else {
																						v184 = v121;
																						break 'b64;
																					}
																				} else {
																					v184 = v121;
																					break 'b64;
																				}
																			} else {
																				v184 = v121;
																				break 'b64;
																			}
																		} else {
																			v184 = v121;
																			break 'b64;
																		}
																	} else {
																		v184 = v121;
																		break 'b64;
																	}
																} else {
																	v184 = v121;
																	break 'b64;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b61;
														} else {
															(v155, v156) = (v119, v121);
															break 'b61;
														}
													}
													if v53 {
														v194 = v120.wrapping_add(1u32);
														if v53 {
															if ((v194 <= v117)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l49;
															} else {
																v113 = v156;
																break 'b23;
															}
														} else {
															v113 = v156;
															break 'b23;
														}
													} else {
														v113 = v156;
														break 'b23;
													}
												}
											} else {
												v113 = 0u32;
												break 'b23;
											}
										} else {
											v113 = 0u32;
											break 'b23;
										}
									} else {
										v113 = 0u32;
										break 'b23;
									}
								} else {
									v113 = 0u32;
									break 'b23;
								}
							} else {
								v113 = 0u32;
								break 'b23;
							}
						} else {
							v113 = 0u32;
							break 'b23;
						}
					}
					if v53 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v113.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
						continue 'l3;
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

/// `wave_retract_scan_items`'s chunk of every lane.
pub(super) unsafe fn i4d46019ff9485422(cx: Cx) {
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
	i6ab12775e7d8f438(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_proposer`, called.
pub(super) unsafe fn i4d9ad8aa0fbaf9af(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v130: R<2>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v186: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v190: R<2>;
	'b5: {
		v0 = k;
		v20 = (l64(a0)[first(&v0)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = ie00424ee17d354ff(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1);
				sta_u32(a2, v0, v36);
				sta_u32(a3, v0, splat(0u32 as u32));
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v0);
				v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
				v46 = R(core::array::from_fn(|r| vshlq_u32(and_r(v44, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v47 = lda_u64(v39, v0);
				v50 = lda_u32(add64(v47, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
				v51 = cne_r(v50, splat(2u32 as u32));
				v53 = orr_r(v51, ceq_r(v46, splat(0u32 as u32)));
				v54 = v53;
				v55 = bic_r(v0, v54);
				v56 = any(&v55);
				if v56 {
					v62 = ifeb73f04f7f537fd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v55, a0, a1);
					v63 = bsl_r(v55, v62, v53);
					v66 = v63;
					break 'b6;
				} else {
					v66 = v53;
					break 'b6;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				'b11: {
					v72 = fla(cx.fp as u64 + 10496, 280);
					v73 = lda_u64(v39, v69);
					v75 = lda_u64(add64(a0, splat64(184u64 as u64)), v69);
					v77 = lda_u64(add64(a0, splat64(192u64 as u64)), v69);
					v79 = lda_u32(add64(a0, splat64(200u64 as u64)), v69);
					v80 = add64(a0, splat64(208u64 as u64));
					v81 = lda_u64(v39, v69);
					v85 = lda_u32(add64(v81, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v86 = fla(cx.fp as u64 + 19456, 280);
					v87 = (l64(a0)[first(&v69)] as u64);
					v89 = eq64(a0, splat64(v87 as u64));
					v90 = bic_r(v69, v89);
					v91 = (l64(v73)[first(&v69)] as u64);
					v93 = eq64(v73, splat64(v91 as u64));
					v94 = bic_r(v69, v93);
					v95 = orr_r(v90, v94);
					v96 = (l64(v75)[first(&v69)] as u64);
					v98 = eq64(v75, splat64(v96 as u64));
					v99 = bic_r(v69, v98);
					v100 = orr_r(v95, v99);
					v101 = (l64(v77)[first(&v69)] as u64);
					v103 = eq64(v77, splat64(v101 as u64));
					v104 = bic_r(v69, v103);
					v105 = orr_r(v100, v104);
					v106 = (l64(v80)[first(&v69)] as u64);
					v108 = eq64(v80, splat64(v106 as u64));
					v109 = bic_r(v69, v108);
					v110 = orr_r(v105, v109);
					v111 = any(&v110);
					if v111 {
						ied80495d42b27efc(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v69, a0, v73, v75, v77, v79, v80, v85, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
						v115 = fla(cx.fp as u64 + 48640, 280);
						cpy(at((cx.fp as u64 + 19456), iota(0), 280), at((cx.fp as u64 + 48640), iota(0), 280), &v69, 280);
						break 'b11;
					} else {
						ia1acd384e6efd766(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v69, v87, v91, v96, v101, v79, v106, v85, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v119 = fla(cx.fp as u64 + 48640, 280);
						cpy(at((cx.fp as u64 + 19456), iota(0), 280), at((cx.fp as u64 + 48640), iota(0), 280), &v69, 280);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 10496), iota(0), 280), at((cx.fp as u64 + 19456), iota(0), 280), &v69, 280);
				(v124, v125, v126, v127) = (v69, splat(0u32 as u32), a1, splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v133 = clt_r(v125, splat(8u32 as u32));
							v134 = R(core::array::from_fn(|r| vshlq_u32(v46.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v125.0[r], vdupq_n_u32(31)))))));
							v137 = and_r(v133, cne_r(v134, splat(0u32 as u32)));
							v138 = and_r(v124, v137);
							v139 = any(&v138);
							if v139 {
								'b20: {
									v142 = lda_u64(v39, v138);
									v146 = lda_u32(add64(v142, cat_w(add_r(v126, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v138);
									v151 = bsl_r(v138, add_r(v126, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v126);
									v153 = ceq_r(and_r(v134, splat(1u32 as u32)), splat(0u32 as u32));
									v154 = v153;
									v155 = bic_r(v138, v154);
									v156 = any(&v155);
									if v156 {
										v159 = ifeb73f04f7f537fd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v155, a0, v151);
										v160 = bsl_r(v155, v159, v153);
										v163 = v160;
										break 'b20;
									} else {
										v163 = v153;
										break 'b20;
									}
								}
								'b25: {
									v164 = v163;
									v165 = and_r(v138, v164);
									v166 = bic_r(v138, v165);
									v167 = bic_r(v166, v68);
									v168 = any(&v167);
									if v168 {
										v170 = lda_u32(a3, v167);
										sta_u32(a3, v167, add_r(v170, splat(1u32 as u32)));
										v173 = ie00424ee17d354ff(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v167, v72, v151);
										v174 = lda_u32(a2, v167);
										v176 = clt_r(v173, v174);
										v177 = and_r(v167, v176);
										v178 = any(&v177);
										if v178 {
											sta_u32(a2, v177, v173);
											v186 = bsl_r(v177, v151, v127);
											v181 = v186;
											break 'b25;
										} else {
											v181 = v127;
											break 'b25;
										}
									} else {
										v181 = v127;
										break 'b25;
									}
								}
								v182 = bic_r(v138, v68);
								v183 = any(&v182);
								if v183 {
									v190 = bsl_r(v182, add_r(v125, splat(1u32 as u32)), v125);
									(v124, v125, v126, v127) = (v182, v190, v151, v181);
									continue 'l12;
								} else {
									v130 = v181;
									break 'b17;
								}
							} else {
								v130 = v127;
								break 'b17;
							}
						} else {
							v130 = v127;
							break 'b17;
						}
					}
					v131 = bsl_r(v69, v130, splat(4294967295u32 as u32));
					v60 = v131;
					break 'b5;
				}
			} else {
				v60 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i2c5ec367f57e280c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, v24, v29);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `ukl_atomic_add_at`, called.
#[inline]
pub(super) unsafe fn i4dc486f6a9337928(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `ow_hash`, called.
pub(super) unsafe fn i4dd67855acb76804(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v32);
						v41 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = i6f06a9ca7b58640d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `k0_own`, called.
pub(super) unsafe fn i4dfa393e53db23df(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (cx.fp as u64 + 2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64 + 2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64 + 2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64 + 2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = iee7091dca8a6c27d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `wave_source_write`'s chunk of every lane.
pub(super) unsafe fn i4e1147ce9949e40a(cx: Cx) {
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
	i9df1c8df7a1eec44(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `unheld_one`, called.
pub(super) unsafe fn i4e517b9e7dc23def(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<4>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v85: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v123: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v132: R<4>;
	let mut v137: R<4>;
	let mut v138: i32;
	let mut v155: R<2>;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = (l64(a0)[first(&v4)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a3)[first(&v4)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a6)[first(&v4)] as u64);
		v31 = eq64(a6, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			v36 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(a1 as u32), a2);
			v38 = ceq_r(v36, R([vdupq_n_u32(0); 2]));
			v39 = and_r(v4, v38);
			v40 = bic_r(v4, v39);
			v41 = any(&v40);
			if v41 {
				v47 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, splat(a1 as u32), a2, splat(a5 as u32));
				v49 = lda_u32(add64(a3, splat64(336u64 as u64)), v40);
				v51 = lda_u32(add64(a3, splat64(332u64 as u64)), v40);
				v53 = clt_r(v49, v51);
				v54 = bic_r(v40, v53);
				v55 = bsl_r(v54, v51, v49);
				(v58, v59, v60, v61, v62, v63) = (v40, splat(0u32 as u32), v55, splat(0u32 as u32), v39, v13);
				'l6: loop {
					'b11: {
						v64 = any(&v58);
						if v64 {
							v70 = clt_r(v59, v60);
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b16: {
									v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v59, v60).0[r], vdupq_n_s32(-1))));
									v77 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v71, a3, v76, splat(0u32 as u32));
									v79 = eq64(v77, v47);
									v80 = and_r(v71, v79);
									v81 = any(&v80);
									if v81 {
										v85 = lda_u64(add64(a3, splat64(600u64 as u64)), v80);
										v91 = lda_u32(add64(a3, add64(v85, cat_w(mul_r(splat(4u32 as u32), v76), R([vdupq_n_u32(0); 2])))), v80);
										v93 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v91.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v94 = and_r(v80, v93);
										v95 = bsl_r(v94, splat(0u32 as u32), v61);
										v96 = orr_r(v62, v94);
										v97 = bic_r(v80, v63);
										v98 = bic_r(v97, v96);
										v99 = orr_r(v63, v98);
										(v102, v103, v104) = (v99, v96, v95);
										break 'b16;
									} else {
										(v102, v103, v104) = (v63, v62, v61);
										break 'b16;
									}
								}
								v105 = bic_r(v71, v102);
								v106 = bic_r(v105, v103);
								v108 = lt64s(v77, v47);
								v109 = and_r(v106, v108);
								v110 = bic_r(v106, v108);
								v112 = bsl_r(v109, add_r(v76, splat(1u32 as u32)), v59);
								v113 = bsl_r(v110, v76, v60);
								(v58, v59, v60, v61, v62, v63) = (v106, v112, v113, v104, v103, v102);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v66 = bic_r(v40, v62);
					v67 = any(&v66);
					if v67 {
						'b20: {
							v116 = ne64(a6, splat64(0u64 as u64));
							v117 = and_r(v66, v116);
							v118 = any(&v117);
							if v118 {
								(v125, v126) = (v117, splat(0u32 as u32));
								'l19: loop {
									'b25: {
										v127 = any(&v125);
										if v127 {
											v143 = clt_r(v126, splat(a4 as u32));
											v144 = and_r(v125, v143);
											v145 = any(&v144);
											if v145 {
												v148 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v144, a0, splat(a1 as u32), a2, v126);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v144, a6, a7, v126, v148);
												v150 = bic_r(v144, v62);
												v151 = any(&v150);
												if v151 {
													v155 = bsl_r(v150, add_r(v126, splat(1u32 as u32)), v126);
													(v125, v126) = (v150, v155);
													continue 'l19;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
									v129 = bic_r(v117, v62);
									v130 = ((-1i64 as i32) as u32);
									v132 = lda_u64(add64(a6, splat64(600u64 as u64)), v129);
									v137 = add64(a6, add64(v132, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2]))));
									v138 = (v130 as i32);
									sta_u32(v137, v129, splat(v138 as u32));
									i148855b411981120(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v129, a6, a7, splat(v138 as u32));
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v123 = bsl_r(v66, splat(1u32 as u32), v61);
						v45 = v123;
						break 'b5;
					} else {
						v45 = v61;
						break 'b5;
					}
				}
			} else {
				v45 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v43 = i5ca72b7f02d11f16(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v20, a1, a2, v24, a4, a5, v29, a7);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `enc_forms`, called.
pub(super) unsafe fn i4e7329df8b97e8e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i82514647f182f191(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, v15, a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `merge_enckeys_items_inner`, called.
pub(super) unsafe fn i4e9430d055c2db50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ie8a119887bc05d0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_place`'s chunk of every lane.
pub(super) unsafe fn i4ebc5bea540e9486(cx: Cx) {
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
	idacd2d722e2931d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_hole`, called.
pub(super) unsafe fn i4ed3cb8df0583ca6(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words2(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
						continue 'l3;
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

/// `clif_col_at`, called.
pub(super) unsafe fn i4f36fb543f578f54(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: u64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `wv_xoutputs`, called.
pub(super) unsafe fn i4f409e10c176f9eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v139: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = fla(cx.fp as u64 + 10496, 4);
		{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v39 = ceq_r(v36, splat(2u32 as u32));
		v40 = v39;
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v40);
		v43 = any(&v41);
		if v43 {
			v45 = fla(cx.fp as u64 + 10240, 4);
			v46 = i4d9ad8aa0fbaf9af(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v41, splat64(a0 as u64), a2, v45, v37);
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v50 = bsl_r(v42, splat(4294967295u32 as u32), v49);
		v52 = cne_r(v50, splat(4294967295u32 as u32));
		v53 = and_r(v5, v52);
		v54 = any(&v53);
		if v54 {
			v56 = ida08b93626bb6148(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a2, v50, a3, a4);
			(v59, v60) = (v53, v56);
			break 'b6;
		} else {
			(v59, v60) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v61 = bic_r(v5, v59);
		v62 = any(&v61);
		if v62 {
			'b12: {
				v66 = orr_r(ceq_r(v36, splat(1u32 as u32)), v39);
				v67 = and_r(v61, v66);
				v68 = any(&v67);
				if v68 {
					v73 = i445a68fa3d322ffd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a2, false, a3, a4);
					v74 = bsl_r(v67, v73, v60);
					v75 = orr_r(v59, v67);
					(v78, v79) = (v75, v74);
					break 'b12;
				} else {
					(v78, v79) = (v59, v60);
					break 'b12;
				}
			}
			v80 = bic_r(v61, v78);
			v81 = any(&v80);
			if v81 {
				'b17: {
					v84 = ceq_r(v36, splat(7u32 as u32));
					v85 = and_r(v80, v84);
					v86 = bic_r(v80, v84);
					v87 = any(&v85);
					if v87 {
						v90 = fla(cx.fp as u64 + 10240, 4);
						v91 = ia553bef6a890cbae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v85, a0, a1, a2);
						v92 = v91;
						v93 = bic_r(v85, v92);
						{ let i = words2(iota(0)); stj_u32(v85, bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v98 = any(&v86);
					if v98 {
						'b23: {
							v100 = ceq_r(v36, splat(4u32 as u32));
							v101 = v100;
							v102 = and_r(v86, v101);
							v103 = any(&v102);
							if v103 {
								v115 = add_r(a2, splat(12u32 as u32));
								v118 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v102, v115), 1);
								v122 = bsl_r(v102, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v100);
								v125 = v122;
								break 'b23;
							} else {
								v125 = v100;
								break 'b23;
							}
						}
						'b31: {
							v126 = v125;
							v127 = and_r(v86, v126);
							v128 = bic_r(v86, v126);
							v129 = any(&v127);
							if v129 {
								'b32: {
									v131 = fla(cx.fp as u64 + 10240, 4);
									v132 = i898441f2fe30f7e3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a0, a2, 0u32);
									v133 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
									v134 = v133;
									v135 = and_r(v127, v134);
									v136 = any(&v135);
									if v136 {
										v141 = i898441f2fe30f7e3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v135, a0, a2, 1u32);
										v143 = bsl_r(v135, ceq_r(v141, R([vdupq_n_u32(0); 2])), v133);
										v146 = v143;
										break 'b32;
									} else {
										v146 = v133;
										break 'b32;
									}
								}
								v147 = v146;
								v148 = bic_r(v127, v147);
								{ let i = words2(iota(0)); stj_u32(v127, bsl_r(v148, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v139 = any(&v128);
						if v139 {
							'b37: {
								v154 = orr_r(ceq_r(v36, splat(3u32 as u32)), v100);
								v155 = and_r(v128, v154);
								v156 = bic_r(v128, v154);
								v157 = any(&v155);
								if v157 {
									v160 = fla(cx.fp as u64 + 10240, 4);
									v161 = i160699f8debed082(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, a2, true, 0u64, 0u32);
									v162 = cgt_r(v161, splat(0u32 as u32));
									v163 = add_r(a2, splat(12u32 as u32));
									v166 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v155, v163), 1);
									v170 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v173 = cne_r(and_r(v162, splat(1)), v170);
									v174 = bic_r(v155, v173);
									{ let i = words2(iota(0)); stj_u32(v155, bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v179 = any(&v156);
							if v179 {
								v181 = fla(cx.fp as u64 + 10240, 4);
								v182 = add_r(a2, splat(12u32 as u32));
								v185 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v156, v182), 1);
								v186 = and_r(v185, splat(255u32 as u32));
								v188 = i2fa66f30d4d9f0ec(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(32u32 as u32)));
								v190 = i2fa66f30d4d9f0ec(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(48u32 as u32)));
								v191 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, v186, v188, v190);
								v192 = v191;
								v193 = bic_r(v156, v192);
								{ let i = words2(iota(0)); stj_u32(v156, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v106 = fla(cx.fp as u64 + 10240, 4);
					v107 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
					v108 = ceq_r(v107, splat(1u32 as u32));
					v111 = and_r(v108, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
					v112 = and_r(v80, v111);
					v113 = any(&v112);
					if v113 {
						icb3dd2494a239100(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v112, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
				v202 = bsl_r(v80, v201, v79);
				v71 = v202;
				break 'b11;
			} else {
				v71 = v79;
				break 'b11;
			}
		} else {
			v71 = v60;
			break 'b11;
		}
	}
	return v71;
}

/// `cache_commit_commit`'s chunk of every lane.
pub(super) unsafe fn i4f5019750915821e(cx: Cx) {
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
	i2814baf44675be8e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `i128_min`, called.
pub(super) unsafe fn i4f6132819c91a982(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a1, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a1, v15);
	v17 = lda_u64(a0, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v4, v23);
	v31 = lda_u64(v6, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `consolidate_digests_items_n`, called.
pub(super) unsafe fn i4f6a4ace0f374dd5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v22);
			v34 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v38);
		v40 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v51 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
			v57 = bsl_r(v47, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v53, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v60;
}

