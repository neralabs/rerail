//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0d17672b14abccb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_written`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0dae243540107dd(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v39: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v69: R<1>;
	let mut v76: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v78: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	'b4: {
		v6 = k;
		v10 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(192u64 as u64)), v6);
			(v31, v32, v33, v34) = (v6, splat(0u32 as u32), splat(v10 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v42 = lda_u32(add64(v25, splat64(24u64 as u64)), v31);
						v44 = clt_r(v32, v42);
						v45 = and_r(v31, v44);
						v46 = any(&v45);
						if v46 {
							v53 = lda_u32(add64(v25, cat_w(add_r(splat(64u32 as u32), mul_r(v32, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v45);
							v54 = bsl_r(v45, v53, v33);
							v55 = ceq_r(v54, splat(8u32 as u32));
							v57 = orr_r(v55, ceq_r(v54, splat(16u32 as u32)));
							v59 = orr_r(v57, ceq_r(v54, splat(32u32 as u32)));
							v65 = bsl_r(v45, and_r(v34, orr_r(v59, ceq_r(and_r(v54, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v34);
							if v46 {
								v69 = bsl_r(v45, add_r(v32, splat(1u32 as u32)), v32);
								(v31, v32, v33, v34) = (v45, v69, v54, v65);
								continue 'l3;
							} else {
								v37 = v65;
								break 'b9;
							}
						} else {
							v37 = v34;
							break 'b9;
						}
					} else {
						v37 = v34;
						break 'b9;
					}
				}
				v39 = lda_u32(add64(v25, splat64(12u64 as u64)), v6);
				(v72, v73, v74, v75) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v10 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v93 = lda_u32(add64(v25, splat64(24u64 as u64)), v72);
							v95 = clt_r(v73, v93);
							v96 = and_r(v72, v95);
							v97 = any(&v96);
							if v97 {
								'b20: {
									v100 = v74;
									v101 = bic_r(v96, v100);
									v102 = any(&v101);
									if v102 {
										v109 = lda_u32(add64(v25, cat_w(add_r(splat(64u32 as u32), mul_r(v73, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v101);
										v110 = bsl_r(v101, v109, v75);
										v112 = bsl_r(v101, ceq_r(v110, splat(32u32 as u32)), v74);
										(v115, v116) = (v112, v110);
										break 'b20;
									} else {
										(v115, v116) = (v74, v75);
										break 'b20;
									}
								}
								v117 = bsl_r(v96, v115, v74);
								if v97 {
									v120 = bsl_r(v96, add_r(v73, splat(1u32 as u32)), v73);
									(v72, v73, v74, v75) = (v96, v120, v117, v116);
									continue 'l12;
								} else {
									v78 = v117;
									break 'b17;
								}
							} else {
								v78 = v74;
								break 'b17;
							}
						} else {
							v78 = v74;
							break 'b17;
						}
					}
					v80 = and_r(v37, cle_r(v39, splat(3u32 as u32)));
					v84 = and_r(v80, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v78), R([vdupq_n_u32(0); 1])));
					v85 = v84;
					v86 = and_r(v6, v85);
					v88 = lda_u32(add64(v25, splat64(0u64 as u64)), v86);
					v90 = and_r(v84, cle_r(v88, splat(16u32 as u32)));
					v29 = v90;
					break 'b4;
				}
			}
		} else {
			v27 = i306df88aa2c96434(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v29 = splat(if v27 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v29;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0df55ced457a2d8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<2>, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = (cx.fp as u64 + 18688);
	iac605dc8f59d0b75(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 60416);
	{ let f = [(v10 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v8 as u64); 16], &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic117326dc76e2bde(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib3464b11aa854e48(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i1297afc5f2d16d61(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i0ed98e5fa6da1de1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic11bc485631167a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v59: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v82: u32;
	let mut v102: R<1>;
	let mut v109: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 368);
	v24 = fla(cx.fp as u64 + 19968, 368);
	if8d42ebc3be1bcfb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v29 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = i380c9c10a4bbba4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(a7, v33);
													v63 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, a0, v22, v32, v61);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(a7, v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, a5, |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v48, splat64(a6 as u64), v66, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v59 = (a8 != 0u64);
								if v59 {
									v92 = bsl_r(v48, ceq_r(a5, splat(a10 as u32)), splat(if v59 { u32::MAX } else { 0 }));
									v95 = v92;
									break 'b23;
								} else {
									v95 = splat(if v59 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v96 = v95;
								v97 = and_r(v48, v96);
								v98 = any(&v97);
								if v98 {
									v102 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v33)));
									{ let i = words1(v102); stj_u64(v97, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v109 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v109;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v111 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, v23);
						v112 = bsl_r(v40, v111, v32);
						(v31, v32, v33) = (v40, v112, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic137dcba88801c47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i7a2e09e2dbe96703(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14d219e46e267a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v11 = i457086d426c0508e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i457086d426c0508e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic166de5a87a86861(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v2);
			v38 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
			v39 = (words1(v38)[first(&v2)] as u32);
			v40 = i8cb3d91ed6f1428f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 1]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = ifebc1593fd969915(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 1])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 1])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		id0a5e060d08300ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic16cd9344dafdf59(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<2>;
	let mut v282: R<2>;
	let mut v275: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: R<2>;
	let mut v335: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 144896);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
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
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 147968, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 147968), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38144, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 128000, 64);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 41472, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 38168, 104);
				v172 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 38172, 104);
				v174 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 216);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v183 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v182);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 45056, 480);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						} else {
							i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v195, v140);
							v220 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						}
					}
					i307374413c8050a2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					i1d3cd3c319a8c5e3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 60416, 216);
				v229 = any(&v157);
				if v229 {
					i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v236 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 60416)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 67328, 216);
				if v229 {
					i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v247 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 74240, 480);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						} else {
							i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v264, v140);
							v282 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						}
					}
					ib28c7699f84c9d97(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 89600, 216);
				if v229 {
					i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v292 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 89600)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 96512, 480);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				} else {
					i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154, v140);
					v308 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 111872, 480);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					} else {
						i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v321, v140);
						v335 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					}
				}
				ia46af7f5ed467543(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic18e96fb0b877668(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
			v22 = add_r(v21, splat(112u32 as u32));
			v25 = cat_w(and_r(v22, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v28 = lda_u32(add64(a0, cat_w(v22, R([vdupq_n_u32(0); 1]))), v2);
			v32 = lo::<1, 2>(add64(v25, mul64(sx64(v28), splat64((8i64 as i64) as u64))));
			v34 = add_r(v32, mul_r(a2, splat(120u32 as u32)));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1966bf68aac5a23(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1a282d0ff7d7063(cx: Cx) {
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
	ib2f654d6fe3a80b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_below`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d647d3b9caef6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: i64;
	'b3: {
		v1 = k;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v20 = cne_r(a3, splat(4294967295u32 as u32));
		v21 = v20;
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = a0.wrapping_add(208u64);
			v26 = fla(cx.fp as u64 + 10240, 48);
			cpy(at((cx.fp as u64 + 10240), iota(0), 48), [(v25 as u64); 16], &v22, 48);
			v28 = fla(cx.fp as u64 + 10284, 48);
			v29 = ld_u32(((cx.fp as u64 + 10284)) as *const u8, iota(0), 48);
			v30 = ceq_r(v29, splat(4u32 as u32));
			v31 = v30;
			v32 = and_r(v22, v31);
			v33 = fla(cx.fp as u64 + 10276, 48);
			v34 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
			v37 = bsl_r(v22, and_r(v30, ceq_r(v34, splat(1u32 as u32))), v20);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v20;
			break 'b3;
		}
	}
	v41 = v40;
	v42 = and_r(v1, v41);
	v43 = any(&v42);
	if v43 {
		v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32))));
		v51 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v42, v48), 1);
		v52 = sub_r(v51, splat(1u32 as u32));
		v54 = ((v19 as i64)).wrapping_add((1i64 as i64));
		(((a1.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned((words1(v52)[last(&v42)] as u32));
		(((a1.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned(v54);
		return ;
	} else {
		return ;
	}
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d9480fbcbc1417(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v35: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v25, v26, v27, v28, v29, v30) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v19 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v31 = any(&v25);
			if v31 {
				v38 = add_r(a1, splat(8u32 as u32));
				v41 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v25, v38), 1);
				v42 = bsl_r(v25, v41, v27);
				v44 = clt_r(v26, v42);
				v45 = and_r(v25, v44);
				v46 = any(&v45);
				if v46 {
					'b9: {
						v53 = bsl_r(v45, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v26)))), v28);
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v45, v53), 1);
						v58 = ceq_r(v56, splat(3u32 as u32));
						v59 = and_r(v45, v58);
						v60 = bic_r(v45, v58);
						v61 = any(&v59);
						if v61 {
							v64 = ieb013e83b210c614(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, a0, v23, a2, a3, a4, v26);
							v65 = add_r(v53, splat(4u32 as u32));
							v68 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v59, v65), 1);
							v71 = ieb013e83b210c614(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, a0, v23, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v73 = ne64(v64, v71);
							v74 = and_r(v59, v73);
							v75 = bsl_r(v74, splat(if false { u32::MAX } else { 0 }), v29);
							v76 = orr_r(v30, v74);
							(v79, v80) = (v75, v76);
							break 'b9;
						} else {
							(v79, v80) = (v29, v30);
							break 'b9;
						}
					}
					'b14: {
						v81 = any(&v60);
						if v81 {
							'b15: {
								v83 = (words1(v26)[first(&v60)] as u32);
								v84 = i13cd0cc00d10154e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v60, a0, a1, v83);
								v85 = v84;
								v86 = and_r(v60, v85);
								v87 = any(&v86);
								if v87 {
									v95 = ieb013e83b210c614(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v86, a0, v23, a2, a3, a4, v26);
									v96 = (words1(v26)[first(&v86)] as u32);
									v97 = ic8db048662d13819(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v86, a0, a1, v96);
									v99 = bsl_r(v86, ne64(v95, v97), v84);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v84;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v60, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v79);
							v106 = orr_r(v80, v104);
							(v90, v91) = (v106, v105);
							break 'b14;
						} else {
							(v90, v91) = (v80, v79);
							break 'b14;
						}
					}
					v92 = bic_r(v45, v90);
					v93 = any(&v92);
					if v93 {
						v109 = bsl_r(v92, add_r(v26, splat(1u32 as u32)), v26);
						(v25, v26, v27, v28, v29, v30) = (v92, v109, v42, v53, v91, v90);
						continue 'l1;
					} else {
						(v33, v34) = (v90, v91);
						break 'b6;
					}
				} else {
					(v33, v34) = (v30, v29);
					break 'b6;
				}
			} else {
				(v33, v34) = (v30, v29);
				break 'b6;
			}
		}
		v35 = bic_r(v2, v33);
		return bsl_r(v35, splat(if true { u32::MAX } else { 0 }), v34);
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic201e35c29df1ec6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla(cx.fp as u64 + 1792, 8);
		v14 = i498a1a5eff90e17d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64 + 1792) as u64);
				i62d3304af6a536f6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i82e5974530b66cce(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i60512a515eda6066(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2192327ad6137d8(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v132: u32;
	let mut v133: bool;
	let mut v147: R<1>;
	let mut v144: u32;
	let mut v145: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v164: u32;
	let mut v158: i32;
	let mut v160: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v264: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v275: R<2>;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v483: R<2>;
	let mut v484: u64;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v493: R<2>;
	let mut v494: u64;
	let mut v498: u64;
	let mut v500: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u64;
	let mut v511: u32;
	let mut v514: u32;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v517: u32;
	let mut v518: R<2>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v542: u64;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: bool;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: u32;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v568: R<1>;
	let mut v570: R<2>;
	let mut v571: u32;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u64;
	let mut v677: u64;
	let mut v679: R<2>;
	let mut v680: u64;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v452: u32;
	let mut v453: u32;
	let mut v454: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v579: R<1>;
	let mut v582: R<2>;
	let mut v585: R<1>;
	let mut v588: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v425: u32;
	let mut v400: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v409: R<2>;
	let mut v413: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v597: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: u64;
	let mut v625: R<2>;
	let mut v626: u64;
	let mut v627: R<2>;
	let mut v420: u64;
	let mut v421: u32;
	let mut v423: u32;
	let mut v601: u32;
	let mut v606: u32;
	let mut v608: u64;
	let mut v612: u32;
	let mut v614: u64;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: u64;
	let mut v622: u32;
	let mut v629: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v640: bool;
	let mut v436: u32;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v650: R<2>;
	let mut v651: u64;
	let mut v652: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: u64;
	let mut v662: u64;
	let mut v663: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v47 = 0u32;
		v57 = 0u64;
		v59 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v94 = iota(cx.lid0);
	v95 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v96 = (cx.fp as u64 + 16896);
	v97 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v99 = (cx.fp as u64 + 71680);
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v93);
	if ((v102 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v106 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v102);
			v110 = v14.wrapping_add((((v102.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v113 = v15.wrapping_add(((v102.wrapping_mul(v61) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = v17.wrapping_add(v119);
			v121 = v18.wrapping_add(v119);
			v122 = v93.wrapping_sub(v106);
			v124 = ceq_r(v94, splat(0u32 as u32));
			v125 = any(&v124);
			if v125 {
				'b17: {
					v127 = v45.wrapping_add(0u64);
					v132 = (((v120.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = (v122 >= v132);
					if v133 {
						v147 = splat(if v133 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v144 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v145 = (v144 != 0u32);
							if v145 {
								v156 = splat(if v145 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v152 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v124, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), splat(if v145 { u32::MAX } else { 0 }));
								v156 = v154;
								break 'b24;
							}
						}
						v158 = (words1(and_r(v156, splat(1)))[first(&v124)] as i32);
						v160 = bsl_r(v124, splat(if ((v158 != 0)) { u32::MAX } else { 0 }), splat(if v133 { u32::MAX } else { 0 }));
						v147 = v160;
						break 'b17;
					}
				}
				'b27: {
					v148 = (words1(v147)[first(&v124)] != 0);
					if v148 {
						v164 = 1u32;
						break 'b27;
					} else {
						v164 = 0u32;
						break 'b27;
					}
				}
				(((v127 as u64)) as *mut u32).write_unaligned(v164);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v138 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v139 = (v138 != 0u32);
		if v139 {
			return;
		} else {
			'b28: {
				v168 = fla(cx.fp as u64 + 29184, 216);
				v169 = fla(cx.fp as u64 + 36096, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v96, v110, v113, false);
				v171 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v12, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v12, 216);
				v174 = fla(cx.fp as u64 + 43008, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v96, v176);
				v178 = fla(cx.fp as u64 + 29396, 216);
				v179 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v180 = (((cx.fp as u64 + 29396).wrapping_add(first(&v12) as u64 * 216)) as *const u32).read_unaligned();
				v181 = fla(cx.fp as u64 + 45056, 64);
				v183 = splat(if ((v177 == v177)) { u32::MAX } else { 0 });
				v184 = bic_r(v12, v183);
				v185 = any(&v184);
				if v185 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v177 as u64), splat(v180 as u32));
					v188 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v177, v180);
					v192 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v12, 64);
				v196 = (((v175 as u64)) as *const u32).read_unaligned();
				v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v96, v196);
				v198 = fla(cx.fp as u64 + 47360, 104);
				v200 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v96, v200);
				v202 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v204 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v205 = (((cx.fp as u64 + 54784).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v208 = fla(cx.fp as u64 + 50688, 104);
				v210 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v211 = bic_r(v12, v210);
				v212 = (l64(v168)[first(&v12)] as u64);
				v214 = eq64(v168, splat64(v212 as u64));
				v215 = bic_r(v12, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v201 as u64), v168, splat(v207 as u32));
					v220 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				} else {
					i671403a400fb4e6e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v201, v212, v207);
					v224 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v12, 104);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v229 = fla(cx.fp as u64 + 60416, 64);
				cpy(at((cx.fp as u64 + 60416), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v231 = ld_u64(((cx.fp as u64 + 60416)) as *const u8, iota(0), 64);
				v232 = (((cx.fp as u64 + 60416).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v234 = (((v232.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v234)) {
					(v237, v238, v239, v240, v241, v242, v243) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
					'l34: loop {
						'b49: {
							v244 = add_r(splat(v237 as u32), v94);
							v246 = clt_r(v244, splat(v234 as u32));
							v247 = bic_r(v12, v246);
							v248 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
							v249 = fla(cx.fp as u64 + 54836, 64);
							v250 = ld_u32(((cx.fp as u64 + 54836)) as *const u8, iota(0), 64);
							v251 = mul_r(splat(4u32 as u32), v244);
							v255 = lda_u32(add64(v248, cat_w(add_r(v250, v251), R([vdupq_n_u32(0); 1]))), v246);
							v257 = bsl_r(v247, splat(0u32 as u32), bsl_r(v246, v255, v238));
							v258 = fla(cx.fp as u64 + 59392, 8);
							v259 = and_r(v94, splat(15));
							v260 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-4))));
							v261 = v95.checked_div(16u32).unwrap_or(0);
							if ((v261 <= 1u32)) {
								v272 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
								(v277, v278, v279) = (v257, 1u32, v239);
								'l40: loop {
									v280 = { let v = words1(v277); let l = words1(splat(v278 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v281 = iota(cx.lid0 % 32);
									v283 = cge_r(v281, splat(v278 as u32));
									v284 = bic_r(v12, v283);
									v286 = bsl_r(v284, v277, bsl_r(v283, v280, v279));
									v288 = cge_r(v259, splat(v278 as u32));
									v290 = bsl_r(v288, add_r(v277, v286), v277);
									v291 = v278.wrapping_shl(1u32 as u32);
									if ((v291 < 16u32)) {
										(v277, v278, v279) = (v290, v291, v286);
										continue 'l40;
									} else {
										v295 = { let v = words1(v290); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v295; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
										v297 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v290, v257), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v300 = fla(cx.fp as u64 + 62212, 8);
										v301 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
										v302 = (((cx.fp as u64 + 62464).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v302 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v304 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										(v307, v308, v309, v310) = (v286, v240, v241, v242);
										break 'b49;
									}
								}
							} else {
								v275 = fla(cx.fp as u64 + 62464, 4);
								(v317, v318, v319) = (v257, 1u32, v240);
								'l41: loop {
									v320 = { let v = words1(v317); let l = words1(splat(v318 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v321 = iota(cx.lid0 % 32);
									v323 = cge_r(v321, splat(v318 as u32));
									v324 = bic_r(v12, v323);
									v326 = bsl_r(v324, v317, bsl_r(v323, v320, v319));
									v328 = cge_r(v259, splat(v318 as u32));
									v330 = bsl_r(v328, add_r(v317, v326), v317);
									v331 = v318.wrapping_shl(1u32 as u32);
									if ((v331 < 16u32)) {
										(v317, v318, v319) = (v330, v331, v326);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v330; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
											v337 = ceq_r(v259, splat(15u32 as u32));
											v338 = any(&v337);
											if v338 {
												v342 = add64(splat64(v45 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(v260); stj_u32(v337, v343, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v261 <= 16u32)) {
												v351 = clt_r(v259, splat(v261 as u32));
												v352 = bic_r(v12, v351);
												v356 = ld_u32(base_on(&v351, 0u64.wrapping_add((v45 as u64))), ix_on(v351, v259), 4);
												v358 = bsl_r(v352, splat(0u32 as u32), bsl_r(v351, v356, v241));
												(v368, v369, v370) = (v358, 1u32, v242);
												'l70: loop {
													v371 = { let v = words1(v368); let l = words1(splat(v369 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v373 = cge_r(v321, splat(v369 as u32));
													v374 = bic_r(v12, v373);
													v376 = bsl_r(v374, v368, bsl_r(v373, v371, v370));
													v378 = cge_r(v259, splat(v369 as u32));
													v380 = bsl_r(v378, add_r(v368, v376), v368);
													v381 = v369.wrapping_shl(1u32 as u32);
													if ((v381 < 16u32)) {
														(v368, v369, v370) = (v380, v381, v376);
														continue 'l70;
													} else {
														v385 = fla(cx.fp as u64 + 62208, 8);
														v386 = sub_r(v380, v358);
														v388 = { let v = words1(v386); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v388, v389), v257), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v393 = fla(cx.fp as u64 + 62212, 8);
														v394 = { let v = words1(v380); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v394, |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v361, v362) = (v358, v376);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v125 {
														'b84: {
															if v125 {
																if ((0u32 < v261)) {
																	(v416, v417) = (0u32, 0u32);
																	'l87: loop {
																		v420 = v45.wrapping_add((((v416 as u64)).wrapping_mul(4u64)));
																		v421 = (((v420 as u64)) as *const u32).read_unaligned();
																		(((v420 as u64)) as *mut u32).write_unaligned(v417);
																		v423 = v417.wrapping_add(v421);
																		if v125 {
																			v436 = v416.wrapping_add(1u32);
																			if v125 {
																				if ((v436 < v261)) {
																					(v416, v417) = (v436, v423);
																					continue 'l87;
																				} else {
																					v425 = v423;
																					break 'b84;
																				}
																			} else {
																				v425 = v423;
																				break 'b84;
																			}
																		} else {
																			v425 = v423;
																			break 'b84;
																		}
																	}
																} else {
																	v425 = 0u32;
																	break 'b84;
																}
															} else {
																v425 = 0u32;
																break 'b84;
															}
														}
														(((v45.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v425);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v400 = fla(cx.fp as u64 + 62208, 8);
												v404 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v260, 4);
												v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v404, v405), v257), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v409 = fla(cx.fp as u64 + 62212, 8);
												v413 = (((v45.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v413 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v361, v362) = (v241, v242);
												break 'b81;
											}
										}
										v364 = fla(cx.fp as u64 + 62208, 8);
										v365 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										(v307, v308, v309, v310) = (v239, v326, v361, v362);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v311 = fla(cx.fp as u64 + 63488, 8);
							v312 = fla(cx.fp as u64 + 59648, 8);
							cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 63488), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v12, 8);
							v315 = any(&v246);
							if v315 {
								'b67: {
									v445 = cne_r(v257, splat(0u32 as u32));
									v446 = and_r(v246, v445);
									v447 = any(&v446);
									if v447 {
										v457 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
										v458 = fla(cx.fp as u64 + 54840, 64);
										v459 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
										v460 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
										sta_u32(add64(v457, cat_w(add_r(v459, mul_r(splat(4u32 as u32), add_r(splat(v243 as u32), v460))), R([vdupq_n_u32(0); 1]))), v446, v244);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v469 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
								v470 = fla(cx.fp as u64 + 54808, 64);
								v471 = ld_u32(((cx.fp as u64 + 54808)) as *const u8, iota(0), 64);
								v474 = add64(v469, cat_w(add_r(v471, v251), R([vdupq_n_u32(0); 1])));
								v475 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
								sta_u32(v474, v246, sub_r(add_r(add_r(splat(v243 as u32), v475), v257), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v450 = fla(cx.fp as u64 + 59396, 8);
						v451 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
						v452 = (((cx.fp as u64 + 59396).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v453 = v243.wrapping_add(v452);
						v454 = v237.wrapping_add(v95);
						if ((v454 < v234)) {
							(v237, v238, v239, v240, v241, v242, v243) = (v454, v257, v307, v308, v309, v310, v453);
							continue 'l34;
						} else {
							v264 = v453;
							break 'b35;
						}
					}
				} else {
					v264 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v266 = cne_r(v94, splat(0u32 as u32));
				v267 = bic_r(v12, v266);
				v268 = any(&v267);
				if v268 {
					v483 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v484 = (((cx.fp as u64 + 54784).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
					v485 = fla(cx.fp as u64 + 54840, 64);
					v486 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
					v487 = (((cx.fp as u64 + 54840).wrapping_add(first(&v267) as u64 * 64)) as *const u32).read_unaligned();
					(((v484.wrapping_add(((v487.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *mut u32).write_unaligned(v234);
					v493 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v494 = (((cx.fp as u64 + 54784).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
					(((v494.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v264);
					v498 = (((v197.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v500 = i496c78faaa78519f(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v267, v197, v121, 1u32, ((v498 as u32)), v264);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v504 = fla(cx.fp as u64 + 56832, 104);
				cpy(at((cx.fp as u64 + 56832), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v12, 104);
				v506 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v508 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v509 = (((cx.fp as u64 + 64000).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v511 = (((v509.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v514 = v511.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v514)) {
					(v517, v518, v519, v520, v521, v522) = (0u32, splat64(v57 as u64), splat(v47 as u32), splat(v47 as u32), splat64(v57 as u64), 0u64);
					'l52: loop {
						v523 = add_r(splat(v517 as u32), v94);
						v525 = clt_r(v523, splat(v514 as u32));
						v526 = bic_r(v12, v525);
						v527 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
						v528 = fla(cx.fp as u64 + 56844, 104);
						v529 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
						v530 = mul_r(splat(8u32 as u32), v523);
						v534 = lda_u64(add64(v527, cat_w(add_r(v529, v530), R([vdupq_n_u32(0); 1]))), v525);
						v536 = bsl_w(v526, splat64(0u64 as u64), bsl_w(v525, v534, v518));
						v537 = fla(cx.fp as u64 + 62208, 16);
						v538 = and_r(v94, splat(15));
						v539 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-4))));
						v540 = v95.checked_div(16u32).unwrap_or(0);
						(v546, v547, v548, v549) = (v536, 1u32, v519, v520);
						'l57: loop {
							v550 = lo::<1, 2>(v546);
							v551 = { let v = words1(v550); let l = words1(splat(v547 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v552 = iota(cx.lid0 % 32);
							v554 = cge_r(v552, splat(v547 as u32));
							v555 = bic_r(v12, v554);
							v557 = bsl_r(v555, v550, bsl_r(v554, v551, v548));
							v559 = lo::<1, 2>(shr64(v546, (32u64 as u32) % 64));
							v560 = { let v = words1(v559); let l = words1(splat(v547 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v562 = bsl_r(v555, v559, bsl_r(v554, v560, v549));
							v564 = shl64(cat_w(v562, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v566 = orr_r(v564, cat_w(v557, R([vdupq_n_u32(0); 1])));
							v568 = cge_r(v538, splat(v547 as u32));
							v570 = bsl_w(v568, add64(v546, v566), v546);
							v571 = v547.wrapping_shl(1u32 as u32);
							if ((v571 < 16u32)) {
								(v546, v547, v548, v549) = (v570, v571, v557, v562);
								continue 'l57;
							} else {
								'b80: {
									v576 = ceq_r(v538, splat(15u32 as u32));
									v577 = any(&v576);
									if v577 {
										v579 = mul_r(splat(2u32 as u32), v539);
										v582 = add64(splat64(v46 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v579); stj_u32(v576, (lo::<1, 2>(v570)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v585 = add_r(v579, splat(1u32 as u32));
										v588 = add64(splat64(v46 as u64), mul64(cat_w(v585, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v585); stj_u32(v576, (lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v540)) {
										(v597, v598, v599, v600) = (0u32, v521, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v601 = 2u32.wrapping_mul(v597);
											v606 = (((v46.wrapping_add((((v601.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v608 = ((v606 as u64)).wrapping_shl(32u64 as u32);
											v612 = (((v46.wrapping_add((((v601 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v614 = (v608 | ((v612 as u64)));
											v616 = clt_r(splat(v597 as u32), v539);
											v617 = bic_r(v12, v616);
											v619 = bsl_w(v617, splat64(0u64 as u64), bsl_w(v616, splat64(v614 as u64), v598));
											v620 = add64(v599, v619);
											v621 = v600.wrapping_add(v614);
											v622 = v597.wrapping_add(1u32);
											if ((v622 < v540)) {
												(v597, v598, v599, v600) = (v622, v619, v620, v621);
												continue 'l88;
											} else {
												(v625, v626, v627) = (v620, v621, v619);
												break 'b89;
											}
										}
									} else {
										(v625, v626, v627) = (splat64(0u64 as u64), 0u64, v521);
										break 'b89;
									}
								}
								'b98: {
									v629 = fla(cx.fp as u64 + 66560, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v625, v570), v536), |j| (((cx.fp as u64 + 66560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v633 = fla(cx.fp as u64 + 66568, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v626 as u64), |j| (((cx.fp as u64 + 66568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v635 = fla(cx.fp as u64 + 67072, 16);
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v12, 16);
									v637 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v12, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v12, 16);
									v640 = any(&v525);
									if v640 {
										v646 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
										v647 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
										v650 = add64(v646, cat_w(add_r(v647, v530), R([vdupq_n_u32(0); 1])));
										v651 = (v522 as u64);
										v652 = ld_u64(((cx.fp as u64 + 62208)) as *const u8, iota(0), 16);
										sta_u64(v650, v525, add64(splat64(v651 as u64), v652));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v657 = fla(cx.fp as u64 + 62216, 16);
								v658 = ld_u64(((cx.fp as u64 + 62216)) as *const u8, iota(0), 16);
								v659 = (((cx.fp as u64 + 62216).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v662 = ((((v522 as u64)).wrapping_add(v659)) as u64);
								v663 = v517.wrapping_add(v95);
								if ((v663 < v514)) {
									(v517, v518, v519, v520, v521, v522) = (v663, v536, v557, v562, v627, v662);
									continue 'l52;
								} else {
									v542 = v662;
									break 'b53;
								}
							}
						}
					}
				} else {
					v542 = 0u64;
					break 'b53;
				}
			}
			if v268 {
				v668 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
				v669 = (((cx.fp as u64 + 56832).wrapping_add(first(&v267) as u64 * 104)) as *const u64).read_unaligned();
				v670 = fla(cx.fp as u64 + 56844, 104);
				v671 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
				v672 = (((cx.fp as u64 + 56844).wrapping_add(first(&v267) as u64 * 104)) as *const u32).read_unaligned();
				v676 = v669.wrapping_add(((v672.wrapping_add(8u32.wrapping_mul(v514)) as u64)));
				v677 = (v542 as u64);
				(((v676 as u64)) as *mut u64).write_unaligned(v677);
				v679 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v680 = (((cx.fp as u64 + 54784).wrapping_add(first(&v267) as u64 * 64)) as *const u64).read_unaligned();
				(((v680.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v677);
				return;
			} else {
				return;
			}
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic227b689aaf32fdc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v200: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v244: bool;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v184: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v329: R<2>;
	let mut v331: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v348: R<1>;
	let mut v196: R<1>;
	let mut v288: R<1>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v321: R<1>;
	let mut v326: R<1>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18)] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = i36689ab3cd1b9557(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<1, 2>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(v135, v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v135)), R([vdupq_n_u32(0); 1]))), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, v135);
											v169 = bsl_r(v155, and_r((lo::<1, 2>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v155); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v196 = bsl_r(v143, add_r(v135, splat(1u32 as u32)), v135);
										(v134, v135, v136, v137, v138) = (v143, v196, v191, v192, v193);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v200 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v236, v237, v238, v239, v240, v241, v242, v243) = (v131, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v244 = any(&v236);
							if v244 {
								v247 = clt_r(v237, v200);
								v248 = and_r(v236, v247);
								v249 = any(&v248);
								if v249 {
									'b38: {
										v252 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v248, a0, a1, v237);
										v253 = v252;
										v257 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v237), R([vdupq_n_u32(0); 1]))), v248);
										v259 = ceq_r(v257, splat(1u32 as u32));
										v260 = v253;
										v262 = eor_r(v260, splat64(9223372036854775808u64 as u64));
										v263 = v259;
										v264 = and_r(v248, v263);
										v265 = bic_r(v248, v263);
										v267 = bsl_r(v264, (lo::<1, 2>(v262)), v238);
										v271 = bsl_r(v265, eor_r(((lo::<1, 2>(v260))), splat(2147483648u32 as u32)), v267);
										v275 = bsl_r(v265, splat(0u32 as u32), bsl_r(v264, (lo::<1, 2>(shr64(v262, (32u64 as u32) % 64))), v239));
										v276 = add64(a0, splat64(776u64 as u64));
										v279 = add64(v276, cat_w(mul_r(splat(16u32 as u32), v237), R([vdupq_n_u32(0); 1])));
										v280 = { let a = l64(v279); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v281 = bsl_r(v248, v280, v240);
										v283 = clt_r(v271, v281);
										v284 = and_r(v248, v283);
										v285 = any(&v284);
										if v285 {
											{ let a = l64(v279); let xs = words1(v271); let ys = [0; 16]; let b = bits(&v284); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v291 = add64(v279, splat64(4u64 as u64));
										v292 = { let a = l64(v291); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v293 = bsl_r(v248, v292, v241);
										v295 = cgt_r(v271, v293);
										v296 = and_r(v248, v295);
										v297 = any(&v296);
										if v297 {
											{ let a = l64(v291); let xs = words1(v271); let ys = [0; 16]; let b = bits(&v296); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v302 = add64(v279, splat64(8u64 as u64));
										v303 = { let a = l64(v302); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v304 = bsl_r(v248, v303, v242);
										v306 = clt_r(v275, v304);
										v307 = and_r(v248, v306);
										v308 = any(&v307);
										if v308 {
											{ let a = l64(v302); let xs = words1(v275); let ys = [0; 16]; let b = bits(&v307); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v313 = add64(v279, splat64(12u64 as u64));
										v314 = { let a = l64(v313); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v315 = bsl_r(v248, v314, v243);
										v317 = cgt_r(v275, v315);
										v318 = and_r(v248, v317);
										v319 = any(&v318);
										if v319 {
											{ let a = l64(v313); let xs = words1(v275); let ys = [0; 16]; let b = bits(&v318); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v249 {
										v326 = bsl_r(v248, add_r(v237, splat(1u32 as u32)), v237);
										(v236, v237, v238, v239, v240, v241, v242, v243) = (v248, v326, v271, v275, v281, v293, v304, v315);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v204 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v206 = add64(a0, v204);
					v209 = add64(v206, mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v211 = { let a = l64(v209); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v214 = v211;
					v215 = ceq_r(v214, splat((0i64 as i32) as u32));
					v218 = and_r(v215, cne_r(a2, splat((0i64 as i32) as u32)));
					v219 = bic_r(v18, v218);
					v220 = bsl_r(v219, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v221 = cne_r(v214, splat((0i64 as i32) as u32));
					v225 = and_r(v221, ceq_r(add_r(v214, a2), splat((0i64 as i32) as u32)));
					v226 = bic_r(v18, v225);
					v230 = sub_r(v220, bsl_r(v226, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v232 = cne_r(v230, splat((0i64 as i32) as u32));
					v233 = and_r(v18, v232);
					v234 = any(&v233);
					if v234 {
						v329 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v329); let xs = words1(v230); let ys = [0; 16]; let b = bits(&v233); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v335 = mul64(v46, sx64(a2));
				v336 = add64(a0, splat64(636u64 as u64));
				v337 = lo::<1, 2>(v335);
				v338 = { let a = l64(v336); let xs = words1(v337); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v341 = clt_r(add_r(v338, v337), v338);
				v342 = bic_r(v18, v341);
				v343 = bsl_r(v342, splat(0u32 as u32), splat(1u32 as u32));
				v344 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v344); let xs = words1(add_r((lo::<1, 2>(shr64(v335, (32u64 as u32) % 64))), v343)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		ib042596540107bef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

