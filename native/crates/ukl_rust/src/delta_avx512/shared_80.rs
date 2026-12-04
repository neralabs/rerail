//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb311cbd66d6183c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<1, 2>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 1])));
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb5ce5918d7e3ffd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i16e2c64732b72acd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbad7bfc3f5d8eaf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
					v41 = ifa63b9bb2c854435(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = if123c3cc96167612(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i5aaf68c07c56354d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc0509b3b576e44b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i09f55767eb53b466(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc24d2564272daa9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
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
				v44 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v36, a4);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					v50 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, v43, a4);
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
					v60 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v57, a0, v36, a4, splat(a2 as u32));
					sta_u64(a5, v57, v60);
					v62 = lda_u64(a5, v57);
					v63 = (words1(v43)[first(&v57)] as u32);
					v64 = ie53972107a9c5b5c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v57, a0, v63, a2, v62);
					v66 = ceq_r(cne_r(v64, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
					v67 = v66;
					v68 = and_r(v57, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(a5, v68);
						v73 = (words1(v36)[first(&v68)] as u32);
						v74 = ie53972107a9c5b5c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, v73, a2, v72);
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
			v27 = i9f48fcf9c0f83d0e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, a2, a3, a4, v19);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc622e3b1674a4a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v53: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: u32;
	let mut v80: u32;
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
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v181: u32;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v230: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v254: R<1>;
	let mut v252: R<1>;
	let mut v263: u32;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	v24 = k;
	v53 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (cx.fp as u64 + 7936);
	v71 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v73 = (cx.fp as u64 + 40960);
	{ let f = [(v73 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v71 as u64) as *mut u8, 176); }
	{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v70 as u64) as *mut u8, 176); }
	v76 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v80 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v24, v102);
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
		v113 = and_r(v24, v112);
		v114 = bic_r(v24, v113);
		v115 = any(&v114);
		if v115 {
			'b14: {
				v127 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v70, v127);
				v130 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v70, v130);
				v132 = fla(cx.fp as u64 + 20480, 16);
				v134 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v70, v134);
				v136 = fla(cx.fp as u64 + 24320, 16);
				zro(at((cx.fp as u64 + 24320), iota(0), 16), &v114, 16);
				{ let i = words1(iota(0)); stj_u64(v114, splat64(v135 as u64), |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 24328, 16);
				v141 = (((v135.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v114, splat(v141 as u32), |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v143 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v114, 16);
				v145 = fla(cx.fp as u64 + 20992, 16);
				cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v114, 16);
				cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v114, 16);
				if v115 {
					(v150, v151, v152) = (splat(v53 as u32), 0u32, splat(v53 as u32));
					'l13: loop {
						v153 = fla(cx.fp as u64 + 21760, 24);
						v155 = (((v131.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v156 = bsl_r(v114, splat(v155 as u32), v150);
						v158 = add_r(sub_r(v156, splat(24u32 as u32)), splat(v151 as u32));
						v159 = fla(cx.fp as u64 + 22528, 24);
						i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v131, v158);
						v161 = fla(cx.fp as u64 + 26624, 24);
						cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v114, 24);
						cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v114, 24);
						v164 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v153);
						v165 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v132, v153, v164);
						v169 = v128.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v151)) as u64)));
						v171 = ceq_r(v165, splat(4294967295u32 as u32));
						v172 = and_r(v114, v171);
						v173 = bic_r(v114, v171);
						v175 = bsl_r(v173, v165, bsl_r(v172, splat(0u32 as u32), v152));
						(((v169 as u64)) as *mut u32).write_unaligned((words1(v175)[last(&v114)] as u32));
						if v115 {
							v181 = v151.wrapping_add(1u32);
							if v115 {
								if ((v181 < 24u32)) {
									(v150, v151, v152) = (v156, v181, v175);
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			'b22: {
				if v115 {
					(v189, v190, v191) = (0u32, splat(v53 as u32), splat(v53 as u32));
					'l21: loop {
						'b29: {
							if ((v189 != 0u32)) {
								if ((v189 != 111u32)) {
									'b34: {
										v230 = fla(cx.fp as u64 + 22016, 24);
										if ((v189 < 111u32)) {
											v249 = bsl_r(v114, splat(v189.wrapping_sub(1u32) as u32), v190);
											v254 = v249;
											break 'b34;
										} else {
											v252 = bsl_r(v114, splat(v189.wrapping_sub(2u32) as u32), v190);
											v254 = v252;
											break 'b34;
										}
									}
									v255 = fla(cx.fp as u64 + 22784, 24);
									i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v131, v254);
									v257 = fla(cx.fp as u64 + 26624, 24);
									cpy(at((cx.fp as u64 + 22784), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v114, 24);
									cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v114, 24);
									v260 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v230);
									v261 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v114, v132, v230, v260);
									(v234, v235) = (v261, v254);
									break 'b29;
								} else {
									(v234, v235) = (splat(4294967295u32 as u32), v190);
									break 'b29;
								}
							} else {
								(v234, v235) = (splat(4294967295u32 as u32), v190);
								break 'b29;
							}
						}
						v239 = v128.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v189)) as u64)));
						v241 = ceq_r(v234, splat(4294967295u32 as u32));
						v242 = and_r(v114, v241);
						v243 = bic_r(v114, v241);
						v245 = bsl_r(v243, v234, bsl_r(v242, splat(0u32 as u32), v191));
						(((v239 as u64)) as *mut u32).write_unaligned((words1(v245)[last(&v114)] as u32));
						if v115 {
							v263 = v189.wrapping_add(1u32);
							if v115 {
								if ((v263 < 156u32)) {
									(v189, v190, v191) = (v263, v235, v245);
									continue 'l21;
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
				} else {
					break 'b22;
				}
			}
			(((v128.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v128.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icca925e40ed051f6(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: u32;
	'b3: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a3)[first(&v3)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v23 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, splat(v22 as u32));
			v24 = (((a2 as u64)) as *const u64).read_unaligned();
			v26 = add64(v23, splat64(((v24 as u64)) as u64));
			v28 = lda_u32(add64(v26, splat64(336u64 as u64)), v3);
			v30 = lda_u32(add64(v26, splat64(332u64 as u64)), v3);
			v32 = clt_r(v28, v30);
			v33 = bic_r(v3, v32);
			v34 = bsl_r(v33, v30, v28);
			v38 = v34;
			break 'b3;
		} else {
			v36 = i8f30984ca76c08c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, a1, a2, v14, a4, a5);
			v38 = splat(v36 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccad10d07365d097(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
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
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	v2 = k;
	v17 = (l64(a0)[first(&v2)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a1)[first(&v2)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v2)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(228u64 as u64));
		v34 = lda_u32(v33, v2);
		v35 = add_r(v34, splat(1u32 as u32));
		v36 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v37 = lda_u32(v33, v2);
		v38 = add_r(v37, splat(1u32 as u32));
		v39 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v40 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v2, a0, a2, v36);
		v41 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v2, a0, a2, v36);
		v45 = lda_u32(add64(a0, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v54 = add64(a2, splat64(220u64 as u64));
			v55 = lda_u32(v54, v49);
			(v58, v59, v60) = (v49, splat(0u32 as u32), v55);
			'l5: loop {
				'b10: {
					v61 = any(&v58);
					if v61 {
						v81 = clt_r(v59, v60);
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							v87 = R(core::array::from_fn(|r| vshlq_u32(add_r(v59, v60).0[r], vdupq_n_s32(-1))));
							v88 = lda_u64(a1, v82);
							v89 = lda_u32(v54, v82);
							v96 = lda_u32(add64(v88, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v36, v89), v87))), R([vdupq_n_u32(0); 1]))), v82);
							v97 = lda_u64(a1, v82);
							v99 = lda_u32(add64(a1, splat64(20u64 as u64)), v82);
							v104 = lda_u64(add64(v97, cat_w(add_r(v99, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v82);
							v105 = lo::<1, 2>(v104);
							v106 = lda_u32(v33, v82);
							v110 = clt_r(and_r(v105, sub_r(v106, splat(1u32 as u32))), v39);
							v111 = and_r(v82, v110);
							v112 = bic_r(v82, v110);
							v114 = bsl_r(v111, add_r(v87, splat(1u32 as u32)), v59);
							v115 = bsl_r(v112, v87, v60);
							v116 = bic_r(v82, v48);
							(v58, v59, v60) = (v116, v114, v115);
							continue 'l5;
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				v63 = add_r(v40, splat(32u32 as u32));
				v66 = cat_w(and_r(v63, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v69 = lda_u32(add64(a0, cat_w(v63, R([vdupq_n_u32(0); 1]))), v49);
				v73 = lo::<1, 2>(add64(v66, mul64(sx64(v69), splat64((4i64 as i64) as u64))));
				sta_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v49, v59);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i38496f9399a60531(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3, a4);
		return ;
	}
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccdf4ab50bb9e5a7(cx: Cx) {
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
	i23447dbe87d9726d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd359ed62ce37fd5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd4ac77154bdb5d9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd58c53c6bc4fe80(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd73d92742c72ed7(cx: Cx) {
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
	i9eba99b3a1837d7e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd7f37336de64154(cx: Cx) {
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
	i6290d24bb645ed6f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb1214faebd61ac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v90: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v245: R<1>;
	v10 = k;
	v49 = 0u64;
	v55 = (l64(a3)[first(&v10)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v10, v57);
	v59 = any(&v58);
	if v59 {
		v61 = (cx.fp as u64 + 7936);
		v62 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v64 = (cx.fp as u64 + 41984);
		{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
		{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
		v67 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
		v69 = ceq_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v10, v69);
		v71 = bic_r(v10, v70);
		v72 = any(&v71);
		if v72 {
			'b7: {
				v76 = (words1(v67)[first(&v71)] as u32);
				v77 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v71, a5, a3, v76);
				v79 = lda_u32(add64(a3, splat64(12u64 as u64)), v71);
				v84 = bsl_w(v71, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v79), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = lda_u32(add64(a3, splat64(16u64 as u64)), v71);
				v90 = bsl_w(v71, add64(splat64(a2 as u64), cat_w(mul_r(v67, v86), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v96 = mul64(cat_w(mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v98 = bsl_w(v71, add64(splat64(a4 as u64), v96), splat64(a4 as u64));
				v100 = bsl_w(v71, add64(splat64(a5 as u64), v96), splat64(a5 as u64));
				v103 = add_r(mul_r(sub_r(splat(a27 as u32), v77), splat(16u32 as u32)), a28);
				v104 = lda_u32(a3, v71);
				v109 = lda_u32(add64(v98, mul64(cat_w(add_r(splat(0u32 as u32), v104), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v71);
				v110 = cge_r(v103, v109);
				v111 = v110;
				v112 = bic_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v117 = lda_u32(add64(v100, splat64(360u64 as u64)), v112);
					v118 = cne_r(v117, splat(0u32 as u32));
					v119 = v118;
					v120 = bic_r(v112, v119);
					v122 = lda_u32(add64(v100, splat64(364u64 as u64)), v120);
					v125 = bsl_r(v112, orr_r(v118, cne_r(v122, splat(0u32 as u32))), v110);
					v128 = v125;
					break 'b7;
				} else {
					v128 = v110;
					break 'b7;
				}
			}
			v129 = v128;
			v130 = and_r(v71, v129);
			v131 = orr_r(v70, v130);
			v132 = bic_r(v71, v131);
			v133 = any(&v132);
			if v133 {
				v136 = lda_u32(add64(v84, splat64(0u64 as u64)), v132);
				v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v136);
				v139 = lda_u32(add64(v84, splat64(4u64 as u64)), v132);
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v139);
				v142 = lda_u32(add64(v140, splat64(324u64 as u64)), v132);
				v149 = lda_u32(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v132);
				v150 = lda_u32(v90, v132);
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = add64(v84, splat64(20u64 as u64));
					v161 = lda_u32(v160, v156);
					v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v61, v161);
					v163 = (words1(v150)[first(&v156)] as u32);
					v164 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v137, v162, v140, v103, v163, 3u32);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v156, v166);
					v168 = orr_r(v155, v167);
					v169 = bic_r(v156, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = fla(cx.fp as u64 + 21248, 48);
							v174 = add64(v84, splat64(24u64 as u64));
							v175 = lda_u32(v174, v169);
							v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v175);
							v178 = lda_u32(add64(v84, splat64(64u64 as u64)), v169);
							v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v178);
							v181 = lda_u32(add64(v90, splat64(12u64 as u64)), v169);
							v183 = lda_u32(add64(v90, splat64(8u64 as u64)), v169);
							v184 = fla(cx.fp as u64 + 22784, 48);
							v185 = (l64(v176)[first(&v169)] as u64);
							v187 = eq64(v176, splat64(v185 as u64));
							v188 = bic_r(v169, v187);
							v189 = (l64(v179)[first(&v169)] as u64);
							v191 = eq64(v179, splat64(v189 as u64));
							v192 = bic_r(v169, v191);
							v193 = orr_r(v188, v192);
							v194 = any(&v193);
							if v194 {
								v197 = (l64(v84)[first(&v169)] as u64);
								v198 = (words1(v181)[first(&v169)] as u32);
								v199 = (words1(v183)[first(&v169)] as u32);
								ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v197, v176, v179, 8u32, v198, v199);
								v201 = fla(cx.fp as u64 + 28160, 48);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v169, 48);
								break 'b16;
							} else {
								v204 = (l64(v84)[first(&v169)] as u64);
								v205 = (words1(v181)[first(&v169)] as u32);
								v206 = (words1(v183)[first(&v169)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v204, v185, v189, 8u32, v205, v206);
								v208 = (cx.fp as u64 + 28160);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v208 as u64); 16], &v169, 48);
								break 'b16;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v169, 48);
							v212 = (words1(v150)[first(&v169)] as u32);
							v213 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v137, v140, v103, v212);
							v214 = v213;
							v215 = and_r(v169, v214);
							v216 = bic_r(v169, v214);
							v217 = any(&v215);
							if v217 {
								v220 = lda_u32(add64(v84, splat64(28u64 as u64)), v215);
								v221 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v215, v61, v220);
								v224 = v221;
								break 'b19;
							} else {
								v224 = splat64(v49 as u64);
								break 'b19;
							}
						}
						'b22: {
							v225 = any(&v216);
							if v225 {
								v228 = lda_u32(add64(v84, splat64(16u64 as u64)), v216);
								v229 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v216, v61, v228);
								v230 = bsl_w(v216, v229, v224);
								v233 = v230;
								break 'b22;
							} else {
								v233 = v224;
								break 'b22;
							}
						}
						v235 = lda_u32(add64(v84, splat64(8u64 as u64)), v169);
						v236 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v235);
						v238 = lda_u32(add64(v84, splat64(12u64 as u64)), v169);
						v239 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v238);
						v240 = lda_u32(v160, v169);
						v241 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v240);
						v242 = lda_u32(v174, v169);
						v243 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v242);
						v245 = i4820d6c9af9e6472(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, splat64(v61 as u64), v137, v236, v239, v241, v243, v173, v140, v103, v164, 3u32, v233, and_r(v149, splat(268435455u32 as u32)));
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
		} else {
			return ;
		}
	} else {
		i70c09cfedfd2003d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v55, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdc67787e3ed456a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 352);
	v10 = (cx.fp as u64 + 18176);
	ibbf0c3036f5b2256(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 58368);
	{ let f = [(v12 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), [(v10 as u64); 16], &v1, 352);
	v15 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 352);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 29696, 352);
	cpy(at((cx.fp as u64 + 29696), iota(0), 352), at((cx.fp as u64 + 6912), iota(0), 352), &v1, 352);
	return ;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice01b745b54d069f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if6612081140fe805(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice161175e27be761(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 55296);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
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
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 57856, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
			v134 = (((v113 as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v134);
			i8ad37255599d7aa5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice6ec9ef9b044898(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ic43e60e84230f636(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i463bfd845d9171a1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e5e5a6ef380bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i7fc5f6973939a062(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice845d97ad515549(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla(cx.fp as u64 + 2816, 8);
		zro(at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 2820, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = if04cad934be4a327(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla(cx.fp as u64 + 3584, 8);
						cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
					v59 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla(cx.fp as u64 + 3584, 8);
					cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla(cx.fp as u64 + 3584, 8);
	cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
	return ;
}

/// `sk_label_grow`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice94858dbd2029a8(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v174: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
												continue 'l13;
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
							} else {
								break 'b14;
							}
						}
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v174 = if any(&v4) { v116.wrapping_add(1u32) } else { v116 };
						if v153 {
							if ((v174 < v23)) {
								v116 = v174;
								continue 'l31;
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
	}
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee7553b5bb392b9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v23: u32;
	let mut v24: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v47: u32;
	let mut v90: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v80: u32;
	let mut v85: u32;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v16 = a0.wrapping_add(240u64);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v20, v21, v22) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(v7 as u32));
			'l3: loop {
				'b9: {
					v23 = v20.checked_div(128u32).unwrap_or(0);
					v24 = any(&v2);
					if v24 {
						'b10: {
							v40 = v23.wrapping_mul(128u32);
							v41 = v20.wrapping_add(256u32);
							v42 = (v41 < a2);
							if v42 {
								v47 = v41;
								break 'b10;
							} else {
								v47 = a2;
								break 'b10;
							}
						}
						if ((v40 < v47)) {
							(v30, v31, v32) = (v21, v23, v22);
							'l17: loop {
								'b22: {
									v33 = v30;
									v34 = bic_r(v2, v33);
									v35 = any(&v34);
									if v35 {
										v52 = fla(cx.fp as u64 + 13312, 104);
										cpy(at((cx.fp as u64 + 13312), iota(0), 104), [(v16 as u64); 16], &v34, 104);
										v54 = fla(cx.fp as u64 + 13348, 104);
										v55 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
										v56 = fla(cx.fp as u64 + 13400, 104);
										v57 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
										v64 = bsl_r(v34, add_r(v55, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v57), splat(v31 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), v32);
										v65 = add_r(v64, splat(56u32 as u32));
										v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v34, v65), 1);
										v71 = bsl_r(v34, cne_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v30);
										(v74, v75) = (v71, v64);
										break 'b22;
									} else {
										(v74, v75) = (v30, v32);
										break 'b22;
									}
								}
								if v24 {
									v77 = v31.wrapping_add(1u32);
									if v24 {
										'b29: {
											v80 = v77.wrapping_mul(128u32);
											if v42 {
												v85 = v41;
												break 'b29;
											} else {
												v85 = a2;
												break 'b29;
											}
										}
										if ((v80 < v85)) {
											(v30, v31, v32) = (v74, v77, v75);
											continue 'l17;
										} else {
											(v37, v38) = (v74, v75);
											break 'b9;
										}
									} else {
										(v37, v38) = (v74, v75);
										break 'b9;
									}
								} else {
									(v37, v38) = (v74, v75);
									break 'b9;
								}
							}
						} else {
							(v37, v38) = (v21, v22);
							break 'b9;
						}
					} else {
						(v37, v38) = (v21, v22);
						break 'b9;
					}
				}
				if v24 {
					v90 = v20.wrapping_add(2048u32);
					if v24 {
						if ((v90 < a2)) {
							(v20, v21, v22) = (v90, v37, v38);
							continue 'l3;
						} else {
							v26 = v37;
							break 'b4;
						}
					} else {
						v26 = v37;
						break 'b4;
					}
				} else {
					v26 = v37;
					break 'b4;
				}
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v26;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceea5b5aac7b972b(cx: Cx) {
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
	idcb12620026ea1d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef323da7af5f139(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v29: u64;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v20: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, splat(32u32 as u32), splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = cgt_r(v13, splat(0u32 as u32));
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = a0.wrapping_add(51536u64);
					v32 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), v13), splat(1u32 as u32));
					v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v25, v32), 4);
					v38 = cgt_r(v36, splat(0u32 as u32));
					v39 = and_r(v25, v38);
					v41 = bsl_r(v39, and_r(v13, splat(0xff)), v14);
					v42 = orr_r(v15, v39);
					v43 = bic_r(v25, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, sub_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v18, v19) = (v42, v41);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v1, v18);
		return bsl_r(v20, splat(0u8 as u32), v19);
	}
}

