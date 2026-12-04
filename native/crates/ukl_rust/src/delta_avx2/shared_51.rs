//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fbcdc5d6b0e1803(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i35eabcd1d22924c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc8b78d981513f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i06f77ced3301a739(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80150624e3f127ee(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	'b5: {
		v3 = k;
		v26 = (l64(a0)[first(&v3)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = (l64(a1)[first(&v3)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v3, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v3)] as u64);
		v37 = eq64(a2, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v48 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v49 = sub_r(v48, splat(1u32 as u32));
				v51 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
				v52 = ceq_r(v51, splat(4u32 as u32));
				v53 = v52;
				v54 = and_r(v3, v53);
				v56 = lda_u32(add64(a2, splat64(36u64 as u64)), v54);
				v58 = and_r(v52, ceq_r(v56, splat(1u32 as u32)));
				v59 = v58;
				v60 = and_r(v3, v59);
				v61 = any(&v60);
				if v61 {
					v67 = i36ce9d7f890c0cf9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, a0, a1, a3, a5, a6, v49);
					v69 = lda_u32(add64(a2, splat64(40u64 as u64)), v60);
					v72 = bsl_r(v60, ge64s(v67, cat_w(v69, R([vdupq_n_u32(0); 1]))), v58);
					v75 = v72;
					break 'b6;
				} else {
					v75 = v58;
					break 'b6;
				}
			}
			v76 = v75;
			v77 = and_r(v3, v76);
			v78 = bic_r(v3, v77);
			v79 = any(&v78);
			if v79 {
				(v83, v84) = (v78, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v85 = any(&v83);
						if v85 {
							v101 = clt_r(v84, v49);
							v102 = and_r(v83, v101);
							v103 = any(&v102);
							if v103 {
								v106 = fla(cx.fp as u64 + 8960, 128);
								v109 = add64(v106, mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
								v110 = i36ce9d7f890c0cf9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, a0, a1, a3, a5, a6, v84);
								sta_u64(v109, v102, v110);
								v112 = bic_r(v102, v77);
								v113 = any(&v112);
								if v113 {
									v117 = bsl_r(v112, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84) = (v112, v117);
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
					v87 = fla(cx.fp as u64 + 8960, 128);
					v88 = i8804833a6112bd61(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a0, a1, a2, a4, v87, v49);
					v89 = ceq_r(v88, splat(0u32 as u32));
					v93 = orr_r(v89, cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v94 = and_r(v78, v93);
					v95 = bsl_r(v94, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v96 = orr_r(v77, v94);
					v97 = bic_r(v78, v96);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v121 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v122 = a7;
							v123 = and_r(v97, v122);
							v124 = any(&v123);
							if v124 {
								v128 = lda_u64(add64(a2, splat64(8u64 as u64)), v123);
								v133 = lda_u32(add64(v128, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v123);
								v135 = bsl_r(v123, cge_r(v121, v133), a7);
								v138 = v135;
								break 'b21;
							} else {
								v138 = a7;
								break 'b21;
							}
						}
						'b24: {
							v139 = v138;
							v140 = and_r(v97, v139);
							v141 = any(&v140);
							if v141 {
								v144 = lda_u64(add64(a2, splat64(8u64 as u64)), v140);
								v150 = lda_u32(add64(v144, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v140);
								v152 = bsl_r(v140, clt_r(v121, v150), v138);
								v155 = v152;
								break 'b24;
							} else {
								v155 = v138;
								break 'b24;
							}
						}
						'b27: {
							v156 = v155;
							v157 = and_r(v97, v156);
							v158 = any(&v157);
							if v158 {
								v160 = lda_u64(a2, v157);
								v162 = lda_u32(add64(a2, splat64(24u64 as u64)), v157);
								v167 = lda_u32(add64(v160, mul64(cat_w(add_r(v162, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v157);
								v168 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v167);
								v170 = lda_u64(add64(v168, splat64(600u64 as u64)), v157);
								v176 = lda_u32(add64(v168, add64(v170, cat_w(mul_r(splat(4u32 as u32), v121), R([vdupq_n_u32(0); 1])))), v157);
								v178 = bsl_r(v157, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v176.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v155);
								v181 = v178;
								break 'b27;
							} else {
								v181 = v155;
								break 'b27;
							}
						}
						v182 = bsl_r(v97, v181, v95);
						v65 = v182;
						break 'b5;
					} else {
						v65 = v95;
						break 'b5;
					}
				}
			} else {
				v65 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v63 = i21ff164c48ef3b14(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v26, v30, v35, a3, a4, a5, a6, a7);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802090b33df2a74f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v47: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, v19);
					v36 = iab6e39c53fa5e9b2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ccda70b0aa1a38(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i2dfc292ead283b9e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8100272bd1163b98(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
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
						v66 = i6956365a51d6442f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v55, v65, a2, v20);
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
									v108 = i41195aab1b2ed0fa(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v96, a0, v63);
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
									v117 = i41195aab1b2ed0fa(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v97, a0, v63);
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
				iaee38f141c0a8ef0(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a3);
				v131 = fla(cx.fp as u64 + 61440, 352);
				cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 61440), &v2, 352);
				break 'b12;
			} else {
				i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, v38, a3);
				v135 = fla(cx.fp as u64 + 61440, 352);
				cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 61440), &v2, 352);
				break 'b12;
			}
		}
		cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 21504), &v2, 352);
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
		cpyb((cx.fp as u64 + 32768), (cx.fp as u64 + 10240), &v2, 352);
		return ;
	}
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8133ea3b586955e1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v26: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v13 = and_r(a2, splat(((!63u32)) as u32));
	v14 = add_r(v13, splat(64u32 as u32));
	v16 = clt_r(v14, splat(a1 as u32));
	v17 = bic_r(v1, v16);
	v18 = bsl_r(v17, splat(a1 as u32), v14);
	(v20, v21, v22, v23) = (v1, v13, splat(v7 as u32), v13);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v29 = clt_r(v21, v18);
				v30 = and_r(v20, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = cne_r(v21, a2);
						v35 = v34;
						v36 = and_r(v30, v35);
						v37 = any(&v36);
						if v37 {
							v40 = add_r(splat(v11 as u32), v21);
							v42 = ie695e2fbd71501bf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v36, a0, v40, add_r(splat(v11 as u32), a2));
							v43 = bsl_r(v36, v42, v34);
							v46 = v43;
							break 'b9;
						} else {
							v46 = v34;
							break 'b9;
						}
					}
					v47 = v46;
					v48 = and_r(v30, v47);
					v49 = bic_r(v30, v47);
					v51 = bsl_r(v49, splat(0u32 as u32), bsl_r(v48, splat(1u32 as u32), v22));
					v53 = bsl_r(v30, add_r(v23, v51), v23);
					if v31 {
						v56 = bsl_r(v30, add_r(v21, splat(1u32 as u32)), v21);
						(v20, v21, v22, v23) = (v30, v56, v51, v53);
						continue 'l1;
					} else {
						v26 = v53;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return v26;
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i813bca1324481052(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i33b0f374eca0e536(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8156b72cc0cacf73(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i815968e453972867(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v50: i32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v181: R<2>;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v229: u32;
	let mut v236: u32;
	let mut v231: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v279: u32;
	let mut v286: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v287: u32;
	let mut v288: u32;
	let mut v255: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v257: R<1>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: u32;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v302: bool;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v258: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v304: R<1>;
	let mut v276: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v305: u32;
	let mut v323: R<1>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v50 = 0i32;
		v52 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v92 = (cx.fp as u64 + 65536);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v95);
			v103 = v8.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v9.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v11.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v40.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 68096, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 68096), &v6, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v6, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v169);
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v6) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v6, v176);
				v178 = any(&v177);
				if v178 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 51712, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 51712), &v6, 64);
					break 'b28;
				} else {
					if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v170, v173);
					v185 = (cx.fp as u64 + 51712);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v185 as u64); 8], &v6, 64);
					break 'b28;
				}
			}
			cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v6, 64);
			v189 = (((v168 as u64)) as *const u32).read_unaligned();
			v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v189);
			(v192, v193, v194, v195, v196, v197) = (0u32, splat(v50 as u32), splat(v41 as u32), 0u32, splat(v41 as u32), 0u32);
			'l29: loop {
				'b32: {
					v200 = add_r(splat(v115.wrapping_mul(64u32).wrapping_add(v192) as u32), v87);
					v202 = clt_r(add_r(splat(v192 as u32), v87), splat(64u32 as u32));
					v203 = v202;
					v204 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
					v207 = and_r(v202, clt_r(v200, v204));
					v208 = bic_r(v6, v207);
					v209 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
					v210 = fla(cx.fp as u64 + 42520, 64);
					v211 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 64);
					v216 = lda_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v200)), R([vdupq_n_u32(0); 1]))), v207);
					v218 = bsl_r(v208, splat((0i64 as i32) as u32), bsl_r(v207, v216, v193));
					v220 = cne_r(v218, splat((0i64 as i32) as u32));
					v221 = bic_r(v6, v220);
					v223 = bsl_r(v221, splat(0u32 as u32), bsl_r(v220, splat(1u32 as u32), v194));
					v224 = and_r(v87, splat(7));
					v225 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
					v226 = v88.checked_div(8u32).unwrap_or(0);
					v227 = (v226 <= 1u32);
					if v227 {
						v229 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v236 = v229;
						break 'b32;
					} else {
						'b37: {
							v231 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v233 = ceq_r(v224, splat(0u32 as u32));
							v234 = any(&v233);
							if v234 {
								{ let i = words1(v225); stj_u32(v233, splat(v231 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v252, v253, v254) = (v6, v224, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v255 = any(&v252);
								if v255 {
									v262 = clt_r(v253, splat(v226 as u32));
									v263 = and_r(v252, v262);
									v264 = any(&v263);
									if v264 {
										v270 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v263, v253), 4);
										v272 = bsl_r(v263, add_r(v254, v270), v254);
										if v264 {
											v276 = bsl_r(v263, add_r(v253, splat(8u32 as u32)), v253);
											(v252, v253, v254) = (v263, v276, v272);
											continue 'l41;
										} else {
											v257 = v272;
											break 'b52;
										}
									} else {
										v257 = v254;
										break 'b52;
									}
								} else {
									v257 = v254;
									break 'b52;
								}
							}
							v258 = { let v = words1(v257); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v236 = v258;
							break 'b32;
						}
					}
				}
				'b38: {
					v237 = v195.wrapping_add(v236);
					v239 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v218.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v240 = bic_r(v6, v239);
					v242 = bsl_r(v240, splat(0u32 as u32), bsl_r(v239, splat(1u32 as u32), v196));
					if v227 {
						v279 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v286 = v279;
						break 'b38;
					} else {
						'b44: {
							v281 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v283 = ceq_r(v224, splat(0u32 as u32));
							v284 = any(&v283);
							if v284 {
								{ let i = words1(v225); stj_u32(v283, splat(v281 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v299, v300, v301) = (v6, v224, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v302 = any(&v299);
								if v302 {
									v309 = clt_r(v300, splat(v226 as u32));
									v310 = and_r(v299, v309);
									v311 = any(&v310);
									if v311 {
										v317 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v310, v300), 4);
										v319 = bsl_r(v310, add_r(v301, v317), v301);
										if v311 {
											v323 = bsl_r(v310, add_r(v300, splat(8u32 as u32)), v300);
											(v299, v300, v301) = (v310, v323, v319);
											continue 'l49;
										} else {
											v304 = v319;
											break 'b59;
										}
									} else {
										v304 = v301;
										break 'b59;
									}
								} else {
									v304 = v301;
									break 'b59;
								}
							}
							v305 = { let v = words1(v304); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v286 = v305;
							break 'b38;
						}
					}
				}
				v287 = v197.wrapping_add(v286);
				v288 = v192.wrapping_add(v88);
				if ((v288 < 64u32)) {
					(v192, v193, v194, v195, v196, v197) = (v288, v218, v223, v237, v242, v287);
					continue 'l29;
				} else {
					if v118 {
						v328 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v329 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v330 = fla(cx.fp as u64 + 42524, 64);
						v331 = ld_u32(((cx.fp as u64 + 42524)) as *const u8, iota(0), 64);
						v332 = (((cx.fp as u64 + 42524).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						v333 = 4u32.wrapping_mul(v115);
						(((v329.wrapping_add(((v332.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v237);
						v338 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v339 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v340 = fla(cx.fp as u64 + 42528, 64);
						v341 = ld_u32(((cx.fp as u64 + 42528)) as *const u8, iota(0), 64);
						v342 = (((cx.fp as u64 + 42528).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						(((v339.wrapping_add(((v342.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v287);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8168e962c5dd051d(cx: Cx) {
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
	if8e255a6dbf0409e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i816da2d0b43d01c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i743d0a619a194e06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i82707bd2c1e110d0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81773d5625caefbd(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpyb((cx.fp as u64 + 8960), (cx.fp as u64 + 20992), &v20, 80);
					cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 8960), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i819ffa9149343484(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ic1604c0999bfca0b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i339e00960738bb6e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81e82ce8977acbed(cx: Cx) {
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
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v226: u32;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v238: R<2>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v241: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v448: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v456: R<2>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v459: R<2>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: R<1>;
	let mut v642: R<2>;
	let mut v643: u64;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v653: R<2>;
	let mut v654: u64;
	let mut v655: R<1>;
	let mut v656: u32;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v664: R<2>;
	let mut v665: u64;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v672: R<2>;
	let mut v673: u64;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v676: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: bool;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v410: R<1>;
	let mut v479: R<1>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v686: R<2>;
	let mut v687: u64;
	let mut v689: u32;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: bool;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v628: R<1>;
	let mut v699: R<2>;
	let mut v701: u32;
	let mut v702: u64;
	let mut v704: R<2>;
	let mut v705: u64;
	let mut v707: u32;
	let mut v708: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: u64;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v391: u32;
	let mut v366: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v375: R<2>;
	let mut v379: u32;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v721: R<2>;
	let mut v725: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v382: u32;
	let mut v383: u32;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: bool;
	let mut v386: u64;
	let mut v387: u32;
	let mut v389: u32;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v609: u32;
	let mut v584: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<2>;
	let mut v597: u32;
	let mut v740: R<1>;
	let mut v736: u32;
	let mut v738: R<1>;
	let mut v402: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v600: u32;
	let mut v601: u32;
	let mut v742: i32;
	let mut v604: u64;
	let mut v605: u32;
	let mut v607: u32;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v620: u32;
	let mut v754: R<2>;
	let mut v758: u64;
	let mut v750: u32;
	let mut v751: bool;
	let mut v769: R<1>;
	let mut v765: u32;
	let mut v767: R<1>;
	let mut v771: i32;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v780: R<2>;
	let mut v784: u64;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 101376);
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = fla(cx.fp as u64 + 29184, 208);
				v161 = fla(cx.fp as u64 + 35840, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v102, v105, false);
				v163 = fla(cx.fp as u64 + 103936, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 103936), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v166 = fla(cx.fp as u64 + 42496, 64);
				v167 = v102.wrapping_add(4u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v168);
				v170 = fla(cx.fp as u64 + 29388, 208);
				v171 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v172 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v173 = fla(cx.fp as u64 + 44544, 64);
				v175 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
				v176 = bic_r(v8, v175);
				v177 = any(&v176);
				if v177 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, splat64(v169 as u64), splat(v172 as u32));
					v180 = fla(cx.fp as u64 + 87552, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 87552), &v8, 64);
					break 'b28;
				} else {
					if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v169, v172);
					v184 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v184 as u64); 8], &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
				v188 = (((v167 as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v188);
				v190 = fla(cx.fp as u64 + 84480, 64);
				cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v8, 64);
				v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v193 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v194 = fla(cx.fp as u64 + 84508, 64);
				v195 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v197 = fla(cx.fp as u64 + 84492, 64);
				v198 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v199)) {
					(v202, v203, v204, v205, v206, v207, v208) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v209 = add_r(splat(v202 as u32), v86);
							v211 = clt_r(v209, splat(v199 as u32));
							v212 = bic_r(v8, v211);
							v214 = add_r(splat(v196 as u32), mul_r(splat(4u32 as u32), v209));
							v216 = add64(splat64(v193 as u64), cat_w(v214, R([vdupq_n_u32(0); 1])));
							v217 = ld_u32(base_on(&v211, 0u64.wrapping_add((v193 as u64))), ix_on(v211, v214), 1);
							v219 = bsl_r(v212, splat(0u32 as u32), bsl_r(v211, v217, v203));
							v220 = fla(cx.fp as u64 + 91136, 8);
							v221 = and_r(v86, splat(7));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v223 = v87.checked_div(8u32).unwrap_or(0);
							if ((v223 <= 1u32)) {
								v238 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v243, v244, v245) = (v219, 1u32, v204);
								'l37: loop {
									v246 = { let v = words1(v243); let l = words1(splat(v244 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v247 = iota(cx.lid0 % 32);
									v249 = cge_r(v247, splat(v244 as u32));
									v250 = bic_r(v8, v249);
									v252 = bsl_r(v250, v243, bsl_r(v249, v246, v245));
									v254 = cge_r(v221, splat(v244 as u32));
									v256 = bsl_r(v254, add_r(v243, v252), v243);
									v257 = v244.wrapping_shl(1u32 as u32);
									if ((v257 < 8u32)) {
										(v243, v244, v245) = (v256, v257, v252);
										continue 'l37;
									} else {
										v261 = { let v = words1(v256); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v261; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v263 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v256, v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v266 = fla(cx.fp as u64 + 93956, 8);
										v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v268 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v268 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v270 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v252, v205, v206, v207);
										break 'b49;
									}
								}
							} else {
								v241 = fla(cx.fp as u64 + 94208, 4);
								(v283, v284, v285) = (v219, 1u32, v205);
								'l38: loop {
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v8, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v221, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 8u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v296; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v303 = ceq_r(v221, splat(7u32 as u32));
											v304 = any(&v303);
											if v304 {
												v308 = add64(splat64(v41 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v222); stj_u32(v303, v309, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v223 <= 8u32)) {
												v317 = clt_r(v221, splat(v223 as u32));
												v318 = bic_r(v8, v317);
												v322 = ld_u32(base_on(&v317, 0u64.wrapping_add((v41 as u64))), ix_on(v317, v221), 4);
												v324 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, v322, v206));
												(v334, v335, v336) = (v324, 1u32, v207);
												'l73: loop {
													v337 = { let v = words1(v334); let l = words1(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v339 = cge_r(v287, splat(v335 as u32));
													v340 = bic_r(v8, v339);
													v342 = bsl_r(v340, v334, bsl_r(v339, v337, v336));
													v344 = cge_r(v221, splat(v335 as u32));
													v346 = bsl_r(v344, add_r(v334, v342), v334);
													v347 = v335.wrapping_shl(1u32 as u32);
													if ((v347 < 8u32)) {
														(v334, v335, v336) = (v346, v347, v342);
														continue 'l73;
													} else {
														v351 = fla(cx.fp as u64 + 93952, 8);
														v352 = sub_r(v346, v324);
														v354 = { let v = words1(v352); let l = words1(and_r(v222, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v354, v355), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v359 = fla(cx.fp as u64 + 93956, 8);
														v360 = { let v = words1(v346); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v360, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v327, v328) = (v324, v342);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v117 {
														'b94: {
															if v117 {
																if ((0u32 < v223)) {
																	(v382, v383) = (0u32, 0u32);
																	'l101: loop {
																		v386 = v41.wrapping_add((((v382 as u64)).wrapping_mul(4u64)));
																		v387 = (((v386 as u64)) as *const u32).read_unaligned();
																		(((v386 as u64)) as *mut u32).write_unaligned(v383);
																		v389 = v383.wrapping_add(v387);
																		if v117 {
																			v402 = v382.wrapping_add(1u32);
																			if v117 {
																				if ((v402 < v223)) {
																					(v382, v383) = (v402, v389);
																					continue 'l101;
																				} else {
																					v391 = v389;
																					break 'b94;
																				}
																			} else {
																				v391 = v389;
																				break 'b94;
																			}
																		} else {
																			v391 = v389;
																			break 'b94;
																		}
																	}
																} else {
																	v391 = 0u32;
																	break 'b94;
																}
															} else {
																v391 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v391);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v366 = fla(cx.fp as u64 + 93952, 8);
												v370 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v222, 4);
												v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v370, v371), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v375 = fla(cx.fp as u64 + 93956, 8);
												v379 = (((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v327, v328) = (v206, v207);
												break 'b91;
											}
										}
										v330 = fla(cx.fp as u64 + 93952, 8);
										v331 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v204, v292, v327, v328);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v277 = fla(cx.fp as u64 + 95232, 8);
							v278 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v281 = any(&v211);
							if v281 {
								v410 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v214); stj_u32(v211, add_r(splat(v208 as u32), v410), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v415 = fla(cx.fp as u64 + 91140, 8);
						v416 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v417 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v418 = v208.wrapping_add(v417);
						v419 = v202.wrapping_add(v87);
						if ((v419 < v199)) {
							(v202, v203, v204, v205, v206, v207, v208) = (v419, v219, v273, v274, v275, v276, v418);
							continue 'l31;
						} else {
							v226 = v418;
							break 'b32;
						}
					}
				} else {
					v226 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v227 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v229 = fla(cx.fp as u64 + 84512, 64);
				v230 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v232 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v424, v425, v426, v427, v428, v429, v430) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v431 = add_r(splat(v424 as u32), v86);
							v433 = clt_r(v431, splat(v233 as u32));
							v434 = bic_r(v8, v433);
							v436 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v431));
							v438 = add64(splat64(v228 as u64), cat_w(v436, R([vdupq_n_u32(0); 1])));
							v439 = ld_u32(base_on(&v433, 0u64.wrapping_add((v228 as u64))), ix_on(v433, v436), 1);
							v441 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v439, v425));
							v442 = fla(cx.fp as u64 + 91136, 8);
							v443 = and_r(v86, splat(7));
							v444 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v445 = v87.checked_div(8u32).unwrap_or(0);
							if ((v445 <= 1u32)) {
								v456 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v461, v462, v463) = (v441, 1u32, v426);
								'l52: loop {
									v464 = { let v = words1(v461); let l = words1(splat(v462 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v462 as u32));
									v468 = bic_r(v8, v467);
									v470 = bsl_r(v468, v461, bsl_r(v467, v464, v463));
									v472 = cge_r(v443, splat(v462 as u32));
									v474 = bsl_r(v472, add_r(v461, v470), v461);
									v475 = v462.wrapping_shl(1u32 as u32);
									if ((v475 < 8u32)) {
										(v461, v462, v463) = (v474, v475, v470);
										continue 'l52;
									} else {
										v479 = { let v = words1(v474); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v479; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v481 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v474, v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = fla(cx.fp as u64 + 93956, 8);
										v485 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v486 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v486 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v488 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v470, v427, v428, v429);
										break 'b67;
									}
								}
							} else {
								v459 = fla(cx.fp as u64 + 94208, 4);
								(v501, v502, v503) = (v441, 1u32, v427);
								'l53: loop {
									v504 = { let v = words1(v501); let l = words1(splat(v502 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v505 = iota(cx.lid0 % 32);
									v507 = cge_r(v505, splat(v502 as u32));
									v508 = bic_r(v8, v507);
									v510 = bsl_r(v508, v501, bsl_r(v507, v504, v503));
									v512 = cge_r(v443, splat(v502 as u32));
									v514 = bsl_r(v512, add_r(v501, v510), v501);
									v515 = v502.wrapping_shl(1u32 as u32);
									if ((v515 < 8u32)) {
										(v501, v502, v503) = (v514, v515, v510);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v514; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v521 = ceq_r(v443, splat(7u32 as u32));
											v522 = any(&v521);
											if v522 {
												v526 = add64(splat64(v41 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v444); stj_u32(v521, v527, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v445 <= 8u32)) {
												v535 = clt_r(v443, splat(v445 as u32));
												v536 = bic_r(v8, v535);
												v540 = ld_u32(base_on(&v535, 0u64.wrapping_add((v41 as u64))), ix_on(v535, v443), 4);
												v542 = bsl_r(v536, splat(0u32 as u32), bsl_r(v535, v540, v428));
												(v552, v553, v554) = (v542, 1u32, v429);
												'l97: loop {
													v555 = { let v = words1(v552); let l = words1(splat(v553 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v557 = cge_r(v505, splat(v553 as u32));
													v558 = bic_r(v8, v557);
													v560 = bsl_r(v558, v552, bsl_r(v557, v555, v554));
													v562 = cge_r(v443, splat(v553 as u32));
													v564 = bsl_r(v562, add_r(v552, v560), v552);
													v565 = v553.wrapping_shl(1u32 as u32);
													if ((v565 < 8u32)) {
														(v552, v553, v554) = (v564, v565, v560);
														continue 'l97;
													} else {
														v569 = fla(cx.fp as u64 + 93952, 8);
														v570 = sub_r(v564, v542);
														v572 = { let v = words1(v570); let l = words1(and_r(v444, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v577 = fla(cx.fp as u64 + 93956, 8);
														v578 = { let v = words1(v564); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v578, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v545, v546) = (v542, v560);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v117 {
														'b114: {
															if v117 {
																if ((0u32 < v445)) {
																	(v600, v601) = (0u32, 0u32);
																	'l118: loop {
																		v604 = v41.wrapping_add((((v600 as u64)).wrapping_mul(4u64)));
																		v605 = (((v604 as u64)) as *const u32).read_unaligned();
																		(((v604 as u64)) as *mut u32).write_unaligned(v601);
																		v607 = v601.wrapping_add(v605);
																		if v117 {
																			v620 = v600.wrapping_add(1u32);
																			if v117 {
																				if ((v620 < v445)) {
																					(v600, v601) = (v620, v607);
																					continue 'l118;
																				} else {
																					v609 = v607;
																					break 'b114;
																				}
																			} else {
																				v609 = v607;
																				break 'b114;
																			}
																		} else {
																			v609 = v607;
																			break 'b114;
																		}
																	}
																} else {
																	v609 = 0u32;
																	break 'b114;
																}
															} else {
																v609 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v609);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v584 = fla(cx.fp as u64 + 93952, 8);
												v588 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v444, 4);
												v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v588, v589), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v593 = fla(cx.fp as u64 + 93956, 8);
												v597 = (((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v597 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v545, v546) = (v428, v429);
												break 'b111;
											}
										}
										v548 = fla(cx.fp as u64 + 93952, 8);
										v549 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v426, v510, v545, v546);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v495 = fla(cx.fp as u64 + 95232, 8);
							v496 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v499 = any(&v433);
							if v499 {
								v628 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v436); stj_u32(v433, add_r(splat(v430 as u32), v628), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v633 = fla(cx.fp as u64 + 91140, 8);
						v634 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v635 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v636 = v430.wrapping_add(v635);
						v637 = v424.wrapping_add(v87);
						if ((v637 < v233)) {
							(v424, v425, v426, v427, v428, v429, v430) = (v637, v441, v491, v492, v493, v494, v636);
							continue 'l39;
						} else {
							v448 = v636;
							break 'b40;
						}
					}
				} else {
					v448 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v449 = cne_r(v86, splat(0u32 as u32));
				v450 = v449;
				v451 = bic_r(v8, v450);
				v452 = any(&v451);
				if v452 {
					v642 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v643 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v644 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 84508).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v643.wrapping_add(((v645.wrapping_add(4u32.wrapping_mul(v647)) as u64))) as u64)) as *mut u32).write_unaligned(v226);
					v653 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v654 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v655 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 84512).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v654.wrapping_add(((v656.wrapping_add(4u32.wrapping_mul(v658)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					v664 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v665 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v665.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v226);
					v668 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v669 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v669.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v448);
					v672 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v673 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v674 = fla(cx.fp as u64 + 84528, 64);
					v675 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v676 = (((cx.fp as u64 + 84528).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v673.wrapping_add(((v676.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v452 {
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v451, 64);
					v686 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v687 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v689 = (((v687.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v691 = bsl_r(v451, splat(if ((v689 != 0u32)) { u32::MAX } else { 0 }), v449);
					v694 = v691;
					break 'b70;
				} else {
					v694 = v449;
					break 'b70;
				}
			}
			v695 = v694;
			v696 = bic_r(v8, v695);
			v697 = any(&v696);
			if v697 {
				'b100: {
					v699 = fla(cx.fp as u64 + 46848, 104);
					v701 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v702 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v88, v701);
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v696, 64);
					v704 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v705 = (((cx.fp as u64 + 84480).wrapping_add(first(&v696) as u64 * 64)) as *const u64).read_unaligned();
					v707 = (((v705.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v708 = fla(cx.fp as u64 + 50176, 104);
					v710 = splat(if ((v702 == v702)) { u32::MAX } else { 0 });
					v711 = bic_r(v696, v710);
					v712 = (l64(v160)[first(&v696)] as u64);
					v714 = eq64(v160, splat64(v712 as u64));
					v715 = bic_r(v696, v714);
					v716 = orr_r(v711, v715);
					v717 = any(&v716);
					if v717 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, splat64(v702 as u64), v160, splat(v707 as u32));
						v721 = fla(cx.fp as u64 + 110080, 104);
						cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 110080), &v696, 104);
						break 'b100;
					} else {
						i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v702, v712, v707);
						v725 = (cx.fp as u64 + 110080);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v725 as u64); 8], &v696, 104);
						break 'b100;
					}
				}
				'b115: {
					cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v696, 104);
					i848f8e43d51f47f2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v166, v189, v699, 2u32, v113);
					v730 = v113.wrapping_add(360u64);
					v731 = (((v730 as u64)) as *const u32).read_unaligned();
					v732 = (v731 != 0u32);
					if v732 {
						v740 = splat(if v732 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v736 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v738 = bsl_r(v696, splat(if ((v736 != 0u32)) { u32::MAX } else { 0 }), splat(if v732 { u32::MAX } else { 0 }));
						v740 = v738;
						break 'b115;
					}
				}
				'b127: {
					v742 = (words1(and_r(v740, splat(1)))[first(&v696)] as i32);
					if ((!((v742 != 0)))) {
						'b130: {
							v746 = fla(cx.fp as u64 + 53504, 472);
							v747 = any(&v715);
							if v747 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
								v754 = fla(cx.fp as u64 + 121344, 472);
								cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 121344), &v696, 472);
								break 'b130;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
								v758 = (cx.fp as u64 + 121344);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), [(v758 as u64); 8], &v696, 472);
								break 'b130;
							}
						}
						iee99657205eb12ac(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v189, v746, v113);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v750 = (((v730 as u64)) as *const u32).read_unaligned();
					v751 = (v750 != 0u32);
					if v751 {
						v769 = splat(if v751 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v765 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v767 = bsl_r(v696, splat(if ((v765 != 0u32)) { u32::MAX } else { 0 }), splat(if v751 { u32::MAX } else { 0 }));
						v769 = v767;
						break 'b135;
					}
				}
				v771 = (words1(and_r(v769, splat(1)))[first(&v696)] as i32);
				if ((!((v771 != 0)))) {
					'b140: {
						v775 = fla(cx.fp as u64 + 68608, 472);
						v776 = any(&v715);
						if v776 {
							ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
							v780 = fla(cx.fp as u64 + 121344, 472);
							cpyb((cx.fp as u64 + 68608), (cx.fp as u64 + 121344), &v696, 472);
							break 'b140;
						} else {
							i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v712, v189);
							v784 = (cx.fp as u64 + 121344);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), [(v784 as u64); 8], &v696, 472);
							break 'b140;
						}
					}
					i95e2cb86a60498f0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v189, v775, v113);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f85c02ca0a4733(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v17: i32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v39: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v67: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v98: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v100: R<1>;
	let mut v136: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = 0i32;
		v18 = (l64(a0)[first(&v4)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			(v34, v35, v36) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v53 = lda_u32(add64(a1, splat64(56u64 as u64)), v34);
						v55 = clt_r(v35, v53);
						v56 = and_r(v34, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, a1, a2, v35);
							v62 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, 0u64, 0u32, v36, v60);
							v63 = bsl_w(v56, v62, v36);
							if v57 {
								v67 = bsl_r(v56, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36) = (v56, v67, v63);
								continue 'l3;
							} else {
								v39 = v63;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v39, 24301u64);
				v41 = lda_u64(a0, v4);
				v43 = lda_u64(add64(v41, splat64(616u64 as u64)), v4);
				v45 = add64(v41, v43);
				v46 = lda_u64(a0, v4);
				v48 = lda_u32(add64(v46, splat64(632u64 as u64)), v4);
				v50 = and_r((lo::<1, 2>(v40)), v48);
				(v70, v71, v72, v73, v74) = (v4, v50, splat(v11 as u32), splat(v17 as u32), v8);
				'l12: loop {
					'b16: {
						v78 = { let a = l64(add64(v45, mul64(cat_w(v71, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v79 = bsl_r(v70, v78, v72);
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v70, v81);
						v83 = bsl_r(v82, splat((0i64 as i32) as u32), v73);
						v84 = orr_r(v74, v82);
						v85 = bic_r(v70, v84);
						v86 = any(&v85);
						if v86 {
							(v95, v96, v97) = (v85, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v98 = any(&v95);
									if v98 {
										v106 = lda_u32(add64(a1, splat64(56u64 as u64)), v95);
										v109 = and_r(clt_r(v96, v106), v97);
										v110 = and_r(v95, v109);
										v111 = any(&v110);
										if v111 {
											v114 = lda_u64(a0, v110);
											v116 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, v114, sub_r(v79, splat(1u32 as u32)), v96);
											v117 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, a1, a2, v96);
											v119 = bsl_r(v110, eq64(v116, v117), v97);
											v120 = bic_r(v110, v84);
											v121 = any(&v120);
											if v121 {
												v125 = bsl_r(v120, add_r(v96, splat(1u32 as u32)), v96);
												(v95, v96, v97) = (v120, v125, v119);
												continue 'l15;
											} else {
												v100 = v119;
												break 'b23;
											}
										} else {
											v100 = v97;
											break 'b23;
										}
									} else {
										v100 = v97;
										break 'b23;
									}
								}
								v101 = v100;
								v102 = and_r(v85, v101);
								v103 = any(&v102);
								if v103 {
									v128 = lda_u64(a0, v102);
									v129 = if5e2d9be170ab347(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v102, v128, v71);
									v130 = bsl_r(v102, v129, v83);
									v131 = orr_r(v84, v102);
									(v90, v91) = (v131, v130);
									break 'b16;
								} else {
									(v90, v91) = (v84, v83);
									break 'b16;
								}
							}
						} else {
							(v90, v91) = (v84, v83);
							break 'b16;
						}
					}
					v92 = bic_r(v70, v90);
					v93 = any(&v92);
					if v93 {
						v136 = bsl_r(v92, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
						if v93 {
							(v70, v71, v72, v73, v74) = (v92, v136, v79, v91, v90);
							continue 'l12;
						} else {
							v32 = v91;
							break 'b4;
						}
					} else {
						v32 = v91;
						break 'b4;
					}
				}
			}
		} else {
			v30 = ia780776e990c4696(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

