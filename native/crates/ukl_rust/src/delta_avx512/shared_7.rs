//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0be3adc3dbe3fa50(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = i1a15b27aa93bb9d7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0be4fa81bd5ef1a9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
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
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a3);
		v19 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v21 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v27 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v33 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v35 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v41 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v47 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v53 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v55 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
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
		v71 = (l64(a2)[first(&v0)] as u64);
		v73 = eq64(a2, splat64(v71 as u64));
		v74 = bic_r(v0, v73);
		v75 = orr_r(v70, v74);
		v76 = any(&v75);
		if v76 {
			ibbf5c4769502128e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v79 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i8d800daf8126877e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, v71);
			v83 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v86 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c1705f55175661c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: bool) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	'b5: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a1)[first(&v3)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = lda_u32(a0, v3);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = bic_r(v3, v23);
				v26 = lda_u64(add64(a0, splat64(48u64 as u64)), v24);
				v28 = lda_u64(add64(a0, splat64(56u64 as u64)), v24);
				v32 = add64(bsl_w(v24, mul64(splat64(8u64 as u64), add64(v26, v28)), splat64(0u64 as u64)), splat64(128u64 as u64));
				if a2 {
					v38 = lda_u32(a1, v3);
					v40 = ceq_r(v38, splat(0u32 as u32));
					v41 = bic_r(v3, v40);
					v43 = lda_u64(add64(a1, splat64(48u64 as u64)), v41);
					v45 = lda_u64(add64(a1, splat64(56u64 as u64)), v41);
					v49 = add64(bsl_w(v41, mul64(splat64(8u64 as u64), add64(v43, v45)), splat64(0u64 as u64)), splat64(128u64 as u64));
					v52 = v49;
					break 'b6;
				} else {
					v52 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v53 = add64(v32, v52);
			v36 = v53;
			break 'b5;
		} else {
			v34 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, v14, a2);
			v36 = splat64(v34 as u64);
			break 'b5;
		}
	}
	return v36;
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c21385287542a36(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `po_colset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c43b6e04ac39387(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u64) -> R<2> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v46: R<2>;
	let mut v49: R<1>;
	v1 = k;
	(((a2 as u64)) as *mut u32).write_unaligned(0u32);
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(v12, a0);
				v21 = and_r(v18, clt_r(v12, splat(16u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v12.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = cat_w(v12, R([vdupq_n_u32(0); 1]));
							v35 = (((a2 as u64)) as *const u32).read_unaligned();
							v37 = (4u32.wrapping_mul(v35) as u64);
							v40 = bsl_w(v30, orr_r(v13, shl64(v34, (v37 as u32) % 64)), v13);
							v41 = (((a2 as u64)) as *const u32).read_unaligned();
							(((a2 as u64)) as *mut u32).write_unaligned(v41.wrapping_add(1u32));
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v49 = bsl_r(v22, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v22, v49, v46);
						continue 'l1;
					} else {
						v16 = v46;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cc9a351ffd39aa6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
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
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25700, 104);
	v75 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v76 = fla(cx.fp as u64 + 25696, 104);
	v77 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(mul_r(v75, v77), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cdede5f467634d3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a5)[first(&v1)] as u64);
		v21 = eq64(a5, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				if a3 {
					v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v36 = v32;
					break 'b6;
				} else {
					v34 = lda_u32(a1, v1);
					v36 = v34;
					break 'b6;
				}
			}
			'b9: {
				if a3 {
					v38 = lda_u32(a1, v1);
					v43 = v38;
					break 'b9;
				} else {
					v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v43 = v41;
					break 'b9;
				}
			}
			'b12: {
				v44 = ic507d9bf9d9e954b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v36, a4);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					v50 = ic507d9bf9d9e954b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, v43, a4);
					v51 = bsl_r(v47, v50, v45);
					v54 = v51;
					break 'b12;
				} else {
					v54 = v45;
					break 'b12;
				}
			}
			v55 = v54;
			v56 = and_r(v1, v55);
			v57 = bic_r(v1, v56);
			v58 = any(&v57);
			if v58 {
				'b17: {
					v60 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v57, a0, v36, a4, splat(a2 as u32));
					sta_u64(a5, v57, v60);
					v62 = lda_u64(a5, v57);
					v63 = (words1(v43)[first(&v57)] as u32);
					v64 = ie7076f73bc57a1c9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v57, a0, v63, a2, v62);
					v66 = ceq_r(cne_r(v64, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
					v67 = v66;
					v68 = and_r(v57, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(a5, v68);
						v73 = (words1(v36)[first(&v68)] as u32);
						v74 = ie7076f73bc57a1c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, v73, a2, v72);
						v76 = bsl_r(v68, ceq_r(v74, a4), v66);
						v79 = v76;
						break 'b17;
					} else {
						v79 = v66;
						break 'b17;
					}
				}
				v80 = bsl_r(v57, v79, splat(if false { u32::MAX } else { 0 }));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i7deaceb8b0e46f4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, a2, a3, a4, v19);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cea95ab0770810d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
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
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1)] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1)] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v64, splat(a11 as u32));
				v66 = ie1311c0603058baf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v83 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, splat(0u32 as u32), v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, splat(0u32 as u32), v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
					v99 = and_r(clt_r(v89, v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = (words1(v89)[first(&v100)] as u32);
						v105 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v104);
						v106 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v104);
						v108 = bsl_r(v100, eq64(v105, v106), v90);
						if v101 {
							v112 = bsl_r(v100, add_r(v89, splat(1u32 as u32)), v89);
							(v88, v89, v90) = (v100, v112, v108);
							continue 'l6;
						} else {
							v74 = v108;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i083db5529484b82c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cfce3b682777628(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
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
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i36472df2117a9a21(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, v135, v72);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d0fa72f674712f2(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i0d6e528dac847f92(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, splat(0u32 as u32), v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(v19, splat(a3 as u32));
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 2u32);
					v34 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 3u32);
					v35 = i6c4a588a488112e6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v40 = bsl_r(v29, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20) = (v29, v40, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d13931d663ae5ec(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v134: R<1>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v135: bool;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v151: u32;
	let mut v145: i32;
	let mut v147: R<1>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v174: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v197: R<1>;
	let mut v200: R<2>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v209: u32;
	let mut v206: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v219: u32;
	let mut v226: u32;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v273: u32;
	let mut v239: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v241: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v242: u32;
	let mut v260: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v55 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v59 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v55 >= v59)) {
				return;
			} else {
				v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v69 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v64 >= v69)) {
					return;
				} else {
					v73 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v78 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v73 >= v78)) {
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
	v83 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v84 = iota(cx.lid0);
	v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v86 = (cx.fp as u64 + 16896);
	v87 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v9, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v89 = (cx.fp as u64 + 50176);
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v13, v11, v83);
	if ((v92 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v13, v11, v92);
			v100 = v10.wrapping_add((((v92.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v106 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = v12.wrapping_add(v106);
			v108 = v13.wrapping_add(v106);
			v109 = v83.wrapping_sub(v96);
			v111 = ceq_r(v84, splat(0u32 as u32));
			v112 = any(&v111);
			if v112 {
				'b17: {
					v114 = v40.wrapping_add(0u64);
					v119 = (((v107.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v109 >= v119);
					if v120 {
						v134 = splat(if v120 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v131 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v132 = (v131 != 0u32);
							if v132 {
								v143 = splat(if v132 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v139 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v141 = bsl_r(v111, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
								v143 = v141;
								break 'b24;
							}
						}
						v145 = (words1(and_r(v143, splat(1)))[first(&v111)] as i32);
						v147 = bsl_r(v111, splat(if ((v145 != 0)) { u32::MAX } else { 0 }), splat(if v120 { u32::MAX } else { 0 }));
						v134 = v147;
						break 'b17;
					}
				}
				'b26: {
					v135 = (words1(v134)[first(&v111)] != 0);
					if v135 {
						v151 = 1u32;
						break 'b26;
					} else {
						v151 = 0u32;
						break 'b26;
					}
				}
				(((v114 as u64)) as *mut u32).write_unaligned(v151);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v125 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v126 = (v125 != 0u32);
		if v126 {
			return;
		} else {
			v156 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v156);
			v159 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v159);
			v162 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v162);
			v165 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v8, v86, v165);
			v168 = 0u32;
			'l25: loop {
				v169 = fla(cx.fp as u64 + 30208, 36);
				v171 = ((v168 as u64)).wrapping_mul(4u64);
				{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 30208).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v174 = v168.wrapping_add(1u32);
				if ((v174 < 9u32)) {
					v168 = v174;
					continue 'l25;
				} else {
					v179 = (((v160.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v180 = (v179 as u32);
					(v182, v183) = (v8, v84);
					'l29: loop {
						'b34: {
							v184 = any(&v182);
							if v184 {
								v191 = clt_r(v183, splat(v180 as u32));
								v192 = and_r(v182, v191);
								v193 = any(&v192);
								if v193 {
									v197 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v183));
									v200 = ld_u64((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v192, v197), 1);
									ib31d77ae7a58b9da(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v192, v157, (lo::<1, 2>(v200)), v169);
									if v193 {
										v206 = bsl_r(v192, add_r(v183, splat(v85 as u32)), v183);
										(v182, v183) = (v192, v206);
										continue 'l29;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							} else {
								break 'b34;
							}
						}
						v187 = (((v163.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v188 = (v187 as u32);
						v209 = 0u32;
						'l37: loop {
							'b40: {
								v211 = ((v209 as u64)).wrapping_mul(4u64);
								v213 = ld_u32(((cx.fp as u64 + 30208).wrapping_add((v211 as u64))) as *const u8, iota(0), 36);
								v214 = and_r(v84, splat(15));
								v215 = R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-4))));
								v216 = v85.checked_div(16u32).unwrap_or(0);
								if ((v216 <= 1u32)) {
									v219 = { let v = words1(v213); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v226 = v219;
									break 'b40;
								} else {
									'b45: {
										v221 = { let v = words1(v213); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v223 = ceq_r(v214, splat(0u32 as u32));
										v224 = any(&v223);
										if v224 {
											{ let i = words1(v215); stj_u32(v223, splat(v221 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b45;
										} else {
											break 'b45;
										}
									}
									(v236, v237, v238) = (v8, v214, splat(0u32 as u32));
									'l47: loop {
										'b54: {
											v239 = any(&v236);
											if v239 {
												v246 = clt_r(v237, splat(v216 as u32));
												v247 = and_r(v236, v246);
												v248 = any(&v247);
												if v248 {
													v254 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v247, v237), 4);
													v256 = bsl_r(v247, add_r(v238, v254), v238);
													if v248 {
														v260 = bsl_r(v247, add_r(v237, splat(16u32 as u32)), v237);
														(v236, v237, v238) = (v247, v260, v256);
														continue 'l47;
													} else {
														v241 = v256;
														break 'b54;
													}
												} else {
													v241 = v238;
													break 'b54;
												}
											} else {
												v241 = v238;
												break 'b54;
											}
										}
										v242 = { let v = words1(v241); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v226 = v242;
										break 'b40;
									}
								}
							}
							'b46: {
								if v112 {
									v266 = v166.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v209)) as u64)));
									v267 = (v226 as u64);
									(((v266 as u64)) as *mut u64).write_unaligned(v267.wrapping_add(((v188 as u64))));
									break 'b46;
								} else {
									break 'b46;
								}
							}
							v273 = v209.wrapping_add(1u32);
							if ((v273 < 9u32)) {
								v209 = v273;
								continue 'l37;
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

/// `order_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d4d656b5ff0125a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 51712);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla(cx.fp as u64 + 19968, 144);
			v114 = fla(cx.fp as u64 + 24576, 144);
			i1c71540e53d6baf7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla(cx.fp as u64 + 49152, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v101, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla(cx.fp as u64 + 20100, 144);
			v123 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
			v124 = fla(cx.fp as u64 + 20076, 144);
			v125 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i1ad8c7c19faa572f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					iafb448053266864c(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla(cx.fp as u64 + 29440, 144);
					i1c71540e53d6baf7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v136, 144);
					cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v136, 144);
					v145 = fla(cx.fp as u64 + 20084, 144);
					v146 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla(cx.fp as u64 + 20072, 144);
					v150 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla(cx.fp as u64 + 20064, 144);
					v157 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
										continue 'l15;
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						}
					} else {
						break 'b16;
					}
				}
				v177 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla(cx.fp as u64 + 20080, 144);
				v188 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 20096, 144);
				v191 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d56458be0cab383(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: u64;
	let mut v183: i64;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v283: i64;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v294: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v352: i64;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v390: i64;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: i64;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: i64;
	let mut v434: R<2>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = icd4cf7597c4c19c3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
		v47 = v46;
		v48 = and_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			v51 = i3fb49aeeffbb11fb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v48, a0, a1, a2, a3);
			(v54, v55) = (v48, v51);
			break 'b3;
		} else {
			(v54, v55) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b9: {
				v59 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v56, a0, a2);
				v62 = cne_r(and_r(v59, splat(65535u32 as u32)), splat(21u32 as u32));
				v63 = and_r(v56, v62);
				v64 = any(&v63);
				if v64 {
					(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v63)] as u32));
					v70 = bsl_r(v63, splat(4u32 as u32), v55);
					v71 = orr_r(v54, v63);
					(v74, v75) = (v71, v70);
					break 'b9;
				} else {
					(v74, v75) = (v54, v55);
					break 'b9;
				}
			}
			v76 = bic_r(v56, v74);
			v77 = any(&v76);
			if v77 {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				v81 = a0.wrapping_add(32u64);
				v82 = (((v79 as u64)) as *const u64).read_unaligned();
				v83 = ie41a6a4e7e0cabee(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, v80, v81, v82, a2);
				(v86, v87, v88, v89) = (v76, v83, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v90 = any(&v86);
						if v90 {
							v100 = cne_r(v87, splat(4294967295u32 as u32));
							v101 = and_r(v86, v100);
							v102 = any(&v101);
							if v102 {
								v105 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v101, splat64(a0 as u64), v87);
								v110 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v105, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v111 = and_r(v101, v110);
								v113 = ceq_r(v88, splat(0u32 as u32));
								v114 = bic_r(v111, v113);
								v116 = bsl_r(v111, bsl_r(v114, v89, v87), v89);
								v118 = bsl_r(v111, add_r(v88, splat(1u32 as u32)), v88);
								v119 = bic_r(v101, v74);
								v120 = any(&v119);
								if v120 {
									v123 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, splat64(a0 as u64), a2, v87);
									v124 = bsl_r(v119, v123, v87);
									(v86, v87, v88, v89) = (v119, v124, v118, v116);
									continue 'l12;
								} else {
									(v92, v93) = (v118, v116);
									break 'b17;
								}
							} else {
								(v92, v93) = (v88, v89);
								break 'b17;
							}
						} else {
							(v92, v93) = (v88, v89);
							break 'b17;
						}
					}
					'b22: {
						v95 = cne_r(v92, splat(1u32 as u32));
						v96 = and_r(v76, v95);
						v97 = any(&v96);
						if v97 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v96)] as u32));
							v128 = bsl_r(v96, splat(5u32 as u32), v75);
							v129 = orr_r(v74, v96);
							(v132, v133) = (v129, v128);
							break 'b22;
						} else {
							(v132, v133) = (v74, v75);
							break 'b22;
						}
					}
					v134 = bic_r(v76, v132);
					v135 = any(&v134);
					if v135 {
						'b27: {
							v137 = i39243527489973c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v134, a0, v93, 29u32);
							v139 = cne_r(v137, splat(4294967295u32 as u32));
							v140 = and_r(v134, v139);
							v141 = any(&v140);
							if v141 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v93)[last(&v140)] as u32));
								v145 = bsl_r(v140, splat(6u32 as u32), v133);
								v146 = orr_r(v132, v140);
								(v149, v150) = (v146, v145);
								break 'b27;
							} else {
								(v149, v150) = (v132, v133);
								break 'b27;
							}
						}
						v151 = bic_r(v134, v149);
						v152 = any(&v151);
						if v152 {
							'b32: {
								v154 = i39243527489973c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v151, a0, a2, 28u32);
								v156 = cne_r(v154, splat(4294967295u32 as u32));
								v157 = and_r(v151, v156);
								v158 = any(&v157);
								if v158 {
									(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v157)] as u32));
									v162 = bsl_r(v157, splat(7u32 as u32), v150);
									v163 = orr_r(v149, v157);
									(v166, v167) = (v163, v162);
									break 'b32;
								} else {
									(v166, v167) = (v149, v150);
									break 'b32;
								}
							}
							v168 = bic_r(v151, v166);
							v169 = any(&v168);
							if v169 {
								v171 = fla(cx.fp as u64 + 1792, 8);
								v172 = ie9b2b2a6604ff264(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v168, splat64(a0 as u64), v93, v171, splat64(a3 as u64));
								v174 = cne_r(v172, splat(4294967295u32 as u32));
								v175 = and_r(v168, v174);
								v176 = bsl_r(v175, v172, v167);
								v177 = orr_r(v166, v175);
								v178 = bic_r(v168, v177);
								v179 = any(&v178);
								if v179 {
									'b39: {
										v182 = a0.wrapping_add(168u64);
										v183 = (((v182 as u64)) as *const i64).read_unaligned();
										v184 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v185 = ld64n((cx.fp as u64 + 1792) as u64);
										i1898521d0994b118(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a1, 0u32, v183, v184, v185, (0i64 as i64), (0i64 as i64), (0i64 as i64));
										v187 = i39243527489973c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, v93, 30u32);
										v189 = cne_r(v187, splat(4294967295u32 as u32));
										v190 = and_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v194 = ic7c0571ab59d3fd5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), a2, splat((-1i64 as i32) as u32), v187, splat64(a3 as u64));
											v196 = cne_r(v194, splat(4294967295u32 as u32));
											v197 = and_r(v190, v196);
											v198 = bsl_r(v197, v194, v176);
											v199 = orr_r(v177, v197);
											(v202, v203) = (v199, v198);
											break 'b39;
										} else {
											(v202, v203) = (v177, v176);
											break 'b39;
										}
									}
									v204 = bic_r(v178, v202);
									v205 = any(&v204);
									if v205 {
										v207 = i39243527489973c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v204, a0, a2, 27u32);
										v209 = ceq_r(v207, splat(4294967295u32 as u32));
										v210 = and_r(v204, v209);
										v211 = bsl_r(v210, splat(4294967295u32 as u32), v203);
										v212 = orr_r(v202, v210);
										v213 = bic_r(v204, v212);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v217 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v213, a0, v207);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(23u32 as u32));
												v221 = and_r(v213, v220);
												v222 = any(&v221);
												if v222 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v221)] as u32));
													v226 = bsl_r(v221, splat(8u32 as u32), v211);
													v227 = orr_r(v212, v221);
													(v230, v231) = (v227, v226);
													break 'b46;
												} else {
													(v230, v231) = (v212, v211);
													break 'b46;
												}
											}
											v232 = bic_r(v213, v230);
											v233 = any(&v232);
											if v233 {
												v235 = (((v79 as u64)) as *const u64).read_unaligned();
												v236 = (((v79 as u64)) as *const u64).read_unaligned();
												v237 = ie41a6a4e7e0cabee(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v232, v235, v81, v236, v207);
												(v240, v241, v242, v243, v244) = (v232, v237, v230, splat((0i64 as i32) as u32), v231);
												'l49: loop {
													'b54: {
														v245 = any(&v240);
														if v245 {
															v253 = cne_r(v241, splat(4294967295u32 as u32));
															v254 = and_r(v240, v253);
															v255 = any(&v254);
															if v255 {
																'b59: {
																	v258 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v254, splat64(a0 as u64), v241);
																	v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
																	v261 = and_r(v254, v260);
																	v262 = bic_r(v254, v261);
																	v263 = bic_r(v262, v242);
																	v264 = any(&v263);
																	if v264 {
																		'b60: {
																			v267 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v263, splat64(a0 as u64), v241);
																			v268 = and_r(v267, splat(65535u32 as u32));
																			v270 = ceq_r(v268, splat(25u32 as u32));
																			v271 = and_r(v263, v270);
																			v272 = bic_r(v263, v270);
																			v273 = any(&v271);
																			if v273 {
																				v283 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																				v284 = i010896757fa217a2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v271, splat64(a0 as u64), splat64(a1 as u64), a2, v243, splat64(v283 as u64), v241, splat64(a3 as u64));
																				v286 = cne_r(v284, splat(4294967295u32 as u32));
																				v287 = and_r(v271, v286);
																				v288 = bsl_r(v287, v284, v244);
																				v289 = orr_r(v242, v287);
																				(v292, v293) = (v288, v289);
																				break 'b60;
																			} else {
																				(v292, v293) = (v244, v242);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v294 = any(&v272);
																			if v294 {
																				'b70: {
																					v297 = ceq_r(v268, splat(26u32 as u32));
																					v298 = and_r(v272, v297);
																					v299 = bic_r(v272, v297);
																					v300 = any(&v298);
																					if v300 {
																						'b71: {
																							v310 = ibf52bc90f6bb275b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, splat64(a0 as u64), v241, 33u32);
																							v312 = ceq_r(v310, splat(4294967295u32 as u32));
																							v313 = and_r(v298, v312);
																							v314 = any(&v313);
																							if v314 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v313)] as u32));
																								v322 = bsl_r(v313, splat(9u32 as u32), v292);
																								v323 = orr_r(v293, v313);
																								(v326, v327) = (v323, v322);
																								break 'b71;
																							} else {
																								(v326, v327) = (v293, v292);
																								break 'b71;
																							}
																						}
																						v328 = bic_r(v298, v261);
																						v329 = bic_r(v328, v326);
																						v330 = any(&v329);
																						if v330 {
																							'b83: {
																								v332 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v329, splat64(a0 as u64), v310);
																								v335 = cne_r(and_r(v332, splat(65535u32 as u32)), splat(25u32 as u32));
																								v336 = and_r(v329, v335);
																								v337 = any(&v336);
																								if v337 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v310)[last(&v336)] as u32));
																									v341 = bsl_r(v336, splat(10u32 as u32), v327);
																									v342 = orr_r(v326, v336);
																									(v345, v346) = (v342, v341);
																									break 'b83;
																								} else {
																									(v345, v346) = (v326, v327);
																									break 'b83;
																								}
																							}
																							v347 = bic_r(v329, v261);
																							v348 = bic_r(v347, v345);
																							v349 = any(&v348);
																							if v349 {
																								v352 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																								v353 = i010896757fa217a2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, splat64(a0 as u64), splat64(a1 as u64), a2, v243, splat64(v352 as u64), v310, splat64(a3 as u64));
																								v355 = cne_r(v353, splat(4294967295u32 as u32));
																								v356 = and_r(v348, v355);
																								v357 = bsl_r(v356, v353, v346);
																								v358 = orr_r(v345, v356);
																								(v317, v318) = (v357, v358);
																								break 'b70;
																							} else {
																								(v317, v318) = (v346, v345);
																								break 'b70;
																							}
																						} else {
																							(v317, v318) = (v327, v326);
																							break 'b70;
																						}
																					} else {
																						(v317, v318) = (v292, v293);
																						break 'b70;
																					}
																				}
																				v319 = any(&v299);
																				if v319 {
																					'b82: {
																						v362 = ceq_r(v268, splat(27u32 as u32));
																						v363 = and_r(v299, v362);
																						v364 = bic_r(v299, v362);
																						v365 = any(&v363);
																						if v365 {
																							'b84: {
																								v368 = ibf52bc90f6bb275b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v363, splat64(a0 as u64), v241, 35u32);
																								v370 = ceq_r(v368, splat(4294967295u32 as u32));
																								v371 = and_r(v363, v370);
																								v372 = any(&v371);
																								if v372 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v371)] as u32));
																									v380 = bsl_r(v371, splat(11u32 as u32), v317);
																									v381 = orr_r(v318, v371);
																									(v384, v385) = (v381, v380);
																									break 'b84;
																								} else {
																									(v384, v385) = (v318, v317);
																									break 'b84;
																								}
																							}
																							v386 = bic_r(v363, v261);
																							v387 = bic_r(v386, v384);
																							v388 = any(&v387);
																							if v388 {
																								v390 = (((v182 as u64)) as *const i64).read_unaligned();
																								v391 = sx64(v243);
																								v392 = ((-1i64 as i32) as i64);
																								v394 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v395 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, splat64(a0 as u64), v368);
																								i711c1763320ddfbd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, splat64(a1 as u64), 1u32, splat64(v390 as u64), v184, v391, splat64(v392 as u64), splat64(v394 as u64), v395);
																								(v399, v400, v401, v402) = (v387, splat(0u32 as u32), v385, v384);
																								'l91: loop {
																									v403 = any(&v399);
																									if v403 {
																										v406 = clt_r(v400, splat(2u32 as u32));
																										v407 = and_r(v399, v406);
																										v408 = any(&v407);
																										if v408 {
																											'b98: {
																												v412 = ceq_r(v400, splat(0u32 as u32));
																												v413 = bic_r(v407, v412);
																												v415 = (words1(bsl_r(v413, splat(36u32 as u32), splat(34u32 as u32)))[first(&v407)] as u32);
																												v416 = ibf52bc90f6bb275b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, splat64(a0 as u64), v241, v415);
																												v418 = ceq_r(v416, splat(4294967295u32 as u32));
																												v419 = and_r(v407, v418);
																												v420 = any(&v419);
																												if v420 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v419)] as u32));
																													v424 = bsl_r(v419, splat(12u32 as u32), v401);
																													v425 = orr_r(v402, v419);
																													(v428, v429) = (v425, v424);
																													break 'b98;
																												} else {
																													(v428, v429) = (v402, v401);
																													break 'b98;
																												}
																											}
																											'b101: {
																												v430 = bic_r(v407, v428);
																												v431 = any(&v430);
																												if v431 {
																													v433 = (((v182 as u64)) as *const i64).read_unaligned();
																													v434 = cat_w(v400, R([vdupq_n_u32(0); 1]));
																													i711c1763320ddfbd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, splat64(a1 as u64), 2u32, splat64(v433 as u64), v184, v391, splat64(v392 as u64), v434, cat_w(v416, R([vdupq_n_u32(0); 1])));
																													v437 = i3202beadb5d11007(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, splat64(a0 as u64), splat64(a1 as u64), v416, splat64(a3 as u64));
																													v439 = cne_r(v437, splat(4294967295u32 as u32));
																													v440 = and_r(v430, v439);
																													v441 = bsl_r(v440, v437, v429);
																													v442 = orr_r(v428, v440);
																													(v445, v446) = (v442, v441);
																													break 'b101;
																												} else {
																													(v445, v446) = (v428, v429);
																													break 'b101;
																												}
																											}
																											v447 = bic_r(v407, v445);
																											v448 = any(&v447);
																											if v448 {
																												v451 = bsl_r(v447, add_r(v400, splat(1u32 as u32)), v400);
																												(v399, v400, v401, v402) = (v447, v451, v446, v445);
																												continue 'l91;
																											} else {
																												(v375, v376) = (v446, v445);
																												break 'b82;
																											}
																										} else {
																											(v375, v376) = (v401, v402);
																											break 'b82;
																										}
																									} else {
																										(v375, v376) = (v401, v402);
																										break 'b82;
																									}
																								}
																							} else {
																								(v375, v376) = (v385, v384);
																								break 'b82;
																							}
																						} else {
																							(v375, v376) = (v317, v318);
																							break 'b82;
																						}
																					}
																					v377 = any(&v364);
																					if v377 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v364)] as u32));
																						v455 = bsl_r(v364, splat(13u32 as u32), v375);
																						v456 = orr_r(v376, v364);
																						(v303, v304) = (v456, v455);
																						break 'b67;
																					} else {
																						(v303, v304) = (v376, v375);
																						break 'b67;
																					}
																				} else {
																					(v303, v304) = (v318, v317);
																					break 'b67;
																				}
																			} else {
																				(v303, v304) = (v293, v292);
																				break 'b67;
																			}
																		}
																		v305 = bic_r(v263, v261);
																		v306 = bic_r(v305, v303);
																		v308 = bsl_r(v306, add_r(v243, splat((1i64 as i32) as u32)), v243);
																		(v276, v277, v278) = (v303, v308, v304);
																		break 'b59;
																	} else {
																		(v276, v277, v278) = (v242, v243, v244);
																		break 'b59;
																	}
																}
																v279 = bic_r(v254, v276);
																v280 = any(&v279);
																if v280 {
																	v459 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v279, splat64(a0 as u64), v207, v241);
																	v460 = bsl_r(v279, v459, v241);
																	(v240, v241, v242, v243, v244) = (v279, v460, v276, v277, v278);
																	continue 'l49;
																} else {
																	(v247, v248) = (v276, v278);
																	break 'b54;
																}
															} else {
																(v247, v248) = (v242, v244);
																break 'b54;
															}
														} else {
															(v247, v248) = (v242, v244);
															break 'b54;
														}
													}
													v249 = bic_r(v232, v247);
													v250 = bsl_r(v249, splat(4294967295u32 as u32), v248);
													v67 = v250;
													break 'b8;
												}
											} else {
												v67 = v231;
												break 'b8;
											}
										} else {
											v67 = v211;
											break 'b8;
										}
									} else {
										v67 = v203;
										break 'b8;
									}
								} else {
									v67 = v176;
									break 'b8;
								}
							} else {
								v67 = v167;
								break 'b8;
							}
						} else {
							v67 = v150;
							break 'b8;
						}
					} else {
						v67 = v133;
						break 'b8;
					}
				}
			} else {
				v67 = v75;
				break 'b8;
			}
		} else {
			v67 = v55;
			break 'b8;
		}
	}
	return v67;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d6e528dac847f92(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = (cx.fp as u64 + 20736);
			ib5c2f4212633805f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = (cx.fp as u64 + 64512);
			{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), [(v20 as u64); 16], &v1, 368);
			v25 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = (!a3);
							if v44 {
								v47 = lt64s(splat64(a4 as u64), v42);
								v48 = eq64(splat64(a4 as u64), v42);
								v53 = bsl_r(v38, ceq_r(orr_r(v47, and_r(v48, lt64s(splat64(a5 as u64), v43))), R([vdupq_n_u32(0); 1])), splat(if v44 { u32::MAX } else { 0 }));
								v56 = v53;
								break 'b11;
							} else {
								v56 = splat(if v44 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v57 = v56;
							v58 = and_r(v38, v57);
							v59 = bic_r(v38, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v62 = ceq_r(v31, splat(4294967295u32 as u32));
									v63 = v62;
									v64 = bic_r(v59, v63);
									v65 = any(&v64);
									if v65 {
										v72 = lt64s(v42, v32);
										v73 = eq64(v42, v32);
										v77 = bsl_r(v64, orr_r(v72, and_r(v73, lt64s(v43, v33))), v62);
										v80 = v77;
										break 'b17;
									} else {
										v80 = v62;
										break 'b17;
									}
								}
								v81 = v80;
								v82 = and_r(v59, v81);
								v83 = bsl_r(v82, v30, v31);
								v84 = bsl_w(v82, v42, v32);
								v85 = bsl_w(v82, v43, v33);
								(v68, v69, v70) = (v83, v84, v85);
								break 'b16;
							} else {
								(v68, v69, v70) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v87 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v88 = bsl_r(v38, v87, v30);
							(v29, v30, v31, v32, v33) = (v38, v88, v68, v69, v70);
							continue 'l4;
						} else {
							v27 = v68;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc1886fadbd79e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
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
				'b27: {
					ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dcd28752a55bab7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v107: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v98: R<1>;
	let mut v133: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v145: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v175: R<1>;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<1>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v19 = (l64(a0)[first(&v4)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v31 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v33 = cne_r(v31, splat(0u32 as u32));
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = add64(a1, splat64(24u64 as u64));
					v42 = lda_u64(v41, v34);
					v43 = add64(a1, splat64(32u64 as u64));
					v44 = lda_u64(v43, v34);
					v45 = ((-1i64 as i32) as i64);
					v46 = i6ca6a2b2987d38ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, v42, v44, splat64(v45 as u64), splat64(v45 as u64));
					(v54, v55, v56, v57) = (v34, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v58 = any(&v54);
						if v58 {
							v61 = clt_r(v55, v46);
							v62 = and_r(v54, v61);
							v63 = any(&v62);
							if v63 {
								'b19: {
									v66 = lda_u64(v41, v62);
									v67 = lda_u64(v43, v62);
									v68 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, v66, v67, splat64(v45 as u64), splat64(v45 as u64), v55);
									v69 = cne_r(v68, splat(4294967295u32 as u32));
									v70 = v69;
									v71 = and_r(v62, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u64(v41, v71);
										v76 = cat_w(v68, R([vdupq_n_u32(0); 1]));
										v77 = fla(cx.fp as u64 + 10240, 8);
										v78 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v71, a0, v75, v76, v77);
										v80 = bsl_r(v71, ceq_r(v78, splat(1u32 as u32)), v69);
										v83 = v80;
										break 'b19;
									} else {
										v83 = v69;
										break 'b19;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = fla(cx.fp as u64 + 10240, 8);
								v87 = ld64n((cx.fp as u64 + 10240) as u64);
								v90 = and_r(v83, eq64(v87, a2));
								v91 = and_r(v62, v90);
								v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v56);
								v93 = orr_r(v57, v91);
								v94 = bic_r(v62, v93);
								v95 = any(&v94);
								if v95 {
									v98 = bsl_r(v94, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v94, v98, v92, v93);
									continue 'l6;
								} else {
									(v49, v50) = (v93, v92);
									break 'b7;
								}
							} else {
								(v49, v50) = (v57, v56);
								break 'b7;
							}
						} else {
							(v49, v50) = (v57, v56);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v51 = bic_r(v4, v49);
			v52 = any(&v51);
			if v52 {
				(v103, v104, v105, v106) = (v51, splat(0u32 as u32), v49, v50);
				'l14: loop {
					'b22: {
						v107 = any(&v103);
						if v107 {
							v115 = lda_u32(add64(a1, splat64(52u64 as u64)), v103);
							v117 = clt_r(v104, v115);
							v118 = and_r(v103, v117);
							v119 = any(&v118);
							if v119 {
								'b28: {
									v126 = eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v104, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v127 = and_r(v118, v126);
									v128 = bic_r(v118, v127);
									v129 = bic_r(v128, v105);
									v130 = any(&v129);
									if v130 {
										v133 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v129, a0, a1, v104);
										(v141, v142, v143, v144) = (v129, splat(0u32 as u32), v106, v105);
										'l27: loop {
											v145 = any(&v141);
											if v145 {
												v148 = clt_r(v142, v133);
												v149 = and_r(v141, v148);
												v150 = any(&v149);
												if v150 {
													v153 = fla(cx.fp as u64 + 10240, 8);
													v154 = (words1(v142)[first(&v149)] as u32);
													v155 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v149, a0, a1, v104, v154, v153);
													v156 = ceq_r(v155, splat(1u32 as u32));
													v157 = v156;
													v158 = and_r(v149, v157);
													v159 = ld64n((cx.fp as u64 + 10240) as u64);
													v162 = and_r(v156, eq64(v159, a2));
													v163 = and_r(v149, v162);
													v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v143);
													v165 = orr_r(v144, v163);
													v166 = bic_r(v149, v165);
													v167 = any(&v166);
													if v167 {
														v171 = bsl_r(v166, add_r(v142, splat(1u32 as u32)), v142);
														(v141, v142, v143, v144) = (v166, v171, v164, v165);
														continue 'l27;
													} else {
														(v136, v137) = (v165, v164);
														break 'b28;
													}
												} else {
													(v136, v137) = (v144, v143);
													break 'b28;
												}
											} else {
												(v136, v137) = (v144, v143);
												break 'b28;
											}
										}
									} else {
										(v136, v137) = (v105, v106);
										break 'b28;
									}
								}
								v138 = bic_r(v118, v136);
								v139 = any(&v138);
								if v139 {
									v175 = bsl_r(v138, add_r(v104, splat(1u32 as u32)), v104);
									(v103, v104, v105, v106) = (v138, v175, v136, v137);
									continue 'l14;
								} else {
									(v109, v110) = (v136, v137);
									break 'b22;
								}
							} else {
								(v109, v110) = (v105, v106);
								break 'b22;
							}
						} else {
							(v109, v110) = (v105, v106);
							break 'b22;
						}
					}
					v111 = bic_r(v51, v109);
					v112 = bsl_r(v111, splat(if false { u32::MAX } else { 0 }), v110);
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = i61bfca35e7a717c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e15ea31eec3dfdb(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: bool;
	let mut v33: u32;
	v1 = k;
	v12 = (l64(a1)[first(&v1)] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = any(&v15);
	if v16 {
		if ((a6 < a7)) {
			v22 = a6;
			'l5: loop {
				v24 = id9c5274c156f3fd8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v22 as u32), splat(1u32 as u32));
				v27 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, splat(a2 as u32), (lo::<1, 2>(v24)), splat(a5 as u32));
				i17a641285f8102fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v27, 1u64);
				v29 = any(&v1);
				if v29 {
					v33 = v22.wrapping_add(1u32);
					if v29 {
						if ((v33 < a7)) {
							v22 = v33;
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
		i536a9d4f6af8e2ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e4750cc3f51e36b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v57: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v86: u64;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	'b5: {
		v6 = k;
		v14 = clt_r(a2, splat(2u32 as u32));
		v15 = and_r(v6, v14);
		v16 = bic_r(v6, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = fla(cx.fp as u64 + 768, 16);
				v20 = fla(cx.fp as u64 + 7424, 16);
				{ let i = words1(iota(0)); stj_u64(v16, a1, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v23 = fla(cx.fp as u64 + 7432, 16);
				{ let i = words1(iota(0)); stj_u64(v16, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v26 = fla(cx.fp as u64 + 8192, 16);
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v28 = fla(cx.fp as u64 + 1792, 16);
				cpy(at((cx.fp as u64 + 1792), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				{ let i = words1(iota(0)); stj_u64(v16, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v16, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v35 = fla(cx.fp as u64 + 2304, 16);
				cpy(at((cx.fp as u64 + 2304), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v37 = fla(cx.fp as u64 + 1280, 16);
				v38 = (l64(v28)[first(&v16)] as u64);
				v40 = eq64(v28, splat64(v38 as u64));
				v41 = bic_r(v16, v40);
				v42 = (l64(v35)[first(&v16)] as u64);
				v44 = eq64(v35, splat64(v42 as u64));
				v45 = bic_r(v16, v44);
				v46 = orr_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v28, v35);
					v53 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b6;
				} else {
					if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v38, v42);
					v57 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), [(v57 as u64); 16], &v16, 16);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 1280), iota(0), 16), &v16, 16);
				v61 = fla(cx.fp as u64 + 776, 16);
				v62 = ld_u64(((cx.fp as u64 + 776)) as *const u8, iota(0), 16);
				v63 = lt64s(v62, splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u64(v16, splat64(0u64 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v16, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v67 = fla(cx.fp as u64 + 4096, 16);
				cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v69 = fla(cx.fp as u64 + 3584, 16);
				v70 = (l64(v67)[first(&v16)] as u64);
				v72 = eq64(v67, splat64(v70 as u64));
				v73 = bic_r(v16, v72);
				v74 = (l64(v19)[first(&v16)] as u64);
				v76 = eq64(v19, splat64(v74 as u64));
				v77 = bic_r(v16, v76);
				v78 = orr_r(v73, v77);
				v79 = any(&v78);
				if v79 {
					i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v67, v19);
					v82 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b9;
				} else {
					if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v70, v74);
					v86 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), [(v86 as u64); 16], &v16, 16);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 16), at((cx.fp as u64 + 3584), iota(0), 16), &v16, 16);
			v90 = fla(cx.fp as u64 + 7936, 16);
			cpy(at((cx.fp as u64 + 7936), iota(0), 16), at((cx.fp as u64 + 768), iota(0), 16), &v16, 16);
			v92 = fla(cx.fp as u64 + 8448, 16);
			v93 = v63;
			v94 = and_r(v16, v93);
			v95 = bic_r(v16, v93);
			v96 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 16);
			v97 = ld_u64(((cx.fp as u64 + 7936)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v16, bsl_w(v95, v97, v96), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v100 = fla(cx.fp as u64 + 8456, 16);
			v101 = ld_u64(((cx.fp as u64 + 7432)) as *const u8, iota(0), 16);
			v102 = fla(cx.fp as u64 + 7944, 16);
			v103 = ld_u64(((cx.fp as u64 + 7944)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v16, bsl_w(v95, v103, v101), |j| (((cx.fp as u64 + 8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v106 = fla(cx.fp as u64 + 9216, 16);
			cpy(at((cx.fp as u64 + 9216), iota(0), 16), at((cx.fp as u64 + 8448), iota(0), 16), &v16, 16);
			v108 = fla(cx.fp as u64 + 3072, 16);
			cpy(at((cx.fp as u64 + 3072), iota(0), 16), at((cx.fp as u64 + 9216), iota(0), 16), &v16, 16);
			cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 3072), iota(0), 16), &v16, 16);
			v112 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v113 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v114 = shl64(v113, (16u64 as u32) % 64);
			v115 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v116 = shr64(v115, (48u64 as u32) % 64);
			v118 = shl64(bsl_w(v16, { let w0 = l64(v116); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v120 = orr_r(v118, shr64(v114, (32u64 as u32) % 64));
			v121 = bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v123 = shl64(bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v126 = orr_r(v123, and_r(v114, splat64(((4294967295u32 as u64)) as u64)));
			v127 = shl64(v121, (32u64 as u32) % 64);
			v129 = orr_r(v127, bsl_w(v16, { let w0 = l64(v126); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v131 = sub64(splat64(0u64 as u64), v129);
			v134 = bsl_w(v16, bsl_w(v95, v129, v131), splat64((0i64 as i64) as u64));
			v50 = v134;
			break 'b5;
		} else {
			v50 = splat64((0i64 as i64) as u64);
			break 'b5;
		}
	}
	return v50;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e6d23614cb83cd9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

