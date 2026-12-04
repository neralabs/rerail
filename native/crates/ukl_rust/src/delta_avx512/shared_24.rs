//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i399d359487b2937a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		ic43ae7b65a3fdeb9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39e4382c33bfb9fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v8: R<2>;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, splat(((v4 as u32)) as u32));
	v8 = lda_u64(add64(v6, splat64(328u64 as u64)), v1);
	return (lo::<1, 2>(v8));
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a385c1876ece20b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v1 = k;
		v8 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v19 = lda_u32(add64(v17, splat64(8u64 as u64)), v1);
			v20 = lda_u64(v16, v1);
			v21 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v20);
			(v27, v28, v29, v30) = (v1, v19, v21, splat64(v8 as u64));
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, v29);
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v45 = R(core::array::from_fn(|r| vshlq_u32(add_r(v28, v29).0[r], vdupq_n_s32(-1))));
							v46 = lda_u64(v16, v40);
							v47 = iab8dc7fc35db6528(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, v46, 0u32, v45, splat(0u32 as u32), 0u64);
							v49 = bsl_w(v40, v47, v30);
							v51 = lt64s(v49, a1);
							v52 = and_r(v40, v51);
							v53 = bic_r(v40, v51);
							v55 = bsl_r(v52, add_r(v45, splat(1u32 as u32)), v28);
							v56 = bsl_r(v53, v45, v29);
							(v27, v28, v29, v30) = (v40, v55, v56, v49);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v33 = clt_r(v28, v21);
					v34 = v33;
					v35 = and_r(v1, v34);
					v36 = any(&v35);
					if v36 {
						v59 = lda_u64(v16, v35);
						v60 = iab8dc7fc35db6528(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, v59, 0u32, v28, splat(0u32 as u32), 0u64);
						v63 = bsl_r(v35, eq64(v60, a1), v33);
						v66 = v63;
						break 'b12;
					} else {
						v66 = v33;
						break 'b12;
					}
				}
				v67 = v66;
				v68 = bic_r(v1, v67);
				v69 = bsl_r(v68, splat(4294967295u32 as u32), v28);
				v25 = v69;
				break 'b4;
			}
		} else {
			v23 = icaea169a9ccfb407(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a655a84619018aa(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 352);
			v12 = fla(cx.fp as u64 + 17664, 352);
			iddbec196486f9b91(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 59392, 352);
			cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v0, 352);
			cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
			v17 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b278ec1d6235d12(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i2c4bca9c26ed7170(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4c679161889940(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v37 as u32));
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v2);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v49 = (l64(v42)[first(&v2)] as u64);
		v51 = eq64(v42, splat64(v49 as u64));
		v52 = bic_r(v2, v51);
		v53 = (l64(v9)[first(&v2)] as u64);
		v55 = eq64(v9, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v9, v47);
			v61 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v49, v53, v47);
			v65 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v2);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = bic_r(v2, v74);
		v76 = any(&v75);
		if v76 {
			v78 = fla(cx.fp as u64 + 25188, 104);
			v79 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v81 = cne_r(v79, splat(0u32 as u32));
			v82 = and_r(v75, v81);
			v83 = bic_r(v75, v81);
			v84 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
			v85 = fla(cx.fp as u64 + 25148, 104);
			v86 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
			v90 = lda_u32(add64(v84, cat_w(add_r(v86, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
			v92 = bsl_r(v75, bsl_r(v83, splat(0u32 as u32), v90), splat(0u32 as u32));
			v95 = v92;
			break 'b9;
		} else {
			v95 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v95;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b70c6f7cbac4b7f(cx: Cx) {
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
	i820fbdc2103ba126(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b85d795041a4a87(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v60: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(v20, splat(v17 as u32));
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = add_r(splat(48u32 as u32), v20);
					v40 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v33, v37), 1);
					v41 = v40;
					v42 = i3110f1f163130741(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v41);
					v43 = i3110f1f163130741(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v33, v45);
					v48 = lt64s(v42, v43);
					v49 = and_r(v46, v48);
					v50 = bic_r(v46, v48);
					v52 = bsl_r(v50, splat((1i64 as i32) as u32), bsl_r(v49, splat((-1i64 as i32) as u32), v21));
					v53 = bsl_r(v46, v52, v22);
					v54 = orr_r(v23, v46);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v55, v60, v52, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bd3bee34a11b6cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u64;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u64;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: u64;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 99840);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v65, v68, true);
				v113 = fla(cx.fp as u64 + 102400, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v98, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, splat(v118 as u32));
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v123 = (l64(v119)[first(&v98)] as u64);
				v125 = eq64(v119, splat64(v123 as u64));
				v126 = bic_r(v98, v125);
				v127 = any(&v126);
				if v127 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v119, v121);
					v131 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v98, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v123, v121);
					v135 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v98, 64);
				v139 = (((v117 as u64)) as *const u32).read_unaligned();
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, splat(v139 as u32));
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, splat(v143 as u32));
				v145 = fla(cx.fp as u64 + 82944, 64);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
				v147 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v98);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v151 = (l64(v144)[first(&v98)] as u64);
				v153 = eq64(v144, splat64(v151 as u64));
				v154 = bic_r(v98, v153);
				v155 = (l64(v110)[first(&v98)] as u64);
				v157 = eq64(v110, splat64(v155 as u64));
				v158 = bic_r(v98, v157);
				v159 = orr_r(v154, v158);
				v160 = any(&v159);
				if v160 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v144, v110, v149);
					v163 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v98, 104);
					break 'b16;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v151, v155, v149);
					v167 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v98, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v98, 104);
				v171 = fla(cx.fp as u64 + 82944, 208);
				cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v98, 208);
				v173 = fla(cx.fp as u64 + 83128, 208);
				v174 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v98);
				v179 = clt_r(v79, add_r(v176, splat(8u32 as u32)));
				v180 = and_r(v98, v179);
				v181 = any(&v180);
				if v181 {
					'b22: {
						v183 = fla(cx.fp as u64 + 44288, 280);
						v184 = (l64(v110)[first(&v180)] as u64);
						v186 = eq64(v110, splat64(v184 as u64));
						v187 = bic_r(v180, v186);
						v188 = (l64(v140)[first(&v180)] as u64);
						v190 = eq64(v140, splat64(v188 as u64));
						v191 = bic_r(v180, v190);
						v192 = orr_r(v187, v191);
						v193 = any(&v192);
						if v193 {
							ica496d2d0a534d4b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v180, v110, v140);
							v200 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v180, 280);
							break 'b22;
						} else {
							i59f3395b3e642d83(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v180, v184, v188);
							v204 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v180, 280);
							break 'b22;
						}
					}
					i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v180, v140, v141, v183, v79);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v196 = fla(cx.fp as u64 + 53248, 216);
				v197 = any(&v158);
				if v197 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v210 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b25;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v155);
					v214 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v217 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v218 = fla(cx.fp as u64 + 60160, 216);
				if v197 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v221 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b28;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v155);
					v225 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b28;
				}
			}
			v229 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v230 = add_r(v217, v229);
			cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
			v232 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v234 = lda_u32(add64(v232, splat64(4u64 as u64)), v98);
			v237 = clt_r(v79, mul_r(v230, v234));
			v238 = and_r(v98, v237);
			v239 = any(&v238);
			if v239 {
				'b33: {
					v241 = fla(cx.fp as u64 + 67072, 472);
					v242 = (l64(v110)[first(&v238)] as u64);
					v244 = eq64(v110, splat64(v242 as u64));
					v245 = bic_r(v238, v244);
					v246 = (l64(v140)[first(&v238)] as u64);
					v248 = eq64(v140, splat64(v246 as u64));
					v249 = bic_r(v238, v248);
					v250 = orr_r(v245, v249);
					v251 = any(&v250);
					if v251 {
						icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v238, v110, v140);
						v255 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v238, 472);
						break 'b33;
					} else {
						i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v238, v242, v246);
						v259 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v238, 472);
						break 'b33;
					}
				}
				v262 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v263 = fla(cx.fp as u64 + 37656, 104);
				v264 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v265 = fla(cx.fp as u64 + 37660, 104);
				v266 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v268 = lda_u32(add64(v262, splat64(36u64 as u64)), v238);
				v270 = cne_r(v268, splat(0u32 as u32));
				v271 = bic_r(v238, v270);
				i36afd837af21aeb5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v238, v140, v141, v241, bsl_r(v271, v264, v266), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bf97db1dcff1955(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i5fbfc257971f8fdf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c0481ed4d28f408(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(204u64 as u64));
			v14 = lda_u32(v13, v0);
			v16 = ceq_r(v14, splat(4294967295u32 as u32));
			v17 = and_r(v0, v16);
			v18 = bic_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v25 = lda_u32(v13, v18);
					v26 = (words1(v25)[first(&v18)] as u32);
					v27 = ib2afd13bba77b0fd(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v18, a0, v26, 0u32, a1);
					v29 = ceq_r(v27, splat(4294967295u32 as u32));
					v30 = bic_r(v18, v29);
					v31 = any(&v30);
					if v31 {
						v34 = lda_u32(v13, v30);
						v35 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v34, v27, splat(1u32 as u32));
						v37 = bsl_r(v30, (lo::<1, 2>(v35)), splat(4294967295u32 as u32));
						v40 = v37;
						break 'b8;
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v41 = bsl_r(v18, v40, splat(4294967295u32 as u32));
				v23 = v41;
				break 'b5;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v21 = i2ee5e332684927fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c369d847fae118e(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b5: {
		v6 = k;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = (l64(a3)[first(&v6)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 7424, 208);
				v30 = fla(cx.fp as u64 + 14080, 208);
				v31 = any(&v21);
				if v31 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
					v38 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v18, a1, a2, false);
					v42 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v6, 208);
				v46 = fla(cx.fp as u64 + 20736, 64);
				v47 = a1.wrapping_add(4u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v48 as u32));
				v50 = fla(cx.fp as u64 + 7628, 208);
				v51 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v52 = fla(cx.fp as u64 + 22784, 64);
				v53 = (l64(v49)[first(&v6)] as u64);
				v55 = eq64(v49, splat64(v53 as u64));
				v56 = bic_r(v6, v55);
				v57 = any(&v56);
				if v57 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v49, v51);
					v60 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v53, v51);
					v64 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v6, 64);
			v68 = (((v47 as u64)) as *const u32).read_unaligned();
			v69 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v68 as u32));
			v70 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v6, 64);
			v72 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(8u64 as u64)), v6);
			v76 = cne_r(v74, splat(0u32 as u32));
			v77 = and_r(v6, v76);
			v78 = bic_r(v6, v77);
			v79 = any(&v78);
			if v79 {
				'b14: {
					v81 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v83 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v85 = lda_u32(add64(v83, splat64(0u64 as u64)), v78);
					v86 = add64(v81, splat64(24u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = cge_r(v87, v85);
					v90 = and_r(v78, v89);
					v91 = bic_r(v78, v90);
					v92 = any(&v91);
					if v92 {
						v95 = mul_r(splat(16u32 as u32), v87);
						sta_u32(v86, v91, v95);
						v97 = add64(v81, splat64(28u64 as u64));
						v98 = lda_u32(v97, v91);
						sta_u32(v97, v91, eor_r(v98, splat(1u32 as u32)));
						v102 = bsl_r(v91, clt_r(v95, v85), splat(if false { u32::MAX } else { 0 }));
						v105 = v102;
						break 'b14;
					} else {
						v105 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v106 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v107 = fla(cx.fp as u64 + 25600, 216);
					v108 = (l64(v29)[first(&v78)] as u64);
					v110 = eq64(v29, splat64(v108 as u64));
					v111 = bic_r(v78, v110);
					v112 = any(&v111);
					if v112 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v115 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b17;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v119 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b17;
					}
				}
				'b20: {
					v122 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v123 = fla(cx.fp as u64 + 32512, 216);
					if v112 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v126 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b20;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v130 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b20;
					}
				}
				'b23: {
					v134 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v135 = add_r(v122, v134);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v137 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v139 = lda_u32(add64(v137, splat64(4u64 as u64)), v78);
					v140 = mul_r(v135, v139);
					v141 = add64(v106, splat64(32u64 as u64));
					v142 = lda_u32(v141, v78);
					v144 = cge_r(v142, v140);
					v145 = and_r(v78, v144);
					v146 = bic_r(v78, v145);
					v147 = any(&v146);
					if v147 {
						v149 = mul_r(splat(16u32 as u32), v142);
						sta_u32(v141, v146, v149);
						v151 = add64(v106, splat64(36u64 as u64));
						v152 = lda_u32(v151, v146);
						sta_u32(v151, v146, eor_r(v152, splat(1u32 as u32)));
						v156 = bsl_r(v146, clt_r(v149, v140), splat(if false { u32::MAX } else { 0 }));
						v159 = v156;
						break 'b23;
					} else {
						v159 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v161 = bsl_r(v78, orr_r(v105, v159), splat(if false { u32::MAX } else { 0 }));
				v35 = v161;
				break 'b5;
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = i974dda81cd495e6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18, a1, a2, v22, a4, a5);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ca3986112b192c9(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v65: i32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v111: u32;
	let mut v92: u32;
	let mut v97: u32;
	let mut v115: u32;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v141: u32;
	let mut v142: bool;
	let mut v156: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v147: u32;
	let mut v148: bool;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v173: u32;
	let mut v167: i32;
	let mut v169: R<1>;
	let mut v196: u32;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: u32;
	let mut v217: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: u64;
	let mut v230: u64;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v661: u64;
	let mut v662: u64;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v666: u64;
	let mut v667: u64;
	let mut v668: u32;
	let mut v669: R<2>;
	let mut v673: R<2>;
	let mut v671: i64;
	let mut v247: u64;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v675: u64;
	let mut v677: u32;
	let mut v680: u64;
	let mut v683: u64;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v281: R<2>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v310: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v455: u32;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v457: u32;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v514: u32;
	let mut v473: R<2>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v515: bool;
	let mut v479: bool;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v436: u32;
	let mut v411: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v420: R<2>;
	let mut v424: u32;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v481: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v427: u32;
	let mut v428: u32;
	let mut v524: R<1>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v482: R<1>;
	let mut v483: u32;
	let mut v431: u64;
	let mut v432: u32;
	let mut v434: u32;
	let mut v526: u32;
	let mut v533: u32;
	let mut v528: u32;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v509: R<1>;
	let mut v447: u32;
	let mut v534: u32;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v580: R<2>;
	let mut v581: u64;
	let mut v582: u64;
	let mut v583: u32;
	let mut v584: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<1>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v543: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: u32;
	let mut v655: u32;
	let mut v656: u32;
	let mut v548: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v550: R<1>;
	let mut v551: u32;
	let mut v570: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v65 = 0i32;
		v68 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v74 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v78 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v74 >= v78)) {
				return;
			} else {
				v83 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v88 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v83 >= v88)) {
					return;
				} else {
					v92 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v97 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v92 >= v97)) {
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
	v102 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v103 = iota(cx.lid0);
	v104 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v105 = (cx.fp as u64 + 16896);
	v106 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v108 = (cx.fp as u64 + 52736);
	{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v106 as u64) as *mut u8, 176); }
	{ let f = [(v106 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	v111 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v102);
	if ((v111 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v115 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v111);
			v119 = v17.wrapping_add((((v111.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v122 = v18.wrapping_add(((v111.wrapping_mul(v70) as u64)));
			v128 = ((v111.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v129 = v20.wrapping_add(v128);
			v130 = v21.wrapping_add(v128);
			v131 = v102.wrapping_sub(v115);
			v133 = ceq_r(v103, splat(0u32 as u32));
			v134 = any(&v133);
			if v134 {
				'b17: {
					v136 = v49.wrapping_add(0u64);
					v141 = (((v129.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = (v131 >= v141);
					if v142 {
						v156 = splat(if v142 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v153 = (((v130.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v154 = (v153 != 0u32);
							if v154 {
								v165 = splat(if v154 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v161 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v163 = bsl_r(v133, splat(if ((v161 != 0u32)) { u32::MAX } else { 0 }), splat(if v154 { u32::MAX } else { 0 }));
								v165 = v163;
								break 'b24;
							}
						}
						v167 = (words1(and_r(v165, splat(1)))[first(&v133)] as i32);
						v169 = bsl_r(v133, splat(if ((v167 != 0)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
						v156 = v169;
						break 'b17;
					}
				}
				'b27: {
					v157 = (words1(v156)[first(&v133)] != 0);
					if v157 {
						v173 = 1u32;
						break 'b27;
					} else {
						v173 = 0u32;
						break 'b27;
					}
				}
				(((v136 as u64)) as *mut u32).write_unaligned(v173);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v148 = (v147 != 0u32);
		if v148 {
			return;
		} else {
			'b28: {
				v177 = (cx.fp as u64 + 29184);
				{ let f = [(v122 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v177 as u64) as *mut u8, 24); }
				v180 = (((v119.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, splat(v180 as u32));
				v183 = (((v119.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v184 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, splat(v183 as u32));
				v185 = (((v177 as u64)) as *const u64).read_unaligned();
				v186 = (v185 as u32);
				v187 = (l64(v181)[first(&v15)] as u64);
				v189 = (((v187.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v191 = (((v187.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v189 < v191)) {
					v196 = v189;
					break 'b28;
				} else {
					v196 = v191;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v196)) {
					(v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211) = (0u32, splat(v65 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v212 = add_r(splat(v199 as u32), v103);
							v213 = clt_r(v212, splat(v196 as u32));
							v214 = v213;
							v215 = any(&v214);
							if v215 {
								v228 = (l64(v181)[first(&v214)] as u64);
								v230 = (((v228.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v231 = mul_r(splat(4u32 as u32), v212);
								v236 = ld_u32((0u64.wrapping_add((v230 as u64)).wrapping_add((v228 as u64))) as *const u8, ix_on(v214, v231), 1);
								v237 = bsl_r(v214, v236, v200);
								v239 = bsl_r(v214, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v237.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v213);
								(v242, v243) = (v239, v237);
								break 'b37;
							} else {
								(v242, v243) = (v213, v200);
								break 'b37;
							}
						}
						'b43: {
							v244 = v242;
							v245 = any(&v244);
							if v245 {
								v247 = (l64(v181)[first(&v244)] as u64);
								v248 = (cx.fp as u64 + 29196);
								v249 = (((v248 as u64)) as *const u32).read_unaligned();
								v250 = fla(cx.fp as u64 + 32256, 12);
								v251 = i1659092822cfc95c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v244, splat64(v105 as u64), v186, v247, v212, v249, v250);
								v252 = bsl_r(v244, v251, splat(if false { u32::MAX } else { 0 }));
								v253 = (cx.fp as u64 + 29200);
								v254 = (((v253 as u64)) as *const u32).read_unaligned();
								v255 = fla(cx.fp as u64 + 32768, 12);
								v256 = i1659092822cfc95c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v244, splat64(v105 as u64), v186, v247, v212, v254, v255);
								v258 = bsl_r(v244, and_r(v256, v252), splat(if false { u32::MAX } else { 0 }));
								v259 = (cx.fp as u64 + 29204);
								v260 = (((v259 as u64)) as *const u32).read_unaligned();
								v261 = fla(cx.fp as u64 + 33280, 12);
								v262 = i1659092822cfc95c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v244, splat64(v105 as u64), v186, v247, v212, v260, v261);
								v264 = bsl_r(v244, and_r(v262, v258), splat(if false { u32::MAX } else { 0 }));
								v267 = v264;
								break 'b43;
							} else {
								v267 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v268 = fla(cx.fp as u64 + 34304, 8);
							v269 = v267;
							v270 = bic_r(v15, v269);
							v272 = bsl_r(v270, splat(0u32 as u32), bsl_r(v269, splat(1u32 as u32), v201));
							v273 = and_r(v103, splat(15));
							v274 = R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-4))));
							v275 = v104.checked_div(16u32).unwrap_or(0);
							v276 = (v275 <= 1u32);
							if v276 {
								v278 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v283, v284, v285) = (v272, 1u32, v202);
								'l46: loop {
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v15, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v273, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 16u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l46;
									} else {
										v301 = { let v = words1(v296); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v301; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
										v303 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v296, v272), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v306 = fla(cx.fp as u64 + 37636, 8);
										v307 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
										v308 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v308 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v310 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v313, v314, v315, v316) = (v292, v203, v204, v205);
										break 'b52;
									}
								}
							} else {
								v281 = fla(cx.fp as u64 + 37888, 4);
								(v328, v329, v330) = (v272, 1u32, v203);
								'l47: loop {
									v331 = { let v = words1(v328); let l = words1(splat(v329 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v332 = iota(cx.lid0 % 32);
									v334 = cge_r(v332, splat(v329 as u32));
									v335 = bic_r(v15, v334);
									v337 = bsl_r(v335, v328, bsl_r(v334, v331, v330));
									v339 = cge_r(v273, splat(v329 as u32));
									v341 = bsl_r(v339, add_r(v328, v337), v328);
									v342 = v329.wrapping_shl(1u32 as u32);
									if ((v342 < 16u32)) {
										(v328, v329, v330) = (v341, v342, v337);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v341; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
											v348 = ceq_r(v273, splat(15u32 as u32));
											v349 = any(&v348);
											if v349 {
												v353 = add64(splat64(v49 as u64), mul64(cat_w(v274, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v354 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(v274); stj_u32(v348, v354, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v275 <= 16u32)) {
												v362 = clt_r(v273, splat(v275 as u32));
												v363 = bic_r(v15, v362);
												v367 = ld_u32(base_on(&v362, 0u64.wrapping_add((v49 as u64))), ix_on(v362, v273), 4);
												v369 = bsl_r(v363, splat(0u32 as u32), bsl_r(v362, v367, v204));
												(v379, v380, v381) = (v369, 1u32, v205);
												'l66: loop {
													v382 = { let v = words1(v379); let l = words1(splat(v380 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v384 = cge_r(v332, splat(v380 as u32));
													v385 = bic_r(v15, v384);
													v387 = bsl_r(v385, v379, bsl_r(v384, v382, v381));
													v389 = cge_r(v273, splat(v380 as u32));
													v391 = bsl_r(v389, add_r(v379, v387), v379);
													v392 = v380.wrapping_shl(1u32 as u32);
													if ((v392 < 16u32)) {
														(v379, v380, v381) = (v391, v392, v387);
														continue 'l66;
													} else {
														v396 = fla(cx.fp as u64 + 37632, 8);
														v397 = sub_r(v391, v369);
														v399 = { let v = words1(v397); let l = words1(and_r(v274, splat(15u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v400 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v399, v400), v272), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v404 = fla(cx.fp as u64 + 37636, 8);
														v405 = { let v = words1(v391); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v405, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v372, v373) = (v369, v387);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v134 {
														'b83: {
															if v134 {
																if ((0u32 < v275)) {
																	(v427, v428) = (0u32, 0u32);
																	'l88: loop {
																		v431 = v49.wrapping_add((((v427 as u64)).wrapping_mul(4u64)));
																		v432 = (((v431 as u64)) as *const u32).read_unaligned();
																		(((v431 as u64)) as *mut u32).write_unaligned(v428);
																		v434 = v428.wrapping_add(v432);
																		if v134 {
																			v447 = v427.wrapping_add(1u32);
																			if v134 {
																				if ((v447 < v275)) {
																					(v427, v428) = (v447, v434);
																					continue 'l88;
																				} else {
																					v436 = v434;
																					break 'b83;
																				}
																			} else {
																				v436 = v434;
																				break 'b83;
																			}
																		} else {
																			v436 = v434;
																			break 'b83;
																		}
																	}
																} else {
																	v436 = 0u32;
																	break 'b83;
																}
															} else {
																v436 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v275 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v436);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v411 = fla(cx.fp as u64 + 37632, 8);
												v415 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v274, 4);
												v416 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v415, v416), v272), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v420 = fla(cx.fp as u64 + 37636, 8);
												v424 = (((v49.wrapping_add((((v275 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v424 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v372, v373) = (v204, v205);
												break 'b80;
											}
										}
										v375 = fla(cx.fp as u64 + 37632, 8);
										v376 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v313, v314, v315, v316) = (v202, v337, v372, v373);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v317 = fla(cx.fp as u64 + 38912, 8);
							v318 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v323 = and_r(v242, ceq_r(v267, R([vdupq_n_u32(0); 1])));
							v324 = bic_r(v15, v323);
							v326 = bsl_r(v324, splat(4294967295u32 as u32), bsl_r(v323, v212, v206));
							if v276 {
								v455 = { let v = words1(v326); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v462, v463) = (v455, v207);
								break 'b58;
							} else {
								'b65: {
									v457 = { let v = words1(v326); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v459 = ceq_r(v273, splat(0u32 as u32));
									v460 = any(&v459);
									if v460 {
										{ let i = words1(v274); stj_u32(v459, splat(v457 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v473 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v476, v477, v478) = (v15, v273, v207);
								'l70: loop {
									'b87: {
										v479 = any(&v476);
										if v479 {
											v487 = clt_r(v477, splat(v275 as u32));
											v488 = and_r(v476, v487);
											v489 = any(&v488);
											if v489 {
												v494 = add64(splat64(v49 as u64), mul64(cat_w(v477, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v495 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v488, v477), 4);
												v496 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v498 = clt_r(v495, v496);
												v499 = and_r(v488, v498);
												v500 = bic_r(v488, v498);
												v501 = ld_u32(base_on(&v499, 0u64.wrapping_add((v49 as u64))), ix_on(v499, v477), 4);
												v502 = bsl_r(v499, v501, v478);
												v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v504 = bsl_r(v500, v503, v502);
												{ let i = words1(iota(0)); stj_u32(v488, v504, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v489 {
													v509 = bsl_r(v488, add_r(v477, splat(16u32 as u32)), v477);
													(v476, v477, v478) = (v488, v509, v504);
													continue 'l70;
												} else {
													v481 = v504;
													break 'b87;
												}
											} else {
												v481 = v478;
												break 'b87;
											}
										} else {
											v481 = v478;
											break 'b87;
										}
									}
									v482 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v483 = { let v = words1(v482); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v462, v463) = (v483, v481);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v462 < v208)) {
								v514 = v462;
								break 'b69;
							} else {
								v514 = v208;
								break 'b69;
							}
						}
						'b84: {
							v515 = any(&v269);
							if v515 {
								v517 = fla(cx.fp as u64 + 33288, 12);
								v518 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v520 = bsl_r(v269, R(core::array::from_fn(|r| vshlq_u32(v518.0[r], vdupq_n_s32(-3)))), v209);
								v523 = v520;
								break 'b84;
							} else {
								v523 = v209;
								break 'b84;
							}
						}
						'b95: {
							v524 = bsl_r(v270, splat(0u32 as u32), v523);
							if v276 {
								v526 = { let v = words1(v524); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v533 = v526;
								break 'b95;
							} else {
								'b102: {
									v528 = { let v = words1(v524); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v530 = ceq_r(v273, splat(0u32 as u32));
									v531 = any(&v530);
									if v531 {
										{ let i = words1(v274); stj_u32(v530, splat(v528 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v543 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v546, v547) = (v15, v273);
								'l106: loop {
									'b113: {
										v548 = any(&v546);
										if v548 {
											v555 = clt_r(v547, splat(v275 as u32));
											v556 = and_r(v546, v555);
											v557 = any(&v556);
											if v557 {
												v563 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v556, v547), 4);
												v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v556, add_r(v564, v563), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v557 {
													v570 = bsl_r(v556, add_r(v547, splat(16u32 as u32)), v547);
													(v546, v547) = (v556, v570);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v550 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v551 = { let v = words1(v550); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v533 = v551;
									break 'b95;
								}
							}
						}
						'b105: {
							v534 = v210.wrapping_add(v533);
							if v515 {
								v573 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v575 = mul_r(splat(8u32 as u32), add_r(splat(v211 as u32), v573));
								v580 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v581 = (l64(v181)[first(&v269)] as u64);
								v582 = (cx.fp as u64 + 29192);
								v583 = (((v582 as u64)) as *const u32).read_unaligned();
								v584 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v269, v581, v212, splat(v583 as u32));
								sta_u64(v580, v269, v584);
								v591 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v592 = fla(cx.fp as u64 + 32256, 12);
								v593 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								sta_u64(v591, v269, cat_w(v593, R([vdupq_n_u32(0); 1])));
								v600 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v601 = fla(cx.fp as u64 + 32768, 12);
								v602 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								sta_u64(v600, v269, cat_w(v602, R([vdupq_n_u32(0); 1])));
								v609 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v610 = fla(cx.fp as u64 + 33280, 12);
								v611 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								sta_u64(v609, v269, cat_w(v611, R([vdupq_n_u32(0); 1])));
								v618 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v619 = fla(cx.fp as u64 + 32260, 12);
								v620 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								sta_u64(v618, v269, cat_w(v620, R([vdupq_n_u32(0); 1])));
								v627 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v628 = fla(cx.fp as u64 + 32264, 12);
								v629 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								sta_u64(v627, v269, cat_w(v629, R([vdupq_n_u32(0); 1])));
								v636 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v637 = fla(cx.fp as u64 + 32772, 12);
								v638 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								sta_u64(v636, v269, cat_w(v638, R([vdupq_n_u32(0); 1])));
								v645 = add64(v184, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v575, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v646 = fla(cx.fp as u64 + 32776, 12);
								v647 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								sta_u64(v645, v269, cat_w(v647, R([vdupq_n_u32(0); 1])));
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v652 = fla(cx.fp as u64 + 34308, 8);
						v653 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v654 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v655 = v211.wrapping_add(v654);
						v656 = v199.wrapping_add(v104);
						if ((v656 < v196)) {
							(v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211) = (v656, v243, v272, v313, v314, v315, v316, v326, v463, v514, v524, v534, v655);
							continue 'l31;
						} else {
							(v217, v218, v219) = (v514, v655, v534);
							break 'b32;
						}
					}
				} else {
					(v217, v218, v219) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v222 = cne_r(v103, splat(0u32 as u32));
			v223 = bic_r(v15, v222);
			v224 = any(&v223);
			if v224 {
				'b42: {
					v661 = (l64(v184)[first(&v223)] as u64);
					v662 = v661.wrapping_add(336u64);
					if ((v217 != 4294967295u32)) {
						v666 = (l64(v181)[first(&v223)] as u64);
						v667 = (cx.fp as u64 + 29192);
						v668 = (((v667 as u64)) as *const u32).read_unaligned();
						v669 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v223, v666, splat(v217 as u32), splat(v668 as u32));
						v673 = v669;
						break 'b42;
					} else {
						v671 = (9223372036854775808u64 as i64);
						v673 = splat64(v671 as u64);
						break 'b42;
					}
				}
				(((v662 as u64)) as *mut i64).write_unaligned((l64(v673)[last(&v223)] as i64));
				v675 = v661.wrapping_add(320u64);
				v677 = 32u32.wrapping_add(64u32.wrapping_mul(v218));
				(((v675 as u64)) as *mut u64).write_unaligned(((v677 as u64)));
				v680 = v661.wrapping_add(328u64);
				(((v680 as u64)) as *mut u64).write_unaligned(((v218 as u64)));
				v683 = v661.wrapping_add(344u64);
				(((v683 as u64)) as *mut u64).write_unaligned(((v219 as u64)));
				(((v130.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v677);
				return;
			} else {
				return;
			}
		}
	}
}

/// `ch_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce6542ec9f25fce(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v19 = (l64(a0)[first(&v1)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a3)[first(&v1)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				sta_u64(a3, v1, splat64((0i64 as i64) as u64));
				v31 = add64(a0, splat64(188u64 as u64));
				v32 = lda_u32(v31, v1);
				v33 = (words1(v32)[first(&v1)] as u32);
				v34 = i31b5e45dccea5bf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v33, a1, a2);
				v36 = cne_r(v34, splat(4294967295u32 as u32));
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = lda_u32(v31, v37);
					v45 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, v44, v34, splat(2u32 as u32));
					sta_u64(a3, v37, v45);
					(v49, v50) = (v37, 1u32);
					break 'b6;
				} else {
					(v49, v50) = (v6, v8);
					break 'b6;
				}
			}
			v51 = bic_r(v1, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(192u64 as u64));
					v55 = lda_u32(v54, v51);
					v56 = (words1(v55)[first(&v51)] as u32);
					v57 = i31b5e45dccea5bf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v51, a0, v56, a1, a2);
					v58 = bsl_r(v51, v57, v34);
					v60 = cne_r(v58, splat(4294967295u32 as u32));
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = lda_u32(v54, v61);
						v66 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v61, a0, v65, v58, splat(2u32 as u32));
						sta_u64(a3, v61, v66);
						v68 = bsl_r(v61, splat(4u32 as u32), splat(v50 as u32));
						v69 = orr_r(v49, v61);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v49, splat(v50 as u32));
						break 'b11;
					}
				}
				v74 = bic_r(v51, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = add64(a0, splat64(196u64 as u64));
						v78 = lda_u32(v77, v74);
						v79 = (words1(v78)[first(&v74)] as u32);
						v80 = i31b5e45dccea5bf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v74, a0, v79, a1, a2);
						v81 = bsl_r(v74, v80, v58);
						v83 = cne_r(v81, splat(4294967295u32 as u32));
						v84 = and_r(v74, v83);
						v85 = any(&v84);
						if v85 {
							v88 = lda_u32(v77, v84);
							v89 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v84, a0, v88, v81, splat(2u32 as u32));
							sta_u64(a3, v84, v89);
							v91 = bsl_r(v84, splat(5u32 as u32), v73);
							v92 = orr_r(v72, v84);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						v101 = lda_u32(add64(a0, splat64(200u64 as u64)), v97);
						v102 = (words1(v101)[first(&v97)] as u32);
						v103 = i31b5e45dccea5bf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v97, a0, v102, a1, a2);
						v105 = cne_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v97, v105);
						v107 = bsl_r(v106, splat(6u32 as u32), v96);
						v108 = orr_r(v95, v106);
						v109 = bic_r(v97, v108);
						v110 = bsl_r(v109, splat(0u32 as u32), v107);
						v42 = v110;
						break 'b5;
					} else {
						v42 = v96;
						break 'b5;
					}
				} else {
					v42 = v73;
					break 'b5;
				}
			} else {
				v42 = splat(v50 as u32);
				break 'b5;
			}
		} else {
			v40 = i8b205856fa66f3ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, a1, a2, v23);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce9d7a97f315173(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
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
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
		if38343becc7720b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d037c96fb8969e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v127: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	v2 = k;
	v8 = 0u32;
	v17 = false;
	(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v29 = any(&v19);
			if v29 {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v19);
				v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
				v50 = bsl_r(v19, v49, v21);
				v51 = clt_r(v20, v50);
				v54 = and_r(v51, clt_r(v22, splat(2u32 as u32)));
				v55 = and_r(v19, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v63 = bsl_r(v55, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v20)))), v23);
						v65 = lda_u64(add64(a0, splat64(184u64 as u64)), v55);
						v66 = iab15371d32a369ec(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v55, v65, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							v73 = lda_u64(v44, v69);
							v76 = lda_u32(add64(v73, cat_w(v63, R([vdupq_n_u32(0); 1]))), v69);
							v77 = ceq_r(v76, splat(2u32 as u32));
							v79 = orr_r(v77, ceq_r(v76, splat(4u32 as u32)));
							v82 = bsl_r(v69, orr_r(v79, ceq_r(v76, splat(5u32 as u32))), v24);
							v84 = bsl_r(v69, ceq_r(v82, R([vdupq_n_u32(0); 1])), v67);
							(v87, v88) = (v84, v82);
							break 'b11;
						} else {
							(v87, v88) = (v67, v24);
							break 'b11;
						}
					}
					'b17: {
						v89 = v87;
						v90 = and_r(v55, v89);
						v91 = bic_r(v55, v90);
						v92 = any(&v91);
						if v92 {
							'b18: {
								v95 = ceq_r(v22, splat(0u32 as u32));
								v96 = and_r(v91, v95);
								v97 = bic_r(v91, v95);
								v98 = any(&v96);
								if v98 {
									v107 = bsl_r(v96, v66, v25);
									v108 = i3125b155592ae3b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v96, a0, v63);
									v109 = bsl_w(v96, v108, v26);
									(v112, v113) = (v107, v109);
									break 'b18;
								} else {
									(v112, v113) = (v25, v26);
									break 'b18;
								}
							}
							'b23: {
								v114 = any(&v97);
								if v114 {
									v116 = bsl_r(v97, v66, v27);
									v117 = i3125b155592ae3b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v97, a0, v63);
									v118 = bsl_w(v97, v117, v28);
									(v121, v122) = (v116, v118);
									break 'b23;
								} else {
									(v121, v122) = (v27, v28);
									break 'b23;
								}
							}
							v124 = bsl_r(v91, add_r(v22, splat(1u32 as u32)), v22);
							(v101, v102, v103, v104, v105) = (v124, v112, v113, v121, v122);
							break 'b17;
						} else {
							(v101, v102, v103, v104, v105) = (v22, v25, v26, v27, v28);
							break 'b17;
						}
					}
					if v56 {
						v127 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v55, v127, v50, v101, v63, v88, v102, v103, v104, v105);
						continue 'l1;
					} else {
						(v31, v32, v33, v34, v35) = (v101, v102, v104, v103, v105);
						break 'b6;
					}
				} else {
					(v31, v32, v33, v34, v35) = (v22, v25, v27, v26, v28);
					break 'b6;
				}
			} else {
				(v31, v32, v33, v34, v35) = (v22, v25, v27, v26, v28);
				break 'b6;
			}
		}
		'b12: {
			v36 = fla(cx.fp as u64 + 10240, 352);
			v37 = fla(cx.fp as u64 + 21504, 352);
			v38 = (l64(a0)[first(&v2)] as u64);
			v40 = eq64(a0, splat64(v38 as u64));
			v41 = bic_r(v2, v40);
			v42 = any(&v41);
			if v42 {
				ife7495b74a6cefd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a3);
				v131 = fla(cx.fp as u64 + 61440, 352);
				cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
				break 'b12;
			} else {
				i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, v38, a3);
				v135 = fla(cx.fp as u64 + 61440, 352);
				cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
				break 'b12;
			}
		}
		cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v2, 352);
		v139 = fla(cx.fp as u64 + 10540, 352);
		{ let i = words1(iota(0)); stj_u32(v2, v31, |j| (((cx.fp as u64 + 10540)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v141 = fla(cx.fp as u64 + 10520, 352);
		v142 = cat_w(v32, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v142, shl64(cat_w(v33, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 10520)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v147 = fla(cx.fp as u64 + 10504, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v34, |j| (((cx.fp as u64 + 10504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v149 = fla(cx.fp as u64 + 10512, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v35, |j| (((cx.fp as u64 + 10512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 32768, 352);
		cpy(at((cx.fp as u64 + 32768), iota(0), 352), at((cx.fp as u64 + 10240), iota(0), 352), &v2, 352);
		return ;
	}
}

