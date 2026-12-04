//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf91583f8af6f884(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v61: bool;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v80: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: bool;
	let mut v92: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u32;
	let mut v110: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v119: bool;
	let mut v144: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v130: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = 0u32;
		v19 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v23 = (((a0.wrapping_add(((v19.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 0u32);
		if v24 {
			v29 = (((a0.wrapping_add(((v19.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 > 0u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((!v33)) {
			v39 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v2, 0u32, v13, v14, v14, v14, v13, v7, v14, false);
					'l9: loop {
						'b13: {
							v52 = 1200u32.wrapping_add(16u32.wrapping_mul(v42));
							v56 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v57 = (v56 == 0u32);
							if v57 {
								v80 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v82 = if any(&v41) { ((v80 > 0u32)) } else { v57 };
								v85 = v82;
								break 'b13;
							} else {
								v85 = v57;
								break 'b13;
							}
						}
						'b16: {
							v86 = if any(&v41) { v85 } else { v43 };
							if ((!v86)) {
								(v67, v68, v69, v70, v71, v72, v73) = (v48, v44, v45, v46, v47, v49, v50);
								break 'b16;
							} else {
								v92 = (((base_on(&v41, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v97 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v101 = (((base_on(&v41, (a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = if any(&v41) { v101 } else { v44 };
								v105 = (((base_on(&v41, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v110 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v105)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v114 = (((base_on(&v41, (a0.wrapping_add(((v110.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v115 = if any(&v41) { v114 } else { v45 };
								if ((v102 != v115)) {
									(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
									break 'b16;
								} else {
									v119 = any(&v41);
									if v119 {
										v123 = a0.wrapping_add(((v52.wrapping_add(8u32) as u64)));
										v124 = (((v123 as u64)) as *const u32).read_unaligned();
										v125 = if any(&v41) { v124 } else { v46 };
										if ((((v125 & 2u32)) != 0u32)) {
											v130 = if any(&v41) { false } else { v47 };
											v131 = orr_r(v48, v41);
											(v67, v68, v69, v70, v71, v72, v73) = (v131, v102, v115, v125, v130, v49, v50);
											break 'b16;
										} else {
											if v119 {
												v134 = (((v123 as u64)) as *const u32).read_unaligned();
												v135 = if any(&v41) { v134 } else { v49 };
												if ((((v135 & 1u32)) != 0u32)) {
													v140 = if any(&v41) { true } else { v50 };
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v140);
													break 'b16;
												} else {
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v50);
													break 'b16;
												}
											} else {
												(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v49, v50);
												break 'b16;
											}
										}
									} else {
										(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
										break 'b16;
									}
								}
							}
						}
						v74 = bic_r(v41, v67);
						v75 = any(&v74);
						if v75 {
							v144 = if any(&v74) { v42.wrapping_add(1u32) } else { v42 };
							if v75 {
								if ((v144 < a1)) {
									(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v74, v144, v86, v68, v69, v70, v71, v67, v72, v73);
									continue 'l9;
								} else {
									(v59, v60, v61) = (v67, v73, v71);
									break 'b10;
								}
							} else {
								(v59, v60, v61) = (v67, v73, v71);
								break 'b10;
							}
						} else {
							(v59, v60, v61) = (v67, v73, v71);
							break 'b10;
						}
					}
				} else {
					(v59, v60, v61) = (v7, false, v13);
					break 'b10;
				}
			}
			v62 = bic_r(v2, v59);
			v63 = if any(&v62) { v60 } else { v61 };
			v39 = v63;
			break 'b6;
		}
	}
	return v39;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfed4ae6a3021454(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(v29, v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, cat_w(v29, R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v29, splat(1u32 as u32)), v29);
								(v28, v29, v30, v31) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = iaea6d20af65c16a7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0102915d8f5967f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i3fdf941756b9c260(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0639914a765b180(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: i64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(176u64 as u64));
				v19 = lda_u64(v18, v2);
				v21 = eq64(v19, splat64(0u64 as u64));
				v22 = and_r(v2, v21);
				v23 = bic_r(v2, v21);
				if ((a1 == 0u32)) {
					v31 = lda_u64(add64(a0, splat64(264u64 as u64)), v22);
					v36 = v31;
					break 'b6;
				} else {
					v34 = lda_u64(add64(a0, splat64(272u64 as u64)), v22);
					v36 = v34;
					break 'b6;
				}
			}
			v37 = any(&v23);
			if v37 {
				v39 = lda_u64(v18, v23);
				v41 = lda_u32(add64(a0, splat64(296u64 as u64)), v23);
				v43 = lda_u64(add64(a0, splat64(288u64 as u64)), v23);
				v45 = (4u32.wrapping_mul(a1) as u64);
				v49 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v23, v39, v41, and_r((lo::<1, 2>(shr64(v43, (v45 as u32) % 64))), splat(15u32 as u32)));
				v50 = bsl_w(v23, v49, v36);
				v28 = v50;
				break 'b5;
			} else {
				v28 = v36;
				break 'b5;
			}
		} else {
			v26 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1);
			v28 = splat64(v26 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie080049b13d5c797(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 25088, 104);
		v40 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v40);
		v42 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
		v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v3);
		v47 = fla(cx.fp as u64 + 28416, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v3, v49);
		v51 = (l64(v9)[first(&v3)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v3, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
			break 'b6;
		} else {
			i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
	v68 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v3);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v3, v72);
	v74 = fla(cx.fp as u64 + 25188, 104);
	v75 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v76 = fla(cx.fp as u64 + 25176, 104);
	v77 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(v75, v77), splat(0u32 as u32));
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie094f5493c6b5387(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a1)[first(&v2)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v2)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v40 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
			v47 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v48 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v47, splat(a4 as u32));
			v50 = add64(a0, cat_w(v48, R([vdupq_n_u32(0); 1])));
			v51 = lda_u32(v50, v2);
			v52 = ceq_r(v51, splat(6u32 as u32));
			v56 = ceq_r(orr_r(v52, ceq_r(v51, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
			v57 = and_r(v2, v56);
			v58 = bic_r(v2, v57);
			v59 = any(&v58);
			if v59 {
				v65 = lda_u32(v50, v58);
				v67 = ceq_r(v65, splat(8u32 as u32));
				v68 = and_r(v58, v67);
				v69 = bsl_r(v68, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v70 = orr_r(v57, v68);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = i4e45d9e1fabf1809(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v71, a0, v47);
						v77 = ceq_r(v75, splat(0u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v84 = lda_u32(add64(a0, splat64(488u64 as u64)), v78);
							v89 = lda_u32(add64(a0, cat_w(add_r(v84, mul_r(splat(4u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v78);
							v93 = lda_u32(add64(a0, cat_w(add_r(v89, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v78);
							v96 = v93;
							break 'b10;
						} else {
							v96 = splat(v12 as u32);
							break 'b10;
						}
					}
					'b15: {
						v97 = any(&v79);
						if v97 {
							'b16: {
								v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v79);
								v103 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, a1, v102);
								v104 = bsl_r(v79, v103, splat(4294967295u32 as u32));
								v105 = ceq_r(v104, splat(4294967295u32 as u32));
								v106 = v105;
								v107 = bic_r(v79, v106);
								v108 = any(&v107);
								if v108 {
									v124 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
									v126 = bsl_r(v107, ceq_r(v124, splat(4294967295u32 as u32)), v105);
									v129 = v126;
									break 'b16;
								} else {
									v129 = v105;
									break 'b16;
								}
							}
							v130 = v129;
							v131 = and_r(v79, v130);
							v132 = bsl_r(v131, splat(4294967293u32 as u32), v69);
							v133 = orr_r(v70, v131);
							v134 = bic_r(v79, v133);
							v135 = any(&v134);
							if v135 {
								v143 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v134);
								v144 = bsl_r(v134, v143, v96);
								(v111, v112, v113, v114) = (v133, v144, v132, v104);
								break 'b15;
							} else {
								(v111, v112, v113, v114) = (v133, v96, v132, v104);
								break 'b15;
							}
						} else {
							(v111, v112, v113, v114) = (v70, v96, v69, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v115 = bic_r(v71, v111);
					v116 = any(&v115);
					if v116 {
						v147 = ceq_r(v112, splat(4294967295u32 as u32));
						v148 = v147;
						v149 = bic_r(v115, v148);
						v153 = orr_r(v147, cne_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v154 = and_r(v115, v153);
						v155 = bsl_r(v154, splat(4294967295u32 as u32), v113);
						v156 = orr_r(v111, v154);
						v157 = bic_r(v115, v156);
						v158 = any(&v157);
						if v158 {
							'b25: {
								v161 = cne_r(v114, splat(4294967295u32 as u32));
								v162 = v161;
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									v170 = lda_u32(add64(a0, cat_w(add_r(v48, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v163);
									v173 = bsl_r(v163, cne_r(and_r(v170, splat(16777216u32 as u32)), splat(0u32 as u32)), v161);
									v176 = v173;
									break 'b25;
								} else {
									v176 = v161;
									break 'b25;
								}
							}
							'b30: {
								v177 = v176;
								v178 = and_r(v157, v177);
								v179 = any(&v178);
								if v179 {
									'b31: {
										v187 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v178);
										v189 = ceq_r(v187, splat(4294967295u32 as u32));
										v190 = bic_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v205 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v187), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v190);
											v206 = bsl_r(v190, v205, splat(4294967295u32 as u32));
											v209 = v206;
											break 'b31;
										} else {
											v209 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v210 = ceq_r(v209, splat(4294967295u32 as u32));
									v211 = v210;
									v212 = bic_r(v178, v211);
									v216 = orr_r(v210, cne_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v217 = and_r(v178, v216);
									v218 = bsl_r(v217, splat(4294967292u32 as u32), v155);
									v219 = orr_r(v156, v217);
									(v194, v195) = (v219, v218);
									break 'b30;
								} else {
									(v194, v195) = (v156, v155);
									break 'b30;
								}
							}
							v196 = bic_r(v157, v194);
							v197 = any(&v196);
							if v197 {
								v222 = bsl_r(v196, and_r(v112, splat(7)), v195);
								v63 = v222;
								break 'b5;
							} else {
								v63 = v195;
								break 'b5;
							}
						} else {
							v63 = v155;
							break 'b5;
						}
					} else {
						v63 = v113;
						break 'b5;
					}
				} else {
					v63 = v69;
					break 'b5;
				}
			} else {
				v63 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v61 = if833a8fff13ccf5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, v27, v32, a3, a4, a5);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0cd59789760e412(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i93658492b2ad8bad(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ia34afea61e1b6d10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0e83f48a0d882c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
					i9923a1faa3316064(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v130, v131);
					v133 = fla(cx.fp as u64 + 49664, 168);
					cpyb((cx.fp as u64 + 25344), (cx.fp as u64 + 49664), &v125, 168);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 25344), &v125, 168);
					v136 = fla(cx.fp as u64 + 30720, 16);
					v138 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 37120, 16);
					zrob((cx.fp as u64 + 37120), &v125, 16);
					{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 37128, 16);
					v145 = lda_u32(add64(v139, splat64(40u64 as u64)), v125);
					{ let i = words1(iota(0)); stj_u32(v125, v145, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v147 = fla(cx.fp as u64 + 37888, 16);
					cpyb((cx.fp as u64 + 37888), (cx.fp as u64 + 37120), &v125, 16);
					v149 = fla(cx.fp as u64 + 31232, 16);
					cpyb((cx.fp as u64 + 31232), (cx.fp as u64 + 37888), &v125, 16);
					cpyb((cx.fp as u64 + 30720), (cx.fp as u64 + 31232), &v125, 16);
					v152 = fla(cx.fp as u64 + 31744, 56);
					v153 = fla(cx.fp as u64 + 33536, 56);
					v154 = (l64(v128)[first(&v125)] as u64);
					v156 = eq64(v128, splat64(v154 as u64));
					v157 = bic_r(v125, v156);
					v158 = any(&v157);
					if v158 {
						i4ace49fdfad6ad6a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v128, v96);
						v162 = fla(cx.fp as u64 + 40448, 56);
						cpyb((cx.fp as u64 + 33536), (cx.fp as u64 + 40448), &v125, 56);
						break 'b12;
					} else {
						icc51a8471759097c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v154, v96);
						v166 = fla(cx.fp as u64 + 40448, 56);
						cpyb((cx.fp as u64 + 33536), (cx.fp as u64 + 40448), &v125, 56);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 31744), (cx.fp as u64 + 33536), &v125, 56);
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
		i90db715a9e80dc11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie10a5f90782a1483(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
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
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v120, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v120, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v120, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v120, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v209 as u64); 16], &v120, 352);
						break 'b18;
					}
				}
				ifbb8ffbd6426565b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v155, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i38ff55b09672cf7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie119040a2e005e83(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: u32;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i8959e1e072dcf390(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie13c8f74e202566a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie166de4048df0109(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v366: R<2>;
	let mut v340: u32;
	let mut v345: u32;
	let mut v347: u64;
	let mut v351: u32;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: u32;
	let mut v368: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v51 = 0u64;
		v56 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v96 = (cx.fp as u64 + 71168);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v99);
			v107 = v11.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v12.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v14.wrapping_add(v116);
			v118 = v15.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v42.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 208);
				v166 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v9, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v9, 208);
				v171 = fla(cx.fp as u64 + 42496, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v173);
				v175 = fla(cx.fp as u64 + 29388, 208);
				v176 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v177 = fla(cx.fp as u64 + 44544, 64);
				v179 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v180 = bic_r(v9, v179);
				v181 = any(&v180);
				if v181 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v174 as u64), v176);
					v184 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v174, v176);
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v9, 64);
				v192 = (((v172 as u64)) as *const u32).read_unaligned();
				v193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v192);
				v194 = fla(cx.fp as u64 + 46848, 104);
				v196 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v196);
				v198 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v9, 64);
				v200 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v203 = fla(cx.fp as u64 + 50176, 104);
				v205 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v206 = bic_r(v9, v205);
				v207 = (l64(v165)[first(&v9)] as u64);
				v209 = eq64(v165, splat64(v207 as u64));
				v210 = bic_r(v9, v209);
				v211 = orr_r(v206, v210);
				v212 = any(&v211);
				if v212 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v197 as u64), v165, v202);
					v215 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v197, v207, v202);
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				}
			}
			cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v9, 104);
			v223 = fla(cx.fp as u64 + 54272, 208);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 29184), &v9, 208);
			v225 = fla(cx.fp as u64 + 60928, 64);
			cpyb((cx.fp as u64 + 60928), (cx.fp as u64 + 42496), &v9, 64);
			v227 = fla(cx.fp as u64 + 62976, 104);
			cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 46848), &v9, 104);
			v229 = fla(cx.fp as u64 + 70656, 64);
			cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 60928), &v9, 64);
			v231 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v233 = lda_u32(add64(v231, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v235, v236, v237, v238, v239, v240) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v243 = add_r(splat(v119.wrapping_mul(64u32).wrapping_add(v235) as u32), v91);
					v245 = clt_r(add_r(splat(v235 as u32), v91), splat(64u32 as u32));
					v248 = and_r(v245, clt_r(v243, v233));
					v249 = any(&v248);
					if v249 {
						v251 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v252 = fla(cx.fp as u64 + 60964, 64);
						v253 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v254 = mul_r(splat(4u32 as u32), v243);
						v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 1]))), v248);
						v259 = ib7f8c8bad6f92f90(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v248, v223, v258);
						v260 = bsl_w(v248, v259, splat64(0u64 as u64));
						v261 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v262 = fla(cx.fp as u64 + 60968, 64);
						v263 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v267 = lda_u32(add64(v261, cat_w(add_r(v263, v254), R([vdupq_n_u32(0); 1]))), v248);
						v269 = ceq_r(v267, splat(1u32 as u32));
						v270 = and_r(v248, v269);
						v271 = bic_r(v248, v269);
						v272 = bsl_w(v270, v260, v236);
						v274 = bsl_w(v271, sub64(splat64(0u64 as u64), v260), v272);
						v275 = bsl_w(v248, v274, splat64(0u64 as u64));
						(v278, v279) = (v275, v274);
						break 'b35;
					} else {
						(v278, v279) = (splat64(0u64 as u64), v236);
						break 'b35;
					}
				}
				v280 = fla(cx.fp as u64 + 68864, 16);
				v281 = and_r(v91, splat(15));
				v282 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-4))));
				v283 = v92.checked_div(16u32).unwrap_or(0);
				(v285, v286, v287, v288) = (v278, 1u32, v237, v238);
				'l36: loop {
					v289 = lo::<1, 2>(v285);
					v290 = { let v = words1(v289); let l = words1(splat(v286 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v291 = iota(cx.lid0 % 32);
					v293 = cge_r(v291, splat(v286 as u32));
					v294 = bic_r(v9, v293);
					v296 = bsl_r(v294, v289, bsl_r(v293, v290, v287));
					v298 = lo::<1, 2>(shr64(v285, (32u64 as u32) % 64));
					v299 = { let v = words1(v298); let l = words1(splat(v286 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v301 = bsl_r(v294, v298, bsl_r(v293, v299, v288));
					v303 = shl64(cat_w(v301, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v305 = orr_r(v303, cat_w(v296, R([vdupq_n_u32(0); 1])));
					v307 = cge_r(v281, splat(v286 as u32));
					v309 = bsl_w(v307, add64(v285, v305), v285);
					v310 = v286.wrapping_shl(1u32 as u32);
					if ((v310 < 16u32)) {
						(v285, v286, v287, v288) = (v309, v310, v296, v301);
						continue 'l36;
					} else {
						'b41: {
							v315 = ceq_r(v281, splat(15u32 as u32));
							v316 = any(&v315);
							if v316 {
								v318 = mul_r(splat(2u32 as u32), v282);
								v321 = add64(splat64(v43 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v318); stj_u32(v315, (lo::<1, 2>(v309)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v324 = add_r(v318, splat(1u32 as u32));
								v327 = add64(splat64(v43 as u64), mul64(cat_w(v324, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v324); stj_u32(v315, (lo::<1, 2>(shr64(v309, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v283)) {
								(v336, v337, v338, v339) = (0u32, v239, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v340 = 2u32.wrapping_mul(v336);
									v345 = (((v43.wrapping_add((((v340.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v347 = ((v345 as u64)).wrapping_shl(32u64 as u32);
									v351 = (((v43.wrapping_add((((v340 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v353 = (v347 | ((v351 as u64)));
									v355 = clt_r(splat(v336 as u32), v282);
									v356 = bic_r(v9, v355);
									v358 = bsl_w(v356, splat64(0u64 as u64), bsl_w(v355, splat64(v353 as u64), v337));
									v359 = add64(v338, v358);
									v360 = v339.wrapping_add(v353);
									v361 = v336.wrapping_add(1u32);
									if ((v361 < v283)) {
										(v336, v337, v338, v339) = (v361, v358, v359, v360);
										continue 'l44;
									} else {
										(v364, v365, v366) = (v359, v360, v358);
										break 'b45;
									}
								}
							} else {
								(v364, v365, v366) = (splat64(0u64 as u64), 0u64, v239);
								break 'b45;
							}
						}
						'b50: {
							v368 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v364, v309), v278), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v372 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v365 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v374 = fla(cx.fp as u64 + 73728, 16);
							cpyb((cx.fp as u64 + 73728), (cx.fp as u64 + 73216), &v9, 16);
							v376 = fla(cx.fp as u64 + 69376, 16);
							cpyb((cx.fp as u64 + 69376), (cx.fp as u64 + 73728), &v9, 16);
							cpyb((cx.fp as u64 + 68864), (cx.fp as u64 + 69376), &v9, 16);
							if v249 {
								v384 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v385 = fla(cx.fp as u64 + 62984, 104);
								v386 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v390 = add64(v384, cat_w(add_r(v386, mul_r(splat(8u32 as u32), v243)), R([vdupq_n_u32(0); 1])));
								v391 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v390, v248, add64(splat64(v240 as u64), v391));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v396 = fla(cx.fp as u64 + 68872, 16);
						v397 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v398 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v399 = v240.wrapping_add(v398);
						v400 = v235.wrapping_add(v92);
						if ((v400 < 64u32)) {
							(v235, v236, v237, v238, v239, v240) = (v400, v279, v296, v301, v366, v399);
							continue 'l32;
						} else {
							if v122 {
								v405 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v406 = fla(cx.fp as u64 + 62988, 104);
								v407 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v405, cat_w(add_r(v407, splat(8u32.wrapping_mul(v119) as u32)), R([vdupq_n_u32(0); 1]))), v121, splat64(v399 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie171842a2894629b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i6ec6ab8d2c23bef6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ie0102915d8f5967f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1e85a8cc3881d88(cx: Cx) {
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
	ic188ccef55593d04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

