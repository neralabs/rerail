//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ae1e8ab607a4f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = ibd7d19b55ae52e16(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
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

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fd2ee25318af44(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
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
				v34 = fla(cx.fp as u64 + 6400, 368);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v37 = fla(cx.fp as u64 + 18176, 368);
				v38 = any(&v21);
				if v38 {
					i73e33c2777530e8a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v36);
					v45 = fla(cx.fp as u64 + 61440, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
					break 'b6;
				} else {
					i97853730c3efdf28(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18, a1, 0u32, v36);
					v49 = fla(cx.fp as u64 + 61440, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v3, 368);
			v53 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v34);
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
											v95 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v91, a0, a1, v56, v75);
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
										v110 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(4u32 as u32));
										sta_u32(a3, v85, (lo::<1, 2>(v110)));
										v113 = add64(a3, splat64(4u64 as u64));
										v114 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(5u32 as u32));
										sta_u32(v113, v85, (lo::<1, 2>(v114)));
										v117 = add64(a3, splat64(8u64 as u64));
										v118 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, a0, a1, v56, splat(6u32 as u32));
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
									v130 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v127, v34);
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
			v40 = i4a0220cafa7cd9b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, v22, v27);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fdca177f4f361a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i0d0fa72f674712f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840fc2dd7384d439(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla(cx.fp as u64 + 512, 24);
	zro(at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 520, 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = iec4c8587c399e88e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 524, 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i8b0021e987931ea1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 528, 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1536, 24);
	cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	return ;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8425b1bca1812f11(cx: Cx) {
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
	i821a7f1f28c5c4d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8431cee43ff8cea3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = i632a3e29f540fe4c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8487a996847a1b2f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v214: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v23 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v35 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v38 = fla(cx.fp as u64 + 11264, 4);
		v39 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, v38);
		v40 = add64(a1, splat64(16u64 as u64));
		v41 = lda_u64(v40, v3);
		v42 = add64(a1, splat64(56u64 as u64));
		v43 = lda_u32(v42, v3);
		v44 = add_r(v43, splat(1448u32 as u32));
		v49 = lda_u32(add64(v41, cat_w(add_r(v44, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = ceq_r(v49, v39);
		v51 = lda_u64(v40, v3);
		v52 = lda_u32(v42, v3);
		v53 = add_r(v52, splat(936u32 as u32));
		v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v59 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v60 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
		v61 = v60;
		v62 = and_r(v3, v61);
		v63 = any(&v62);
		if v63 {
			v65 = i8c16680285e2643e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v62, a0, a1, a2);
			v66 = lda_u64(a1, v62);
			v68 = lda_u32(add64(v66, splat64(424u64 as u64)), v62);
			v71 = bsl_r(v62, eq64(v65, cat_w(v68, R([vdupq_n_u32(0); 1]))), v60);
			v74 = v71;
			break 'b3;
		} else {
			v74 = v60;
			break 'b3;
		}
	}
	'b6: {
		v75 = v74;
		v76 = and_r(v3, v75);
		v77 = any(&v76);
		if v77 {
			{ let i = words1(iota(0)); stj_u32(v76, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v80 = v50;
			v81 = and_r(v76, v80);
			v82 = bic_r(v76, v80);
			v84 = lt64(v58, splat64(65536u64 as u64));
			v85 = bic_r(v81, v84);
			{ let i = words1(iota(0)); stj_u64(v76, bsl_w(v82, splat64(65536u64 as u64), bsl_w(v85, splat64(65536u64 as u64), v58)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v76, orr_r(bsl_r(v82, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v76, v92, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v94 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v76, 48);
			v98 = v76;
			break 'b6;
		} else {
			v98 = v15;
			break 'b6;
		}
	}
	v99 = bic_r(v3, v98);
	v100 = any(&v99);
	if v100 {
		'b11: {
			v102 = fla(cx.fp as u64 + 12544, 4);
			v103 = fla(cx.fp as u64 + 12800, 4);
			v104 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v99, a0, a1, a2, v102, v103);
			v105 = ceq_r(v104, splat(4294967295u32 as u32));
			v106 = v105;
			v107 = and_r(v99, v106);
			v108 = any(&v107);
			if v108 {
				v111 = lda_u64(a1, v107);
				v112 = iec66d1203fb6f656(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v113 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v114 = if8e659a83e534253(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, v111, v112, v113);
				v116 = bsl_r(v107, cne_r(v114, splat(4294967295u32 as u32)), v105);
				v119 = v116;
				break 'b11;
			} else {
				v119 = v105;
				break 'b11;
			}
		}
		v120 = v119;
		v121 = and_r(v99, v120);
		v122 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v121, 48);
		v124 = orr_r(v98, v121);
		v125 = bic_r(v99, v124);
		v126 = any(&v125);
		if v126 {
			'b18: {
				v128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v125, v130);
				v132 = bic_r(v125, v130);
				v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(16 * r))));
				v135 = bsl_r(v132, v134, v133);
				v136 = fla(cx.fp as u64 + 11520, 4);
				v137 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, v37, v39, v136);
				{ let i = words1(iota(0)); stj_u32(v125, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v139 = i43efed88dc229c2b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
				v143 = id87c3e4dc6f87ae5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, v137, v141, add64(v23, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v125, v143, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v145 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, a1, a2);
				v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
				v148 = and_r(v125, v147);
				v149 = any(&v148);
				if v149 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v148, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v148, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v154 = v50;
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v164 = lt64(v58, splat64(65536u64 as u64));
							v165 = bic_r(v155, v164);
							{ let i = words1(iota(0)); stj_u64(v155, bsl_w(v165, splat64(65536u64 as u64), v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v155, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v171 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v148, orr_r(v171, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v174 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v148, v174, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v148, 48);
					v177 = orr_r(v124, v148);
					v159 = v177;
					break 'b18;
				} else {
					v159 = v124;
					break 'b18;
				}
			}
			v160 = bic_r(v125, v159);
			v161 = any(&v160);
			if v161 {
				'b26: {
					v179 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v180 = fla(cx.fp as u64 + 13568, 4);
					v181 = ia419b438d294804d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v160, a0, a1, a2, v135, v39, v179, v180);
					v182 = v50;
					v183 = bic_r(v160, v182);
					{ let i = words1(iota(0)); stj_u64(v160, bsl_w(v183, v181, v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v160, bsl_r(v183, v186, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v189 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v191 = cne_r(v189, splat(0u32 as u32));
					v192 = and_r(v160, v191);
					v193 = any(&v192);
					if v193 {
						'b27: {
							v196 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v198 = lt64(splat64(65536u64 as u64), v196);
							v199 = and_r(v192, v198);
							v200 = any(&v199);
							if v200 {
								{ let i = words1(iota(0)); stj_u64(v199, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v214 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v192, orr_r(v214, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v203 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v160, v203, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v207 = cne_r(v205, splat(0u32 as u32));
					v208 = bic_r(v160, v207);
					v209 = any(&v208);
					if v209 {
						v218 = i8e4153074fa5f89c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v208, a0, a1, a2, a3, v181);
						v219 = bsl_w(v208, v218, splat64(18446744073709551615u64 as u64));
						v222 = v219;
						break 'b30;
					} else {
						v222 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v224 = ne64(v222, splat64(18446744073709551615u64 as u64));
					v225 = and_r(v160, v224);
					v226 = any(&v225);
					if v226 {
						{ let i = words1(iota(0)); stj_u64(v225, v222, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v160, 48);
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
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i848ba21cdbd3d76e(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, splat64(a0 as u64), v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84e2c292618e1c44(cx: Cx) {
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
	ia0440d4b69bf6ea6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85083f27229e644e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853d5af3416d6dd6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v32, a3, 1u32);
			v34 = lo::<1, 2>(v33);
			v39 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = clt_r(v34, v39);
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				v50 = sub_r(v34, v39);
				v55 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v43);
				v57 = add_r(v39, mul_r(v50, v55));
				v58 = i0927504ebd372922(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v43, a0, a1, a2, 0u32, a3);
				v60 = bsl_r(v43, add_r(v57, v58), v34);
				v48 = v60;
				break 'b5;
			} else {
				v48 = v34;
				break 'b5;
			}
		} else {
			v46 = i00deac1d11b3c313(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i854b6550eb610b64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v146: u32;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v164: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: u32;
	let mut v197: u32;
	let mut v179: u32;
	let mut v205: u32;
	let mut v200: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v218: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u32;
	let mut v301: u32;
	let mut v305: u32;
	let mut v287: u32;
	let mut v313: u32;
	let mut v308: u32;
	let mut v315: u32;
	let mut v316: u64;
	let mut v317: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v326: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v336: u64;
	let mut v349: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: u32;
	let mut v359: u32;
	let mut v341: u32;
	let mut v367: u32;
	let mut v362: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v380: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v390: u64;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v395: u32;
	let mut v421: u32;
	let mut v416: u32;
	let mut v423: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v434: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v440: u64;
	let mut v441: u32;
	let mut v442: u64;
	let mut v444: u64;
	let mut v457: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v461: u32;
	let mut v463: u32;
	let mut v467: u32;
	let mut v449: u32;
	let mut v475: u32;
	let mut v470: u32;
	let mut v477: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v488: u32;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v494: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v498: u64;
	let mut v511: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v503: u32;
	let mut v524: u32;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v537: u32;
	let mut v540: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v543: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v547: u64;
	let mut v552: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64 + 7936);
	v68 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64 + 37888);
	{ let f = [(v70 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v13, v112);
		v114 = bic_r(v13, v113);
		v115 = any(&v114);
		if v115 {
			'b15: {
				v126 = v84.wrapping_add(16u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v127.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v133 = v81.wrapping_add(52u64);
						v134 = (((v133 as u64)) as *const u32).read_unaligned();
						v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v134);
						v137 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v139 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v143 = v137.wrapping_add(128u32.wrapping_mul(v139.wrapping_mul(8u32).wrapping_add(0u32)));
						if v115 {
							v151 = 0u32;
							'l16: loop {
								v153 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v153);
								v155 = 4u32.wrapping_mul(v151);
								v158 = v154.wrapping_add(((344u32.wrapping_add(v155) as u64)));
								v159 = (((v133 as u64)) as *const u32).read_unaligned();
								v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v159);
								v164 = (((v160.wrapping_add(((v143.wrapping_add(v155) as u64))) as u64)) as *const u32).read_unaligned();
								(((v158 as u64)) as *mut u32).write_unaligned(v164);
								if v115 {
									v179 = v151.wrapping_add(1u32);
									if v115 {
										if ((v179 < 32u32)) {
											v151 = v179;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v167 = v81.wrapping_add(20u64);
					v168 = (((v167 as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v168);
					v170 = (((v67 as u64)) as *const u64).read_unaligned();
					v171 = (((v167 as u64)) as *const u32).read_unaligned();
					v172 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v170, v171);
					v174 = (((v172.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v169, v174);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v146 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v146.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v187 = v81.wrapping_add(52u64);
						v188 = (((v187 as u64)) as *const u32).read_unaligned();
						v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v188);
						v191 = (((v189.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v193 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v197 = v191.wrapping_add(128u32.wrapping_mul(v193.wrapping_mul(8u32).wrapping_add(1u32)));
						if v115 {
							v205 = 0u32;
							'l27: loop {
								v207 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v208 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v207);
								v209 = 4u32.wrapping_mul(v205);
								v212 = v208.wrapping_add(((344u32.wrapping_add(v209) as u64)));
								v213 = (((v187 as u64)) as *const u32).read_unaligned();
								v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v213);
								v218 = (((v214.wrapping_add(((v197.wrapping_add(v209) as u64))) as u64)) as *const u32).read_unaligned();
								(((v212 as u64)) as *mut u32).write_unaligned(v218);
								if v115 {
									v233 = v205.wrapping_add(1u32);
									if v115 {
										if ((v233 < 32u32)) {
											v205 = v233;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v221 = v81.wrapping_add(24u64);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v222);
					v224 = (((v67 as u64)) as *const u64).read_unaligned();
					v225 = (((v221 as u64)) as *const u32).read_unaligned();
					v226 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v224, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v223, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v200 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v200.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v81.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v115 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v115 {
									v287 = v259.wrapping_add(1u32);
									if v115 {
										if ((v287 < 32u32)) {
											v259 = v287;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v275 = v81.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v276);
					v278 = (((v67 as u64)) as *const u64).read_unaligned();
					v279 = (((v275 as u64)) as *const u32).read_unaligned();
					v280 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v278, v279);
					v282 = (((v280.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v277, v282);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v295 = v81.wrapping_add(52u64);
						v296 = (((v295 as u64)) as *const u32).read_unaligned();
						v297 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v296);
						v299 = (((v297.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v301 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v305 = v299.wrapping_add(128u32.wrapping_mul(v301.wrapping_mul(8u32).wrapping_add(3u32)));
						if v115 {
							v313 = 0u32;
							'l53: loop {
								v315 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v316 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v315);
								v317 = 4u32.wrapping_mul(v313);
								v320 = v316.wrapping_add(((344u32.wrapping_add(v317) as u64)));
								v321 = (((v295 as u64)) as *const u32).read_unaligned();
								v322 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v321);
								v326 = (((v322.wrapping_add(((v305.wrapping_add(v317) as u64))) as u64)) as *const u32).read_unaligned();
								(((v320 as u64)) as *mut u32).write_unaligned(v326);
								if v115 {
									v341 = v313.wrapping_add(1u32);
									if v115 {
										if ((v341 < 32u32)) {
											v313 = v341;
											continue 'l53;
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
						} else {
							break 'b54;
						}
					}
					v329 = v81.wrapping_add(32u64);
					v330 = (((v329 as u64)) as *const u32).read_unaligned();
					v331 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v330);
					v332 = (((v67 as u64)) as *const u64).read_unaligned();
					v333 = (((v329 as u64)) as *const u32).read_unaligned();
					v334 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v332, v333);
					v336 = (((v334.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v331, v336);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v308 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v349 = v81.wrapping_add(52u64);
						v350 = (((v349 as u64)) as *const u32).read_unaligned();
						v351 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v350);
						v353 = (((v351.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v355 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v359 = v353.wrapping_add(128u32.wrapping_mul(v355.wrapping_mul(8u32).wrapping_add(4u32)));
						if v115 {
							v367 = 0u32;
							'l66: loop {
								v369 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v370 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v369);
								v371 = 4u32.wrapping_mul(v367);
								v374 = v370.wrapping_add(((344u32.wrapping_add(v371) as u64)));
								v375 = (((v349 as u64)) as *const u32).read_unaligned();
								v376 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v375);
								v380 = (((v376.wrapping_add(((v359.wrapping_add(v371) as u64))) as u64)) as *const u32).read_unaligned();
								(((v374 as u64)) as *mut u32).write_unaligned(v380);
								if v115 {
									v395 = v367.wrapping_add(1u32);
									if v115 {
										if ((v395 < 32u32)) {
											v367 = v395;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v383 = v81.wrapping_add(36u64);
					v384 = (((v383 as u64)) as *const u32).read_unaligned();
					v385 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v384);
					v386 = (((v67 as u64)) as *const u64).read_unaligned();
					v387 = (((v383 as u64)) as *const u32).read_unaligned();
					v388 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v386, v387);
					v390 = (((v388.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v385, v390);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v362 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v362.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v403 = v81.wrapping_add(52u64);
						v404 = (((v403 as u64)) as *const u32).read_unaligned();
						v405 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v404);
						v407 = (((v405.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v409 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v413 = v407.wrapping_add(128u32.wrapping_mul(v409.wrapping_mul(8u32).wrapping_add(5u32)));
						if v115 {
							v421 = 0u32;
							'l79: loop {
								v423 = (((v81.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v424 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v423);
								v425 = 4u32.wrapping_mul(v421);
								v428 = v424.wrapping_add(((344u32.wrapping_add(v425) as u64)));
								v429 = (((v403 as u64)) as *const u32).read_unaligned();
								v430 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v429);
								v434 = (((v430.wrapping_add(((v413.wrapping_add(v425) as u64))) as u64)) as *const u32).read_unaligned();
								(((v428 as u64)) as *mut u32).write_unaligned(v434);
								if v115 {
									v449 = v421.wrapping_add(1u32);
									if v115 {
										if ((v449 < 32u32)) {
											v421 = v449;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v437 = v81.wrapping_add(40u64);
					v438 = (((v437 as u64)) as *const u32).read_unaligned();
					v439 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v438);
					v440 = (((v67 as u64)) as *const u64).read_unaligned();
					v441 = (((v437 as u64)) as *const u32).read_unaligned();
					v442 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v440, v441);
					v444 = (((v442.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v439, v444);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v416 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v416.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v457 = v81.wrapping_add(52u64);
						v458 = (((v457 as u64)) as *const u32).read_unaligned();
						v459 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v458);
						v461 = (((v459.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v463 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v467 = v461.wrapping_add(128u32.wrapping_mul(v463.wrapping_mul(8u32).wrapping_add(6u32)));
						if v115 {
							v475 = 0u32;
							'l92: loop {
								v477 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v478 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v477);
								v479 = 4u32.wrapping_mul(v475);
								v482 = v478.wrapping_add(((344u32.wrapping_add(v479) as u64)));
								v483 = (((v457 as u64)) as *const u32).read_unaligned();
								v484 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v483);
								v488 = (((v484.wrapping_add(((v467.wrapping_add(v479) as u64))) as u64)) as *const u32).read_unaligned();
								(((v482 as u64)) as *mut u32).write_unaligned(v488);
								if v115 {
									v503 = v475.wrapping_add(1u32);
									if v115 {
										if ((v503 < 32u32)) {
											v475 = v503;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v491 = v81.wrapping_add(44u64);
					v492 = (((v491 as u64)) as *const u32).read_unaligned();
					v493 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v492);
					v494 = (((v67 as u64)) as *const u64).read_unaligned();
					v495 = (((v491 as u64)) as *const u32).read_unaligned();
					v496 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v494, v495);
					v498 = (((v496.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v493, v498);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v470 = (((v126 as u64)) as *const u32).read_unaligned();
			if ((((v470.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v511 = v81.wrapping_add(52u64);
					v512 = (((v511 as u64)) as *const u32).read_unaligned();
					v513 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v512);
					v515 = (((v513.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v517 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v521 = v515.wrapping_add(128u32.wrapping_mul(v517.wrapping_mul(8u32).wrapping_add(7u32)));
					if v115 {
						v524 = 0u32;
						'l104: loop {
							v526 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v527 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v526);
							v528 = 4u32.wrapping_mul(v524);
							v531 = v527.wrapping_add(((344u32.wrapping_add(v528) as u64)));
							v532 = (((v511 as u64)) as *const u32).read_unaligned();
							v533 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v532);
							v537 = (((v533.wrapping_add(((v521.wrapping_add(v528) as u64))) as u64)) as *const u32).read_unaligned();
							(((v531 as u64)) as *mut u32).write_unaligned(v537);
							if v115 {
								v552 = v524.wrapping_add(1u32);
								if v115 {
									if ((v552 < 32u32)) {
										v524 = v552;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v540 = v81.wrapping_add(48u64);
				v541 = (((v540 as u64)) as *const u32).read_unaligned();
				v542 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v541);
				v543 = (((v67 as u64)) as *const u64).read_unaligned();
				v544 = (((v540 as u64)) as *const u32).read_unaligned();
				v545 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v543, v544);
				v547 = (((v545.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v542, v547);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i855df1d7a3364b40(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
					v41 = i408e56687ce13d22(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = id5e4423cb0ac3a96(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = iec4c8587c399e88e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i858c27fa546fc02c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	v3 = k;
	v17 = (l64(a0)[first(&v3)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v3, v19);
	v21 = (l64(a1)[first(&v3)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v3, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v3)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v3, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(220u64 as u64));
		v34 = lda_u32(v33, v3);
		v35 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = add64(a0, splat64(184u64 as u64));
		v37 = lda_u64(v36, v3);
		v38 = id90f440689611602(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v37, v35);
		v39 = lda_u32(v33, v3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v39, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v46, v47) = (v3, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v48 = any(&v46);
				if v48 {
					v71 = clt_r(v47, v42);
					v72 = and_r(v46, v71);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, mul_r(v47, splat(2u32 as u32)), v47);
						(v46, v47) = (v72, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v50 = add64(a2, splat64(232u64 as u64));
				v51 = lda_u64(v36, v3);
				v52 = lda_u32(v33, v3);
				v54 = i320c2248816631ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v50, v51, v38, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v52); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
				v55 = i0e6d23614cb83cd9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v54);
				v56 = lda_u64(v36, v3);
				v57 = mul_r(v35, v47);
				v59 = lo::<1, 2>(shr64(v54, (32u64 as u32) % 64));
				v63 = ib13741379c335adb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v56, v47, add_r(v57, and_r(v59, sub_r(v47, splat(1u32 as u32)))));
				v64 = lo::<1, 2>(v55);
				v66 = cne_r(v64, splat(0u32 as u32));
				v67 = and_r(v3, v66);
				v68 = any(&v67);
				if v68 {
					{ let a = l64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1])))); let xs = words1(v64); let ys = [0; 16]; let b = bits(&v67); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b11;
				} else {
					break 'b11;
				}
			}
			v86 = lo::<1, 2>(shr64(v55, (32u64 as u32) % 64));
			v88 = cne_r(v86, splat(0u32 as u32));
			v89 = and_r(v3, v88);
			v90 = any(&v89);
			if v90 {
				{ let a = l64(add64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v86); let ys = [0; 16]; let b = bits(&v89); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	} else {
		i0a76ef282d87887c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, v21, v26, a3);
		return ;
	}
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85b40a498a07d9c1(cx: Cx) {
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
	i79f0f0f4748738c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85b5da7f7a59f84b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i27d51601fa0ed6d3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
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

/// `wv_xprobe`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8603e9ba6286fe03(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v15);
				v43 = clt_r(v16, v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = iab15371d32a369ec(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v47, v52, a2, v16);
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = (words1(v16)[first(&v56)] as u32);
							v61 = i3386309e32999232(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v56, a0, a1, v60);
							v63 = bsl_r(v56, ceq_r(v61, R([vdupq_n_u32(0); 1])), v54);
							v66 = v63;
							break 'b11;
						} else {
							v66 = v54;
							break 'b11;
						}
					}
					'b17: {
						v67 = v66;
						v68 = and_r(v47, v67);
						v69 = bic_r(v47, v68);
						v70 = any(&v69);
						if v70 {
							'b18: {
								v73 = ceq_r(v17, splat(0u32 as u32));
								v74 = and_r(v69, v73);
								v75 = bic_r(v69, v73);
								v76 = any(&v74);
								if v76 {
									v85 = bsl_r(v74, v53, v18);
									v86 = (words1(v16)[first(&v74)] as u32);
									v87 = ia7266bc5dcf069a9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v74, a0, a1, v86);
									v88 = bsl_w(v74, v87, v19);
									(v91, v92) = (v85, v88);
									break 'b18;
								} else {
									(v91, v92) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v93 = any(&v75);
								if v93 {
									v95 = bsl_r(v75, v53, v20);
									v96 = (words1(v16)[first(&v75)] as u32);
									v97 = ia7266bc5dcf069a9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v75, a0, a1, v96);
									v98 = bsl_w(v75, v97, v21);
									(v101, v102) = (v95, v98);
									break 'b23;
								} else {
									(v101, v102) = (v20, v21);
									break 'b23;
								}
							}
							v104 = bsl_r(v69, add_r(v17, splat(1u32 as u32)), v17);
							(v79, v80, v81, v82, v83) = (v104, v91, v92, v101, v102);
							break 'b17;
						} else {
							(v79, v80, v81, v82, v83) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v107 = bsl_r(v47, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v107, v79, v80, v81, v82, v83);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v79, v80, v82, v81, v83);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 11008, 368);
			v30 = fla(cx.fp as u64 + 22784, 368);
			v31 = (l64(a0)[first(&v2)] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
				v111 = fla(cx.fp as u64 + 64512, 368);
				cpy(at((cx.fp as u64 + 22784), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v2, 368);
				break 'b12;
			} else {
				i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, v31, a3);
				v115 = fla(cx.fp as u64 + 64512, 368);
				cpy(at((cx.fp as u64 + 22784), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v2, 368);
				break 'b12;
			}
		}
		cpy(at((cx.fp as u64 + 11008), iota(0), 368), at((cx.fp as u64 + 22784), iota(0), 368), &v2, 368);
		v119 = fla(cx.fp as u64 + 11312, 368);
		{ let i = words1(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64 + 11312)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v121 = fla(cx.fp as u64 + 11288, 368);
		v122 = cat_w(v25, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v122, shl64(cat_w(v26, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11288)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v127 = fla(cx.fp as u64 + 11272, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v27, |j| (((cx.fp as u64 + 11272)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v129 = fla(cx.fp as u64 + 11280, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v28, |j| (((cx.fp as u64 + 11280)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v131 = fla(cx.fp as u64 + 34816, 368);
		cpy(at((cx.fp as u64 + 34816), iota(0), 368), at((cx.fp as u64 + 11008), iota(0), 368), &v2, 368);
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8655145c568259d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v47: R<1>;
	let mut v59: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v130: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v204: R<2>;
	let mut v208: u64;
	let mut v212: u32;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v342: u64;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v353: bool;
	let mut v284: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: u32;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v378: u64;
	let mut v381: R<1>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v523: u32;
	let mut v527: R<1>;
	let mut v311: R<1>;
	let mut v333: R<1>;
	let mut v397: R<1>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v421: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v435: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v438: R<2>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v436: bool;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v521: R<1>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v478: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	v16 = k;
	v47 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64 + 7936);
	v75 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64 + 50176);
	{ let f = [(v77 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v75 as u64) as *mut u8, 176); }
	{ let f = [(v75 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v74 as u64) as *mut u8, 176); }
	v80 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(16u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v16, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v16, v119);
		v121 = bic_r(v16, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b15: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i348bbf6b7dbc10ae(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), v180, splat(v169 as u32));
					v182 = v150.wrapping_add(320u64);
					v183 = (((v182 as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = fla(cx.fp as u64 + 22784, 48);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = fla(cx.fp as u64 + 24320, 48);
					v194 = splat(if ((v188 == v188)) { u32::MAX } else { 0 });
					v195 = bic_r(v165, v194);
					v197 = splat(if ((v191 == v191)) { u32::MAX } else { 0 });
					v198 = bic_r(v165, v197);
					v199 = orr_r(v195, v198);
					v200 = any(&v199);
					if v200 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, splat64(v188 as u64), splat64(v191 as u64), 5u32, v171, 2u32);
						v204 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v165, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
						v208 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v208 as u64); 16], &v165, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v165, 48);
				v212 = (((v151 as u64)) as *const u32).read_unaligned();
				v216 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v212 as u32), v102), splat(2u32 as u32))));
				v219 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v216), 1);
				v220 = v219;
				v221 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
				v222 = cne_r(v221, splat(4294967295u32 as u32));
				v223 = ie1311c0603058baf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169, v171);
				v224 = ib07e2e6949f7fc3e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223);
				v225 = and_r(v224, splat(v184 as u32));
				(v227, v228, v229, v230, v231) = (v165, splat(0u32 as u32), v225, splat(if false { u32::MAX } else { 0 }), v47);
				'l16: loop {
					'b21: {
						v232 = any(&v227);
						if v232 {
							v238 = cle_r(v228, splat(v184 as u32));
							v239 = and_r(v227, v238);
							v240 = any(&v239);
							if v240 {
								'b26: {
									v243 = v150.wrapping_add(384u64);
									v244 = mul_r(splat(16u32 as u32), v229);
									v246 = add64(splat64(v243 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
									v247 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v239); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v249 = ceq_r(v247, splat(0u32 as u32));
									v250 = and_r(v239, v249);
									v251 = any(&v250);
									if v251 {
										v255 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v102, splat(1u32 as u32))); let b = bits(&v250); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v256 = bsl_r(v250, v255, v247);
										v259 = v256;
										break 'b26;
									} else {
										v259 = v247;
										break 'b26;
									}
								}
								'b33: {
									v261 = ceq_r(v259, splat(0u32 as u32));
									v262 = and_r(v239, v261);
									v263 = any(&v262);
									if v263 {
										v265 = bsl_r(v262, splat(if true { u32::MAX } else { 0 }), v230);
										v266 = (((v182 as u64)) as *const u32).read_unaligned();
										v268 = 384u32.wrapping_add(16u32.wrapping_mul(v266));
										v270 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v271 = 8u32.wrapping_mul(v270);
										v273 = add_r(splat(v268 as u32), mul_r(splat(v271 as u32), v229));
										(v282, v283) = (v262, splat(0u32 as u32));
										'l32: loop {
											'b45: {
												v284 = any(&v282);
												if v284 {
													v289 = add_r(v181, splat(8u32 as u32));
													v292 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v282, v289), 1);
													v294 = clt_r(v283, v292);
													v295 = and_r(v282, v294);
													v296 = any(&v295);
													if v296 {
														v300 = add_r(v273, mul_r(splat(8u32 as u32), v283));
														v302 = add64(splat64(v150 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
														v303 = (words1(v283)[first(&v295)] as u32);
														v304 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v295, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v303);
														{ let i = words1(v300); stj_u64(v295, v304, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v306 = bic_r(v295, v164);
														v307 = any(&v306);
														if v307 {
															v311 = bsl_r(v306, add_r(v283, splat(1u32 as u32)), v283);
															(v282, v283) = (v306, v311);
															continue 'l32;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v286 = bic_r(v262, v164);
											v287 = orr_r(v231, v286);
											(v276, v277) = (v287, v265);
											break 'b33;
										}
									} else {
										(v276, v277) = (v231, v230);
										break 'b33;
									}
								}
								'b46: {
									v278 = bic_r(v239, v276);
									v279 = bic_r(v278, v164);
									v280 = any(&v279);
									if v280 {
										v315 = i0cea95ab0770810d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v279, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223, sub_r(v259, splat(1u32 as u32)), v169, v171);
										v316 = v315;
										v317 = and_r(v279, v316);
										v318 = orr_r(v276, v317);
										v319 = bic_r(v279, v318);
										v320 = bic_r(v319, v164);
										v323 = bsl_r(v320, and_r(add_r(v229, splat(1u32 as u32)), splat(v184 as u32)), v229);
										(v326, v327) = (v318, v323);
										break 'b46;
									} else {
										(v326, v327) = (v276, v229);
										break 'b46;
									}
								}
								v328 = bic_r(v239, v326);
								v329 = bic_r(v328, v164);
								v330 = any(&v329);
								if v330 {
									v333 = bsl_r(v329, add_r(v228, splat(1u32 as u32)), v228);
									(v227, v228, v229, v230, v231) = (v329, v333, v327, v277, v326);
									continue 'l16;
								} else {
									(v234, v235) = (v327, v277);
									break 'b21;
								}
							} else {
								(v234, v235) = (v229, v230);
								break 'b21;
							}
						} else {
							(v234, v235) = (v229, v230);
							break 'b21;
						}
					}
					if v166 {
						'b31: {
							v336 = v222;
							v337 = and_r(v165, v336);
							v338 = bic_r(v165, v336);
							v339 = any(&v337);
							if v339 {
								v342 = v150.wrapping_add(384u64);
								v345 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(1u32 as u32)));
								v347 = add64(splat64(v342 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v342 as u64)), v345, 1); let xs = words1(v220); let ys = [0; 16]; let b = bits(&v337); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v352 = v235;
								break 'b31;
							} else {
								v352 = splat(if v59 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b42: {
							v353 = any(&v338);
							if v353 {
								'b47: {
									v355 = and_r(v223, splat(2147483647u32 as u32));
									v357 = add_r(splat(v171.wrapping_mul(8u32) as u32), v355);
									v359 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v362 = add_r(add_r(splat(v359 as u32), mul_r(splat(128u32 as u32), v357)), splat(8u32 as u32));
									v365 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v338, v362), 1);
									v366 = cne_r(v365, splat(0u32 as u32));
									v367 = v366;
									v368 = and_r(v338, v367);
									v369 = any(&v368);
									if v369 {
										v378 = v150.wrapping_add(384u64);
										v381 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(2u32 as u32)));
										v383 = add64(splat64(v378 as u64), cat_w(v381, R([vdupq_n_u32(0); 1])));
										v384 = idc6904ece714d72b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v368, splat64(v74 as u64), splat64(v135 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102);
										{ let a = at(0u64.wrapping_add((v378 as u64)), v381, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v384)))); let ys = [0; 16]; let b = bits(&v368); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v391 = ceq_r(v235, R([vdupq_n_u32(0); 1]));
								v392 = and_r(v338, v391);
								v393 = bic_r(v338, v391);
								v394 = bsl_r(v392, splat(if false { u32::MAX } else { 0 }), v352);
								v395 = any(&v393);
								if v395 {
									'b60: {
										v397 = and_r(v393, v367);
										v398 = fla(cx.fp as u64 + 22816, 48);
										v399 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v402 = and_r(v366, cne_r(v399, splat(0u32 as u32)));
										v403 = and_r(v393, v402);
										v404 = bic_r(v393, v402);
										v405 = any(&v403);
										if v405 {
											v408 = fla(cx.fp as u64 + 27904, 128);
											v409 = ifd06e5efc5d116e3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v408);
											v410 = i4b735f8d4fe0bfc0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v144 as u64), v185, v355, v408, v409);
											v412 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v413 = and_r(v403, v412);
											v414 = bic_r(v403, v412);
											v415 = ceq_r(v410, splat(0u32 as u32));
											v416 = bsl_r(v413, v415, v394);
											v417 = any(&v414);
											if v417 {
												'b67: {
													v423 = v415;
													v424 = and_r(v414, v423);
													v425 = bic_r(v414, v423);
													v426 = any(&v424);
													if v426 {
														'b70: {
															v429 = ceq_r(v172, splat(4294967295u32 as u32));
															v430 = v429;
															v431 = bic_r(v424, v430);
															v432 = any(&v431);
															if v432 {
																v438 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 16], &v431, 176);
																v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
																v446 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v431, v443), 1);
																v447 = iea19cbff11a7a983(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v431, v438, splat64(v150 as u64), v234, v409, v446);
																v449 = bsl_r(v431, ceq_r(v447, splat(4294967295u32 as u32)), v429);
																v452 = v449;
																break 'b70;
															} else {
																v452 = v429;
																break 'b70;
															}
														}
														v453 = bsl_r(v424, v452, v416);
														v435 = v453;
														break 'b67;
													} else {
														v435 = v416;
														break 'b67;
													}
												}
												v436 = any(&v425);
												if v436 {
													'b76: {
														v456 = ceq_r(and_r(v410, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v457 = v456;
														v458 = and_r(v425, v457);
														v459 = any(&v458);
														if v459 {
															v462 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 16], &v458, 176);
															v464 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v458, 48);
															v466 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v467 = fla(cx.fp as u64 + 38936, 48);
															v468 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v473 = lda_u32(add64(v466, mul64(cat_w(add_r(v468, v355), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v458);
															v474 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v458, v462, v473);
															v476 = sub_r(and_r(v410, splat(268435455u32 as u32)), splat(1u32 as u32));
															v478 = lda_u64(add64(v474, splat64(600u64 as u64)), v458);
															v484 = lda_u32(add64(v474, add64(v478, cat_w(mul_r(splat(4u32 as u32), v476), R([vdupq_n_u32(0); 1])))), v458);
															v486 = bsl_r(v458, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v456);
															v489 = v486;
															break 'b76;
														} else {
															v489 = v456;
															break 'b76;
														}
													}
													v490 = bsl_r(v425, v489, v435);
													v420 = v490;
													break 'b60;
												} else {
													v420 = v435;
													break 'b60;
												}
											} else {
												v420 = v416;
												break 'b60;
											}
										} else {
											v420 = v394;
											break 'b60;
										}
									}
									v421 = any(&v404);
									if v421 {
										'b73: {
											v492 = ceq_r(v172, splat(4294967295u32 as u32));
											v493 = v492;
											v494 = bic_r(v404, v493);
											v495 = any(&v494);
											if v495 {
												v498 = add_r(v181, splat(8u32 as u32));
												v501 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v494, v498), 1);
												v502 = fla(cx.fp as u64 + 33280, 176);
												cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 16], &v494, 176);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v510 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v494, v507), 1);
												v511 = iea19cbff11a7a983(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v494, v502, splat64(v150 as u64), v234, v501, v510);
												v512 = cne_r(v511, splat(4294967295u32 as u32));
												v513 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v514 = and_r(v512, splat(1));
												v517 = bsl_r(v494, ceq_r(v514, and_r(v513, splat(1))), v492);
												v520 = v517;
												break 'b73;
											} else {
												v520 = v492;
												break 'b73;
											}
										}
										v521 = bsl_r(v404, v520, v420);
										v372 = v521;
										break 'b42;
									} else {
										v372 = v420;
										break 'b42;
									}
								} else {
									v372 = v394;
									break 'b42;
								}
							} else {
								v372 = v352;
								break 'b42;
							}
						}
						v374 = ceq_r(v372, R([vdupq_n_u32(0); 1]));
						v375 = and_r(v165, v374);
						v376 = any(&v375);
						if v376 {
							v523 = (((v151 as u64)) as *const u32).read_unaligned();
							v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v523 as u32), v102), splat(3u32 as u32))));
							{ let i = words1(v527); stj_u32(v375, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

