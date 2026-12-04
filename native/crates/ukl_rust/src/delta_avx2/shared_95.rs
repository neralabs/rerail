//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd12232f450f193(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i38b8a43c2a4b499b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd74fa30b3f16fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i754cb4f9a95f98c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		} else {
			i18ee190b023909d2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v27 = fla(cx.fp as u64 + 817, 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 816, 56);
		v33 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i7e187cfbb64fca3d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 818, 56);
	v48 = if3a815ffd60d91b6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd7974c4a6defc4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v79: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v81: u32;
	let mut v87: R<1>;
	let mut v89: u64;
	let mut v90: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: u32;
	let mut v123: R<1>;
	let mut v130: R<1>;
	'b5: {
		v2 = k;
		v21 = (l64(a0)[first(&v2)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = fla(cx.fp as u64 + 8192, 352);
				v33 = add64(a1, splat64(4u64 as u64));
				v34 = lda_u32(v33, v2);
				v35 = fla(cx.fp as u64 + 19456, 352);
				v36 = any(&v24);
				if v36 {
					iba0d62aab31416f9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v34, a2, a4);
					v43 = fla(cx.fp as u64 + 61440, 352);
					cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
					break 'b6;
				} else {
					icc5e465b57c84824(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v21, v34, a2, a4);
					v47 = fla(cx.fp as u64 + 61440, 352);
					cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
			v51 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v32);
			(v53, v54, v55) = (v2, v51, splat(0u32 as u32));
			'l7: loop {
				v56 = any(&v53);
				if v56 {
					v59 = cne_r(v54, splat(4294967295u32 as u32));
					v60 = and_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						'b16: {
							v64 = i3fce0e8ef5a1e4c2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, a0, a1, v54);
							v66 = ceq_r(v64, R([vdupq_n_u32(0); 1]));
							v67 = and_r(v60, v66);
							v68 = bic_r(v60, v67);
							v69 = any(&v68);
							if v69 {
								'b19: {
									if ((a6 != 0u64)) {
										'b24: {
											if v69 {
												if ((0u32 < a3)) {
													v81 = 0u32;
													'l27: loop {
														v82 = add_r(a7, v55);
														v83 = lda_u32(v33, v68);
														v84 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, v83, v54, splat(v81 as u32));
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, splat64(a6 as u64), v82, splat(v81 as u32), v84);
														if v69 {
															v103 = v81.wrapping_add(1u32);
															if v69 {
																if ((v103 < a3)) {
																	v81 = v103;
																	continue 'l27;
																} else {
																	break 'b24;
																}
															} else {
																break 'b24;
															}
														} else {
															break 'b24;
														}
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
										v87 = add_r(a7, v55);
										v89 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v90 = mul_r(splat(4u32 as u32), v87);
										{ let i = words1(v90); stj_u32(v68, a5, |j| ((0u64.wrapping_add((v89 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v68, splat64(a6 as u64), v87, a5);
										break 'b19;
									} else {
										break 'b19;
									}
								}
								'b28: {
									v79 = (a8 != 0u64);
									if v79 {
										v113 = bsl_r(v68, ceq_r(a5, splat(a10 as u32)), splat(if v79 { u32::MAX } else { 0 }));
										v116 = v113;
										break 'b28;
									} else {
										v116 = splat(if v79 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								'b35: {
									v117 = v116;
									v118 = and_r(v68, v117);
									v119 = any(&v118);
									if v119 {
										v123 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v55)));
										{ let i = words1(v123); stj_u64(v118, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b35;
									} else {
										break 'b35;
									}
								}
								v130 = bsl_r(v68, add_r(v55, splat(1u32 as u32)), v55);
								v75 = v130;
								break 'b16;
							} else {
								v75 = v55;
								break 'b16;
							}
						}
						if v61 {
							v132 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, v32);
							v133 = bsl_r(v60, v132, v54);
							(v53, v54, v55) = (v60, v133, v75);
							continue 'l7;
						} else {
							v40 = v75;
							break 'b5;
						}
					} else {
						v40 = v55;
						break 'b5;
					}
				} else {
					v40 = v55;
					break 'b5;
				}
			}
		} else {
			v38 = i190d02292651c224(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, a3, a4, a5, a6, a7, a8, a9, a10);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebec16ce13109433(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<2>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla(cx.fp as u64 + 6912, 280);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla(cx.fp as u64 + 16128, 240);
		v25 = (l64(a0)[first(&v4)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			ifb6373f6ffae4f85(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
			v37 = fla(cx.fp as u64 + 50176, 240);
			cpy(at((cx.fp as u64 + 16128), iota(0), 240), at((cx.fp as u64 + 50176), iota(0), 240), &v4, 240);
			break 'b3;
		} else {
			id852a85fa59428d3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v25, v29);
			v41 = (cx.fp as u64 + 50176);
			cpy(at((cx.fp as u64 + 16128), iota(0), 240), [(v41 as u64); 8], &v4, 240);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64 + 16128), iota(0), 240), &v4, 240);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v46)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6916, 280);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v51)), |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 6920, 280);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v56)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 6924, 280);
	{ let i = words1(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v61 = fla(cx.fp as u64 + 6928, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v63 = fla(cx.fp as u64 + 6932, 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64 + 6912).wrapping_add((v69 as u64))) as *const u8, iota(0), 280);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 6912).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla(cx.fp as u64 + 24064, 280);
		cpy(at((cx.fp as u64 + 24064), iota(0), 280), at((cx.fp as u64 + 6912), iota(0), 280), &v4, 280);
		return ;
	}
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec286e9547e74b6a(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v9: R<1>;
	let mut v21: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	v9 = k;
	v21 = 0u64;
	v26 = fla(cx.fp as u64 + 3072, 248);
	cpy(at((cx.fp as u64 + 3072), iota(0), 248), l64(a0), &v9, 88);
	v28 = fla(cx.fp as u64 + 3160, 248);
	v29 = add64(a0, splat64(84u64 as u64));
	v30 = lda_u32(v29, v9);
	v31 = ceq_r(v30, splat(0u32 as u32));
	v32 = v31;
	v33 = bic_r(v9, v32);
	v34 = lda_u64(a0, v33);
	v35 = add64(a0, splat64(8u64 as u64));
	v36 = lda_u64(v35, v33);
	{ let i = words1(iota(0)); stj_u8(v9, and_r(orr_r(v31, eq64(v34, v36)), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v40 = add64(v26, splat64(96u64 as u64));
	v41 = lda_u32(v29, v9);
	v42 = lda_u32(v29, v9);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = bic_r(v9, v44);
	v46 = lda_u64(a0, v45);
	v47 = bsl_w(v45, v46, splat64((0i64 as i64) as u64));
	v48 = fla(cx.fp as u64 + 24064, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24064)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 24068, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24068)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 24072, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24072)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 24076, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24076)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 24080, 64);
	{ let i = words1(iota(0)); stj_u32(v9, v41, |j| (((cx.fp as u64 + 24080)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 24088, 64);
	{ let i = words1(iota(0)); stj_u64(v9, v47, |j| (((cx.fp as u64 + 24088)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v60 = fla(cx.fp as u64 + 24096, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24096)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 24104, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24104)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 24112, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(1u64 as u64), |j| (((cx.fp as u64 + 24112)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 24120, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(0u64 as u64), |j| (((cx.fp as u64 + 24120)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 24064), iota(0), 64), &v9, 64);
	v70 = fla(cx.fp as u64 + 11008, 64);
	cpy(at((cx.fp as u64 + 11008), iota(0), 64), at((cx.fp as u64 + 26112), iota(0), 64), &v9, 64);
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 64), &v9, 64);
	v73 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v74 = v73;
	v75 = and_r(v9, v74);
	v76 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v75, 248);
	v78 = bic_r(v9, v75);
	v79 = any(&v78);
	if v79 {
		'b5: {
			v81 = lda_u32(v29, v78);
			v82 = fla(cx.fp as u64 + 13312, 16);
			v83 = add64(a0, splat64(56u64 as u64));
			v84 = add64(a0, splat64(40u64 as u64));
			v85 = fla(cx.fp as u64 + 13824, 16);
			v86 = (l64(v83)[first(&v78)] as u64);
			v88 = eq64(v83, splat64(v86 as u64));
			v89 = bic_r(v78, v88);
			v90 = (l64(v84)[first(&v78)] as u64);
			v92 = eq64(v84, splat64(v90 as u64));
			v93 = bic_r(v78, v92);
			v94 = orr_r(v89, v93);
			v95 = any(&v94);
			if v95 {
				ic06cd8dc797a4801(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 8], &v78, 16);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v78, 16);
			v107 = lda_u64(v84, v78);
			v109 = sar64(v107, ((63i64 as i64) as u32) % 64);
			v111 = lda_u64(add64(a0, splat64(48u64 as u64)), v78);
			v112 = eq64(v109, v111);
			v113 = fla(cx.fp as u64 + 3304, 248);
			v114 = (!0u64);
			{ let i = words1(iota(0)); stj_u64(v78, splat64(v114 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v116 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words1(iota(0)); stj_u32(v78, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v118 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words1(iota(0)); stj_u64(v78, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v120 = fla(cx.fp as u64 + 13320, 16);
			v121 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v124 = and_r(eq64(v121, splat64((0i64 as i64) as u64)), v112);
			v125 = and_r(v78, v124);
			v126 = any(&v125);
			if v126 {
				v128 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v129 = { let w0 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words1(iota(0)); stj_u32(v125, sub_r(splat(64u32 as u32), (lo::<1, 2>(v129))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v133 = cat_w(v81, R([vdupq_n_u32(0); 1]));
				v134 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v125, add64(shr64(add64(mul64(v133, cat_w(v134, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v141 = lda_u64(v84, v125);
				{ let i = words1(iota(0)); stj_u64(v125, v141, |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v146 = fla(cx.fp as u64 + 3232, 248);
			v147 = lda_u64(v35, v78);
			v148 = v147;
			v149 = lda_u64(a0, v78);
			v151 = sub64(v148, v149);
			v152 = { let w0 = l64(v151); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v152))), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v156 = fla(cx.fp as u64 + 3264, 248);
			v157 = cat_w(v81, R([vdupq_n_u32(0); 1]));
			v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(add64(mul64(v157, cat_w(v158, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v165 = fla(cx.fp as u64 + 3236, 248);
			v166 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v166))), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v170 = fla(cx.fp as u64 + 3272, 248);
			v171 = add64(a0, splat64(80u64 as u64));
			v172 = lda_u32(v171, v78);
			v174 = cgt_r(v172, splat(a1 as u32));
			v175 = and_r(v78, v174);
			v176 = bic_r(v78, v174);
			v177 = any(&v175);
			if v177 {
				v179 = v114.checked_div(4u64).unwrap_or(0);
				v182 = v179;
				break 'b11;
			} else {
				v182 = v21;
				break 'b11;
			}
		}
		'b14: {
			v183 = any(&v176);
			if v183 {
				v185 = lda_u32(v171, v176);
				v186 = cat_w(v185, R([vdupq_n_u32(0); 1]));
				v187 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v193 = bsl_w(v176, add64(shr64(add64(mul64(v186, cat_w(v187, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v182 as u64));
				v196 = v193;
				break 'b14;
			} else {
				v196 = splat64(v182 as u64);
				break 'b14;
			}
		}
		'b17: {
			{ let i = words1(iota(0)); stj_u64(v78, v196, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v198 = fla(cx.fp as u64 + 3280, 248);
			v199 = lda_u32(v171, v78);
			v201 = cgt_r(v199, splat(a1 as u32));
			v202 = and_r(v78, v201);
			v203 = bic_r(v78, v201);
			v204 = any(&v202);
			if v204 {
				v206 = v114.checked_div(4u64).unwrap_or(0);
				v209 = v206;
				break 'b17;
			} else {
				v209 = v21;
				break 'b17;
			}
		}
		'b20: {
			v210 = any(&v203);
			if v210 {
				v212 = lda_u32(v171, v203);
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				v214 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v220 = bsl_w(v203, add64(shr64(add64(mul64(v213, cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v209 as u64));
				v223 = v220;
				break 'b20;
			} else {
				v223 = splat64(v209 as u64);
				break 'b20;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v78, v223, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v227 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
		v228 = fla(cx.fp as u64 + 3240, 248);
		v230 = lda_u64(add64(a0, splat64(16u64 as u64)), v78);
		v231 = v230;
		v232 = lda_u64(a0, v78);
		v234 = sub64(v231, v232);
		v235 = { let w0 = l64(v234); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v235))), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v239 = fla(cx.fp as u64 + 3244, 248);
		v240 = add64(a0, splat64(72u64 as u64));
		v241 = lda_u64(v240, v78);
		v242 = { let w0 = l64(v241); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, add_r(splat(7u32 as u32), sub_r(splat(64u32 as u32), (lo::<1, 2>(v242)))), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v247 = fla(cx.fp as u64 + 3288, 248);
		v248 = lda_u64(v240, v78);
		{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(v248, 6), splat64(2u64 as u64)), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v252 = fla(cx.fp as u64 + 3296, 248);
		v253 = cat_w(v227, R([vdupq_n_u32(0); 1]));
		v254 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v259 = add64(shr64(add64(mul64(v253, cat_w(v254, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v260 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words1(iota(0)); stj_u64(v78, add64(v259, add64(shr64(add64(mul64(v253, cat_w(v260, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v268 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v269 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v270 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v273 = lt64(add64(v269, v270), v268);
		v274 = and_r(v78, v273);
		v275 = bic_r(v78, v273);
		v276 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v277 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v279 = bsl_w(v275, v268, add64(v276, v277));
		v280 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v282 = lt64(v280, v279);
		v283 = and_r(v78, v282);
		v284 = bic_r(v78, v282);
		v285 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v286 = bsl_w(v284, v279, v285);
		v287 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v288 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v291 = lt64(add64(v287, v288), v286);
		v292 = and_r(v78, v291);
		v293 = bic_r(v78, v291);
		v294 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v295 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v297 = bsl_w(v293, v286, add64(v294, v295));
		v298 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words1(iota(0)); stj_u64(v78, v297, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v78, 248);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec341529f74387f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec5277ce88d7f548(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v36: R<1>;
	let mut v50: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v52: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla(cx.fp as u64 + 6400, 352);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla(cx.fp as u64 + 17664, 352);
	id75b24ca3b1c4dff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla(cx.fp as u64 + 59392, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v3, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v3, 352);
	v26 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v64, a0, a1, v29, v48);
									v72 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v74 = bsl_r(v64, eq64(v68, v72), v49);
									v75 = bic_r(v64, v30);
									v76 = any(&v75);
									if v76 {
										v80 = bsl_r(v75, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v75, v80, v74);
										continue 'l7;
									} else {
										v52 = v74;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 1]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v83 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v83)))[last(&v58)] as u32));
								v86 = a3.wrapping_add(4u64);
								v87 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 5u32);
								(((v86 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v87)))[last(&v58)] as u32));
								v90 = a3.wrapping_add(8u64);
								v91 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 6u32);
								(((v90 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v91)))[last(&v58)] as u32));
								v94 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v95 = orr_r(v30, v58);
								(v98, v99) = (v95, v94);
								break 'b17;
							} else {
								(v98, v99) = (v30, v31);
								break 'b17;
							}
						}
						v100 = bic_r(v41, v98);
						v101 = any(&v100);
						if v101 {
							v103 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v100, v18);
							v104 = bsl_r(v100, v103, v29);
							(v28, v29, v30, v31) = (v100, v104, v98, v99);
							continue 'l1;
						} else {
							(v34, v35) = (v98, v99);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec746b8322327b5b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = if65fa978eb363c6a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec7d18c5ecd19462(cx: Cx) {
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
	i6d008857923630d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied165d619c70be1a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v47: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	'b4: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v27 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v26 as u32));
			v28 = (((a2 as u64)) as *const u64).read_unaligned();
			v30 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v28 as u32)) as u32));
			v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v33 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v32 as u32));
			v35 = lda_u64(add64(v30, splat64(328u64 as u64)), v4);
			v36 = lo::<1, 2>(v35);
			(v42, v43, v44) = (v4, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(v43, v36);
						v56 = and_r(v42, v55);
						v57 = any(&v56);
						if v57 {
							v64 = lda_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v56);
							v66 = bsl_r(v56, add_r(v44, v64), v44);
							if v57 {
								v70 = bsl_r(v56, add_r(v43, splat(1u32 as u32)), v43);
								(v42, v43, v44) = (v56, v70, v66);
								continue 'l3;
							} else {
								v47 = v66;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				sta_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 1]))), v4, v47);
				v40 = v36;
				break 'b4;
			}
		} else {
			v38 = i7b64082a9ba37ccc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v40 = splat(v38 as u32);
			break 'b4;
		}
	}
	return v40;
}

/// `ix_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied18469576a30aaf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48, v49) = (v0, v25, splat(v8 as u32), v34);
			'l3: loop {
				v50 = any(&v46);
				if v50 {
					v53 = clt_r(v47, v40);
					v54 = and_r(v46, v53);
					v55 = any(&v54);
					if v55 {
						'b12: {
							v59 = ceq_r(v47, v27);
							v60 = and_r(v54, v59);
							v61 = bic_r(v54, v60);
							v62 = any(&v61);
							if v62 {
								v67 = clt_r(sub_r(v40, v47), a4);
								v68 = and_r(v61, v67);
								v69 = bic_r(v61, v67);
								v70 = bsl_r(v68, v40, v48);
								v72 = bsl_r(v69, add_r(v47, a4), v70);
								(v78, v79, v80) = (v61, v47, v72);
								'l11: loop {
									'b19: {
										v81 = any(&v78);
										if v81 {
											v88 = clt_r(v79, v80);
											v89 = and_r(v78, v88);
											v90 = any(&v89);
											if v90 {
												v94 = R(core::array::from_fn(|r| vshlq_u32(add_r(v79, v80).0[r], vdupq_n_s32(-1))));
												v99 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 1]))), v89);
												v100 = ie57bfc6324bf8498(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v89, a0, v99, v32);
												v101 = v100;
												v102 = and_r(v89, v101);
												v103 = bic_r(v89, v101);
												v105 = bsl_r(v102, add_r(v94, splat(1u32 as u32)), v79);
												v106 = bsl_r(v103, v94, v80);
												(v78, v79, v80) = (v89, v105, v106);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v85 = bsl_r(v61, add_r(v49, sub_r(v79, v47)), v49);
									(v75, v76) = (v72, v85);
									break 'b12;
								}
							} else {
								(v75, v76) = (v48, v49);
								break 'b12;
							}
						}
						if v55 {
							v110 = bsl_r(v54, add_r(v47, a4), v47);
							(v46, v47, v48, v49) = (v54, v110, v75, v76);
							continue 'l3;
						} else {
							v44 = v76;
							break 'b4;
						}
					} else {
						v44 = v49;
						break 'b4;
					}
				} else {
					v44 = v49;
					break 'b4;
				}
			}
		} else {
			v42 = ic9d2bbf0d5f0bbdc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied28dc47791b0763(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v79: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v3)] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla(cx.fp as u64 + 6400, 352);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v37 = fla(cx.fp as u64 + 17664, 352);
				v38 = any(&v21);
				if v38 {
					iba0d62aab31416f9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v36);
					v45 = fla(cx.fp as u64 + 59392, 352);
					cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v3, 352);
					break 'b6;
				} else {
					icc5e465b57c84824(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v18, a1, 0u32, v36);
					v49 = fla(cx.fp as u64 + 59392, 352);
					cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v3, 352);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v3, 352);
			v53 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v34);
			(v55, v56, v57, v58) = (v3, v53, v8, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v59 = any(&v55);
					if v59 {
						v67 = cne_r(v56, splat(4294967295u32 as u32));
						v68 = and_r(v55, v67);
						v69 = any(&v68);
						if v69 {
							(v74, v75, v76) = (v68, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v77 = any(&v74);
									if v77 {
										v90 = and_r(clt_r(v75, splat(4u32 as u32)), v76);
										v91 = and_r(v74, v90);
										v92 = any(&v91);
										if v92 {
											v95 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v91, a0, a1, v56, v75);
											v99 = lda_u64(add64(a2, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v91);
											v101 = bsl_r(v91, eq64(v95, v99), v76);
											v102 = bic_r(v91, v57);
											v103 = any(&v102);
											if v103 {
												v107 = bsl_r(v102, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v102, v107, v101);
												continue 'l13;
											} else {
												v79 = v101;
												break 'b18;
											}
										} else {
											v79 = v76;
											break 'b18;
										}
									} else {
										v79 = v76;
										break 'b18;
									}
								}
								'b23: {
									v80 = bic_r(v68, v57);
									v82 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
									v83 = and_r(v80, v82);
									v84 = bic_r(v80, v83);
									v85 = bic_r(v84, v57);
									v86 = any(&v85);
									if v86 {
										v110 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(4u32 as u32));
										sta_u32(a3, v85, (lo::<1, 2>(v110)));
										v113 = add64(a3, splat64(4u64 as u64));
										v114 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(5u32 as u32));
										sta_u32(v113, v85, (lo::<1, 2>(v114)));
										v117 = add64(a3, splat64(8u64 as u64));
										v118 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, a1, v56, splat(6u32 as u32));
										sta_u32(v117, v85, (lo::<1, 2>(v118)));
										v121 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v58);
										v122 = orr_r(v57, v85);
										(v125, v126) = (v122, v121);
										break 'b23;
									} else {
										(v125, v126) = (v57, v58);
										break 'b23;
									}
								}
								v127 = bic_r(v68, v125);
								v128 = any(&v127);
								if v128 {
									v130 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v127, v34);
									v131 = bsl_r(v127, v130, v56);
									(v55, v56, v57, v58) = (v127, v131, v125, v126);
									continue 'l7;
								} else {
									(v61, v62) = (v125, v126);
									break 'b12;
								}
							}
						} else {
							(v61, v62) = (v57, v58);
							break 'b12;
						}
					} else {
						(v61, v62) = (v57, v58);
						break 'b12;
					}
				}
				v63 = bic_r(v3, v61);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v62);
				v42 = v64;
				break 'b5;
			}
		} else {
			v40 = iec5277ce88d7f548(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, v22, v27);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd46a58f2e87c9f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i46559a50e5440e72(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede1d64caa3529e4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee0b19e8b13f3376(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v167 = i394c25fc4ddf0e05(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i029f00153df5cb67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee30798a87ecade1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee33512e725af3c0(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee99657205eb12ac(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v37: R<1>;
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
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v160: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v271: R<1>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v26 = (l64(a1)[first(&v2)] as u64);
	v28 = eq64(a1, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = any(&v29);
	if v30 {
		v32 = fla(cx.fp as u64 + 256, 472);
		cpy(at((cx.fp as u64 + 256), iota(0), 472), l64(a1), &v2, 472);
		(v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), v6, splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
		'l3: loop {
			v43 = any(&v37);
			if v43 {
				v45 = ld_u32(((cx.fp as u64 + 256)) as *const u8, iota(0), 472);
				v47 = clt_r(v38, v45);
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v52 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v48, splat64(a0 as u64), v32, v38);
					v53 = add64(v32, splat64(16u64 as u64));
					v54 = cat_w(v38, R([vdupq_n_u32(0); 1]));
					v55 = mul64(v54, splat64(4u64 as u64));
					v57 = lda_u32(add64(v53, v55), v48);
					v58 = add_r(v52, splat(0u32 as u32));
					{ let i = words1(v58); stj_u32(v48, v57, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					(v64, v65) = (v48, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v66 = any(&v64);
							if v66 {
								v77 = clt_r(v65, v57);
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v84 = add64(add64(splat64(a0 as u64), cat_w(v52, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
									v87 = add64(v84, cat_w(mul_r(splat(2u32 as u32), v65), R([vdupq_n_u32(0); 1])));
									v88 = add64(v32, splat64(56u64 as u64));
									v90 = add64(v88, mul64(v54, splat64(32u64 as u64)));
									v94 = lda_u32(add64(v90, mul64(cat_w(v65, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v78);
									sta_u16(v87, v78, and_r(v94, splat(0xffff)));
									v97 = bic_r(v78, v39);
									v98 = any(&v97);
									if v98 {
										v102 = bsl_r(v97, add_r(v65, splat(1u32 as u32)), v65);
										(v64, v65) = (v97, v102);
										continue 'l8;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b20: {
							v68 = bic_r(v48, v39);
							v69 = fla(cx.fp as u64 + 260, 472);
							v70 = ld_u32(((cx.fp as u64 + 260)) as *const u8, iota(0), 472);
							v72 = cge_r(v38, v70);
							v73 = and_r(v68, v72);
							v74 = any(&v73);
							if v74 {
								'b21: {
									v107 = lda_u32(add64(add64(v32, splat64(36u64 as u64)), v55), v73);
									v110 = cne_r(and_r(v107, splat(2u32 as u32)), splat(0u32 as u32));
									v111 = and_r(v73, v110);
									v112 = bic_r(v73, v110);
									v113 = any(&v111);
									if v113 {
										v124 = fla(cx.fp as u64 + 476, 472);
										v125 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										v129 = bsl_r(v111, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v125, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), v40);
										v132 = v129;
										break 'b21;
									} else {
										v132 = v40;
										break 'b21;
									}
								}
								v133 = bsl_r(v112, splat(0u32 as u32), v132);
								v136 = cne_r(and_r(v107, splat(4u32 as u32)), splat(0u32 as u32));
								v137 = and_r(v73, v136);
								v138 = bic_r(v73, v136);
								v139 = fla(cx.fp as u64 + 476, 472);
								v140 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
								v142 = bsl_r(v138, splat(0u32 as u32), bsl_r(v137, v140, v41));
								v143 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
								v145 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, mul_r(splat(4u32 as u32), v143), 8u32);
								v147 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, mul_r(splat(8u32 as u32), v133), 8u32);
								v148 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a2, 1u32, v142, 8u32);
								v149 = ceq_r(v145, splat(4294967295u32 as u32));
								v151 = orr_r(v149, ceq_r(v147, splat(4294967295u32 as u32)));
								v154 = orr_r(v151, ceq_r(v148, splat(4294967295u32 as u32)));
								v155 = and_r(v73, v154);
								v156 = orr_r(v39, v155);
								v157 = bic_r(v73, v156);
								v158 = any(&v157);
								if v158 {
									v160 = add_r(v52, splat(4u32 as u32));
									{ let i = words1(v160); stj_u32(v157, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v164 = add_r(v52, splat(40u32 as u32));
									v165 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, v164, v145, v165, 4u32);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, add_r(v52, splat(56u32 as u32)), v147, v133, 8u32);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v157, a0, add_r(v52, splat(72u32 as u32)), v148, v142, 1u32);
									(v116, v117, v118, v119) = (v157, v156, v133, v142);
									break 'b20;
								} else {
									(v116, v117, v118, v119) = (v6, v156, v133, v142);
									break 'b20;
								}
							} else {
								(v116, v117, v118, v119) = (v6, v39, v40, v41);
								break 'b20;
							}
						}
						'b28: {
							v120 = bic_r(v68, v116);
							v121 = bic_r(v120, v117);
							v122 = any(&v121);
							if v122 {
								'b29: {
									v173 = ceq_r(v57, splat(1u32 as u32));
									v174 = v173;
									v175 = and_r(v121, v174);
									v176 = fla(cx.fp as u64 + 472, 472);
									v177 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 472);
									v178 = add_r(v177, splat(32u32 as u32));
									v181 = ld_u32(base_on(&v175, 0u64.wrapping_add((a0 as u64))), ix_on(v175, v178), 1);
									v183 = and_r(v173, ceq_r(v181, splat(1u32 as u32)));
									v184 = v183;
									v185 = and_r(v121, v184);
									v186 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 472);
									v190 = ld_u16(base_on(&v185, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v185, v186), 1);
									v191 = v190;
									v192 = add64(v32, splat64(56u64 as u64));
									v196 = lda_u32(add64(add64(v192, mul64(v54, splat64(32u64 as u64))), splat64(0u64 as u64)), v185);
									v199 = and_r(v183, ceq_r(v191, v196));
									v200 = and_r(v121, v199);
									v201 = any(&v200);
									if v201 {
										v209 = add_r(v52, splat(4u32 as u32));
										{ let i = words1(v209); stj_u32(v200, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v213 = orr_r(v116, v200);
										v216 = v213;
										break 'b29;
									} else {
										v216 = v116;
										break 'b29;
									}
								}
								v217 = bic_r(v121, v216);
								v218 = bic_r(v217, v117);
								v219 = any(&v218);
								if v219 {
									v221 = fla(cx.fp as u64 + 484, 472);
									v222 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
									v225 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v218, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v222, splat(1u32 as u32))), 8u32);
									v226 = fla(cx.fp as u64 + 476, 472);
									v227 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									v229 = cgt_r(v227, splat(1u32 as u32));
									v230 = and_r(v218, v229);
									v231 = bic_r(v218, v229);
									v232 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
									v234 = bsl_r(v231, splat(1u32 as u32), bsl_r(v230, v232, v42));
									v236 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v218, a2, 1u32, mul_r(splat(8u32 as u32), v234), 8u32);
									v237 = ceq_r(v225, splat(4294967295u32 as u32));
									v240 = orr_r(v237, ceq_r(v236, splat(4294967295u32 as u32)));
									v241 = and_r(v218, v240);
									v242 = orr_r(v117, v241);
									v243 = bic_r(v218, v216);
									v244 = bic_r(v243, v242);
									v245 = any(&v244);
									if v245 {
										v248 = add_r(v52, splat(24u32 as u32));
										v250 = add64(splat64(a0 as u64), cat_w(v248, R([vdupq_n_u32(0); 1])));
										v251 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
										{ let i = words1(v248); stj_u64(v244, cat_w(sub_r(v251, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v255 = add_r(v52, splat(32u32 as u32));
										v256 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 472);
										i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v255, v225, add_r(v256, splat(1u32 as u32)), 4u32);
										v259 = add_r(v52, splat(40u32 as u32));
										v260 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v259, v236, v260, 4u32);
										v262 = add_r(v52, splat(48u32 as u32));
										v263 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										v265 = add_r(v236, mul_r(splat(4u32 as u32), v263));
										v266 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 472);
										i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v244, a0, v262, v265, v266, 4u32);
										(v204, v205) = (v242, v234);
										break 'b28;
									} else {
										(v204, v205) = (v242, v234);
										break 'b28;
									}
								} else {
									(v204, v205) = (v117, v42);
									break 'b28;
								}
							} else {
								(v204, v205) = (v117, v42);
								break 'b28;
							}
						}
						v206 = bic_r(v48, v204);
						v207 = any(&v206);
						if v207 {
							v271 = bsl_r(v206, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39, v40, v41, v42) = (v206, v271, v204, v118, v119, v205);
							continue 'l3;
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
		i0555e2d24e8dd48c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v26, a2);
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb350b00630e423(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: i32;
	let mut v9: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = 0i32;
			v9 = R([vdupq_n_u32(0); 1]);
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i4b87baa63414af86(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v9, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v8);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v8);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieecb602ac9f4e84f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i4f23d66d5d5a5f16(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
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
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = id5d40b1f59d4dba5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef0ac403bdfc1d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0453d77d9ac769(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief137c3967594e58(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 9728, 48);
				cpy(at((cx.fp as u64 + 9728), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla(cx.fp as u64 + 9760, 48);
				v47 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 9764, 48);
				v52 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = ia3a61c4f80751619(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

