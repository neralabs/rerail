//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `atoms_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3286920a987ed7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb9518a6863e925b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i98752d8960e82817(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ib4f4f4a95fab66b1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb9bd657ad9d6f03(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v1 = k;
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(v10, a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v22 = add_r(splat(48u32 as u32), v10);
					v25 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
					v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
					v31 = bsl_w(v18, orr_r(v11, shlv64(v26, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v10), R([vdupq_n_u32(0); 1]))), splat(63)))), v11);
					if v19 {
						v35 = bsl_r(v18, add_r(v10, splat(1u32 as u32)), v10);
						(v9, v10, v11) = (v18, v35, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibba627e9cb5ce5fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v187: u64;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<2>;
	v10 = k;
	v52 = (l64(a3)[first(&v10)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v10, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 41472);
		{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v10, v66);
		v68 = bic_r(v10, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words1(v64)[first(&v68)] as u32);
				v74 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v68);
				v87 = bsl_w(v68, add64(splat64(a2 as u64), cat_w(mul_r(v64, v83), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v93 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v95 = bsl_w(v68, add64(splat64(a4 as u64), v93), splat64(a4 as u64));
				v97 = bsl_w(v68, add64(splat64(a5 as u64), v93), splat64(a5 as u64));
				v100 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(16u32 as u32)), a28);
				v101 = lda_u32(a3, v68);
				v106 = lda_u32(add64(v95, mul64(cat_w(add_r(splat(0u32 as u32), v101), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
				v107 = cge_r(v100, v106);
				v108 = v107;
				v109 = bic_r(v68, v108);
				v110 = any(&v109);
				if v110 {
					v114 = lda_u32(add64(v97, splat64(360u64 as u64)), v109);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = bic_r(v109, v116);
					v119 = lda_u32(add64(v97, splat64(364u64 as u64)), v117);
					v122 = bsl_r(v109, orr_r(v115, cne_r(v119, splat(0u32 as u32))), v107);
					v125 = v122;
					break 'b7;
				} else {
					v125 = v107;
					break 'b7;
				}
			}
			v126 = v125;
			v127 = and_r(v68, v126);
			v128 = orr_r(v67, v127);
			v129 = bic_r(v68, v128);
			v130 = any(&v129);
			if v130 {
				v133 = lda_u32(add64(v81, splat64(0u64 as u64)), v129);
				v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v133);
				v136 = lda_u32(add64(v81, splat64(4u64 as u64)), v129);
				v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v136);
				v138 = add64(v81, splat64(20u64 as u64));
				v139 = lda_u32(v138, v129);
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v139);
				v141 = lda_u32(v87, v129);
				v142 = (words1(v141)[first(&v129)] as u32);
				v143 = i269bba0499a50528(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v134, v140, v137, v100, v142, 3u32);
				v145 = ceq_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v129, v145);
				v147 = orr_r(v128, v146);
				v148 = bic_r(v129, v147);
				v149 = any(&v148);
				if v149 {
					'b14: {
						v152 = fla(cx.fp as u64 + 20736, 48);
						v153 = add64(v81, splat64(24u64 as u64));
						v154 = lda_u32(v153, v148);
						v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v154);
						v157 = lda_u32(add64(v81, splat64(64u64 as u64)), v148);
						v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v157);
						v160 = lda_u32(add64(v87, splat64(12u64 as u64)), v148);
						v162 = lda_u32(add64(v87, splat64(8u64 as u64)), v148);
						v163 = fla(cx.fp as u64 + 22272, 48);
						v164 = (l64(v155)[first(&v148)] as u64);
						v166 = eq64(v155, splat64(v164 as u64));
						v167 = bic_r(v148, v166);
						v168 = (l64(v158)[first(&v148)] as u64);
						v170 = eq64(v158, splat64(v168 as u64));
						v171 = bic_r(v148, v170);
						v172 = orr_r(v167, v171);
						v173 = any(&v172);
						if v173 {
							v176 = (l64(v81)[first(&v148)] as u64);
							v177 = (words1(v160)[first(&v148)] as u32);
							v178 = (words1(v162)[first(&v148)] as u32);
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v176, v155, v158, 8u32, v177, v178);
							v180 = fla(cx.fp as u64 + 27648, 48);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v148, 48);
							break 'b14;
						} else {
							v183 = (l64(v81)[first(&v148)] as u64);
							v184 = (words1(v160)[first(&v148)] as u32);
							v185 = (words1(v162)[first(&v148)] as u32);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v183, v164, v168, 8u32, v184, v185);
							v187 = (cx.fp as u64 + 27648);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v187 as u64); 16], &v148, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v148, 48);
					v192 = lda_u32(add64(v81, splat64(8u64 as u64)), v148);
					v193 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v192);
					v195 = lda_u32(add64(v81, splat64(12u64 as u64)), v148);
					v196 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v195);
					v197 = lda_u32(v138, v148);
					v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v197);
					v199 = lda_u32(v153, v148);
					v200 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v199);
					v201 = i0bcf7109291b52fd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, splat64(v58 as u64), v134, v193, v196, v198, v200, v152, v137, v100, v143, 3u32, splat64(0u64 as u64), splat(0u32 as u32));
					v203 = lda_u32(add64(v137, splat64(324u64 as u64)), v148);
					v209 = add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v100), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
					sta_u32(v209, v148, orr_r(splat(805306368u32 as u32), v201));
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
		i1762a08b47baa0ca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbc0a93370fa2a9c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbcf5851bf117dad(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v31: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, splat(0u32 as u32), v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(v25, a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<1, 2>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<1, 2>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v56 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v35, v56, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = idda98ac68ce6d201(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbd3f52482d1a042(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i5c80ce2ad48374bd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ieab93245edb3d3d6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbf144aa4277f3e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v85: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v79: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v121: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v114: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v214: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v19 = (l64(a0)[first(&v3)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = (l64(a1)[first(&v3)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v3);
			v33 = lda_u32(add64(v31, splat64(0u64 as u64)), v3);
			v34 = sub_r(v33, splat(1u32 as u32));
			v35 = lda_u64(a1, v3);
			v36 = add64(a1, splat64(36u64 as u64));
			v37 = lda_u32(v36, v3);
			v42 = lda_u32(add64(v35, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v43 = add_r(a2, splat(1u32 as u32));
			v44 = lda_u64(v30, v3);
			v45 = i2015d8fddc062cf6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v44, v34);
			(v51, v52) = (v3, a2);
			'l3: loop {
				'b9: {
					v53 = any(&v51);
					if v53 {
						'b10: {
							v55 = cgt_r(v52, splat(0u32 as u32));
							v56 = v55;
							v57 = and_r(v51, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(a1, v57);
								v62 = lda_u32(v36, v57);
								v68 = lda_u32(add64(v61, cat_w(add_r(v62, mul_r(splat(4u32 as u32), sub_r(v52, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v57);
								v69 = i77f4e77f4079006d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v57, a0, v45, v34, v68, v42);
								v70 = bsl_r(v57, v69, v55);
								v73 = v70;
								break 'b10;
							} else {
								v73 = v55;
								break 'b10;
							}
						}
						v74 = v73;
						v75 = and_r(v51, v74);
						v76 = any(&v75);
						if v76 {
							v79 = bsl_r(v75, sub_r(v52, splat(1u32 as u32)), v52);
							(v51, v52) = (v75, v79);
							continue 'l3;
						} else {
							(v82, v83, v84) = (v3, v43, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v82, v83, v84) = (v3, v43, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v85 = any(&v82);
						if v85 {
							'b18: {
								v87 = lda_u64(a1, v82);
								v89 = lda_u32(add64(v87, splat64(0u64 as u64)), v82);
								v90 = bsl_r(v82, v89, v84);
								v91 = clt_r(v83, v90);
								v92 = v91;
								v93 = and_r(v82, v92);
								v94 = any(&v93);
								if v94 {
									v97 = lda_u64(a1, v93);
									v98 = lda_u32(v36, v93);
									v103 = lda_u32(add64(v97, cat_w(add_r(v98, mul_r(splat(4u32 as u32), v83)), R([vdupq_n_u32(0); 1]))), v93);
									v104 = i77f4e77f4079006d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v93, a0, v45, v34, v103, v42);
									v105 = bsl_r(v93, v104, v91);
									v108 = v105;
									break 'b18;
								} else {
									v108 = v91;
									break 'b18;
								}
							}
							v109 = v108;
							v110 = and_r(v82, v109);
							v111 = any(&v110);
							if v111 {
								v114 = bsl_r(v110, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84) = (v110, v114, v90);
								continue 'l9;
							} else {
								(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v121 = any(&v117);
							if v121 {
								v129 = clt_r(v118, v83);
								v130 = and_r(v117, v129);
								v131 = any(&v130);
								if v131 {
									v134 = cne_r(v118, a2);
									v135 = v134;
									v136 = and_r(v130, v135);
									v137 = lda_u64(a1, v136);
									v139 = lda_u32(add64(a1, splat64(40u64 as u64)), v136);
									v144 = lda_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v118)), R([vdupq_n_u32(0); 1]))), v136);
									v147 = and_r(v134, ceq_r(v144, splat(1u32 as u32)));
									v148 = and_r(v130, v147);
									v149 = bsl_r(v148, splat(if false { u32::MAX } else { 0 }), v119);
									v150 = orr_r(v120, v148);
									v151 = bic_r(v130, v150);
									v152 = any(&v151);
									if v152 {
										v156 = bsl_r(v151, add_r(v118, splat(1u32 as u32)), v118);
										(v117, v118, v119, v120) = (v151, v156, v149, v150);
										continue 'l17;
									} else {
										(v123, v124) = (v150, v149);
										break 'b25;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b25;
								}
							} else {
								(v123, v124) = (v120, v119);
								break 'b25;
							}
						}
						v125 = bic_r(v3, v123);
						v126 = any(&v125);
						if v126 {
							'b32: {
								v159 = fla(cx.fp as u64 + 10240, 352);
								v160 = add64(a0, splat64(200u64 as u64));
								v161 = lda_u32(v160, v125);
								v163 = lda_u64(add64(a0, splat64(176u64 as u64)), v125);
								v164 = fla(cx.fp as u64 + 21504, 352);
								v165 = (l64(a0)[first(&v125)] as u64);
								v167 = eq64(a0, splat64(v165 as u64));
								v168 = bic_r(v125, v167);
								v169 = (l64(v163)[first(&v125)] as u64);
								v171 = eq64(v163, splat64(v169 as u64));
								v172 = bic_r(v125, v171);
								v173 = orr_r(v168, v172);
								v174 = any(&v173);
								if v174 {
									if77212f70ea2f442(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, a0, v161, v163, v42, v45, v34);
									v178 = fla(cx.fp as u64 + 64000, 352);
									cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v125, 352);
									break 'b32;
								} else {
									iad1234395c70aa7b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, v165, v161, v169, v42, v45, v34);
									v182 = fla(cx.fp as u64 + 64000, 352);
									cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v125, 352);
									break 'b32;
								}
							}
							cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v125, 352);
							v186 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, v159);
							(v188, v189, v190, v191) = (v125, v186, v123, v124);
							'l33: loop {
								'b38: {
									v192 = any(&v188);
									if v192 {
										v200 = cne_r(v189, splat(4294967295u32 as u32));
										v201 = and_r(v188, v200);
										v202 = any(&v201);
										if v202 {
											v205 = lda_u32(v160, v201);
											v206 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v201, a0, v205, v189, v34);
											(v209, v210, v211) = (v201, v52, splat(if false { u32::MAX } else { 0 }));
											'l39: loop {
												'b44: {
													v212 = any(&v209);
													if v212 {
														v224 = clt_r(v210, v83);
														v227 = and_r(v224, ceq_r(v211, R([vdupq_n_u32(0); 1])));
														v228 = and_r(v209, v227);
														v229 = any(&v228);
														if v229 {
															'b49: {
																v232 = lda_u64(a1, v228);
																v234 = lda_u32(add64(a1, splat64(40u64 as u64)), v228);
																v235 = mul_r(splat(4u32 as u32), v210);
																v239 = lda_u32(add64(v232, cat_w(add_r(v234, v235), R([vdupq_n_u32(0); 1]))), v228);
																v240 = cne_r(v239, splat(1u32 as u32));
																v241 = v240;
																v242 = and_r(v228, v241);
																v243 = any(&v242);
																if v243 {
																	v246 = lda_u64(a1, v242);
																	v247 = lda_u32(v36, v242);
																	v251 = lda_u32(add64(v246, cat_w(add_r(v247, v235), R([vdupq_n_u32(0); 1]))), v242);
																	v252 = i95fd0e223133f2a8(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v242, a0, v251, v34);
																	v254 = bsl_r(v242, eq64(v252, v206), v240);
																	v257 = v254;
																	break 'b49;
																} else {
																	v257 = v240;
																	break 'b49;
																}
															}
															v258 = bsl_r(v228, v257, v211);
															v259 = bic_r(v228, v190);
															v260 = any(&v259);
															if v260 {
																v263 = bsl_r(v259, add_r(v210, splat(1u32 as u32)), v210);
																(v209, v210, v211) = (v259, v263, v258);
																continue 'l39;
															} else {
																v214 = v258;
																break 'b44;
															}
														} else {
															v214 = v211;
															break 'b44;
														}
													} else {
														v214 = v211;
														break 'b44;
													}
												}
												v215 = bic_r(v201, v190);
												v217 = ceq_r(v214, R([vdupq_n_u32(0); 1]));
												v218 = and_r(v215, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v191);
												v220 = orr_r(v190, v218);
												v221 = bic_r(v201, v220);
												v222 = any(&v221);
												if v222 {
													v266 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v221, v159);
													v267 = bsl_r(v221, v266, v189);
													(v188, v189, v190, v191) = (v221, v267, v220, v219);
													continue 'l33;
												} else {
													(v194, v195) = (v220, v219);
													break 'b38;
												}
											}
										} else {
											(v194, v195) = (v190, v191);
											break 'b38;
										}
									} else {
										(v194, v195) = (v190, v191);
										break 'b38;
									}
								}
								v196 = bic_r(v125, v194);
								v197 = bsl_r(v196, splat(if true { u32::MAX } else { 0 }), v195);
								v49 = v197;
								break 'b4;
							}
						} else {
							v49 = v124;
							break 'b4;
						}
					}
				}
			}
		} else {
			v47 = ib13382f1122b553b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, v23, a2);
			v49 = v47;
			break 'b4;
		}
	}
	return v49;
}

/// `wave_head_size`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc28aa6abbd3f08d(cx: Cx) {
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
	i5fba813fc8c896db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc6fe5492e944c72(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, splat64(a0 as u64), a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc8e9f5ea9c3636b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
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
							v42 = id97134308b628ccc(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v36, a0, v40, add_r(splat(v11 as u32), a2));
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

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcdc1058aeab9e90(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v23: i64;
	let mut v26: u64;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v133: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v135: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v251: bool;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v253: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v197: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v210: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v336: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v299: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v348: bool;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v312: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v788: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v795: R<1>;
	let mut v796: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v350: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v582: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v807: R<2>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v816: R<1>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v393: bool;
	let mut v606: bool;
	let mut v583: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v827: bool;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v395: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v829: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v887: R<1>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v645: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v841: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v850: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v866: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v830: R<1>;
	let mut v831: R<2>;
	let mut v832: R<1>;
	let mut v904: bool;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v659: R<1>;
	let mut v676: R<1>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v880: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v906: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v695: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v907: R<2>;
	let mut v908: R<1>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v557: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v697: R<2>;
	let mut v923: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v737: R<2>;
	let mut v738: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v754: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v698: R<2>;
	let mut v699: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v508: bool;
	let mut v768: R<1>;
	let mut v964: R<1>;
	let mut v968: R<2>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v925: R<1>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<2>;
	let mut v937: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v946: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v981: R<1>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v539: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v553: R<1>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v23 = 0i64;
		v26 = 0u64;
		v39 = (l64(a0)[first(&v7)] as u64);
		v41 = eq64(a0, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = (l64(a1)[first(&v7)] as u64);
		v45 = eq64(a1, splat64(v43 as u64));
		v46 = bic_r(v7, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v7)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v7, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			'b8: {
				v58 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v62 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v66 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v70 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v74 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v78 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v82 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v86 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v87 = ceq_r(v58, splat(1u32 as u32));
				v88 = ceq_r(v58, splat(3u32 as u32));
				v90 = orr_r(v87, v88);
				v91 = and_r(v7, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ceq_r(v62, splat(0u32 as u32));
					v100 = and_r(v91, v99);
					v101 = bic_r(v91, v100);
					v102 = any(&v101);
					if v102 {
						v112 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v113 = cat_w(v62, R([vdupq_n_u32(0); 1]));
						v115 = lo::<1, 2>(bsl_w(v101, { let w0 = l64(v112); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v116 = add64(v112, splat64(63u64 as u64));
						v118 = add64(bsl_w(v101, { let w0 = l64(v116); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v121 = lt64(v118, cat_w(v66, R([vdupq_n_u32(0); 1])));
						v122 = bic_r(v101, v121);
						v124 = bsl_r(v122, v66, (lo::<1, 2>(v118)));
						(v127, v128, v129, v130, v131, v132) = (v101, v115, splat64(v23 as u64), splat64(v26 as u64), splat64(v26 as u64), splat64(0u64 as u64));
						'l9: loop {
							'b18: {
								v133 = any(&v127);
								if v133 {
									v140 = clt_r(v128, v124);
									v141 = and_r(v127, v140);
									v142 = any(&v141);
									if v142 {
										'b27: {
											v145 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v141, a0, a3, v128);
											v146 = v145;
											v148 = sub64(v146, v78);
											v149 = v88;
											v150 = and_r(v141, v149);
											v151 = any(&v150);
											if v151 {
												v154 = cat_w(v128, R([vdupq_n_u32(0); 1]));
												v157 = mul64(v154, cat_w((lo::<1, 2>(v82)), R([vdupq_n_u32(0); 1])));
												v158 = cat_w(v128, R([vdupq_n_u32(0); 1]));
												v164 = shl64(mul64(v158, sar64(v82, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
												v168 = bsl_w(v150, add64(v164, shr64(v157, (16u64 as u32) % 64)), v129);
												v170 = sub64(v148, v168);
												v173 = bsl_w(v150, sub64(v170, v86), v148);
												(v176, v177) = (v173, v168);
												break 'b27;
											} else {
												(v176, v177) = (v148, v129);
												break 'b27;
											}
										}
										v179 = mul64(cat_w(v128, R([vdupq_n_u32(0); 1])), v113);
										v181 = ge64(v179, add64(v112, splat64(64u64 as u64)));
										v185 = orr_r(v181, ge64(v112, add64(v179, v113)));
										v186 = and_r(v141, v185);
										v187 = bsl_w(v186, splat64(0u64 as u64), v130);
										v188 = bic_r(v141, v186);
										v190 = ge64(v179, v112);
										v191 = and_r(v188, v190);
										v192 = bic_r(v188, v190);
										v197 = bsl_w(v191, shlv64(v176, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v179, v112))), R([vdupq_n_u32(0); 1]))), splat(63))), v131);
										v202 = bsl_w(v192, shrv64(v176, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v112, v179))), R([vdupq_n_u32(0); 1]))), splat(63))), v197);
										v203 = bsl_w(v188, v202, v187);
										v205 = bsl_w(v141, orr_r(v132, v203), v132);
										v206 = bic_r(v141, v100);
										v207 = any(&v206);
										if v207 {
											v210 = bsl_r(v206, add_r(v128, splat(1u32 as u32)), v128);
											(v127, v128, v129, v130, v131, v132) = (v206, v210, v177, v203, v202, v205);
											continue 'l9;
										} else {
											v135 = v205;
											break 'b18;
										}
									} else {
										v135 = v132;
										break 'b18;
									}
								} else {
									v135 = v132;
									break 'b18;
								}
							}
							v136 = bsl_w(v101, v135, splat64(0u64 as u64));
							v137 = orr_r(v100, v101);
							(v105, v106, v107) = (v137, v135, v136);
							break 'b8;
						}
					} else {
						(v105, v106, v107) = (v100, splat64(0u64 as u64), splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v105, v106, v107) = (v15, splat64(0u64 as u64), splat64(v26 as u64));
					break 'b8;
				}
			}
			v108 = bic_r(v7, v105);
			v109 = any(&v108);
			if v109 {
				'b20: {
					v214 = ceq_r(v58, splat(2u32 as u32));
					v215 = and_r(v108, v214);
					v216 = any(&v215);
					if v216 {
						v220 = ceq_r(a4, splat(0u32 as u32));
						v221 = bic_r(v215, v220);
						v222 = bsl_r(v221, v70, v62);
						v224 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v225 = cat_w(v222, R([vdupq_n_u32(0); 1]));
						v227 = lo::<1, 2>(bsl_w(v215, { let w0 = l64(v224); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v228 = add64(v224, splat64(63u64 as u64));
						v230 = add64(bsl_w(v215, { let w0 = l64(v228); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v233 = lt64(v230, cat_w(v74, R([vdupq_n_u32(0); 1])));
						v234 = bic_r(v215, v233);
						v236 = bsl_r(v234, v74, (lo::<1, 2>(v230)));
						(v245, v246, v247, v248, v249, v250) = (v215, v227, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), v106);
						'l19: loop {
							'b30: {
								v251 = any(&v245);
								if v251 {
									v259 = clt_r(v246, v236);
									v260 = and_r(v245, v259);
									v261 = any(&v260);
									if v261 {
										'b40: {
											v264 = i24ba35abdfe4f1ee(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v260, a0, a3, v246);
											v265 = and_r(v260, v220);
											v266 = bic_r(v260, v220);
											v267 = any(&v265);
											if v267 {
												v270 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v265, a0, a3, v264);
												v271 = v270;
												v274 = bsl_w(v265, sub64(v271, v78), v247);
												v277 = v274;
												break 'b40;
											} else {
												v277 = v247;
												break 'b40;
											}
										}
										v279 = bsl_w(v266, cat_w(v264, R([vdupq_n_u32(0); 1])), v277);
										v281 = mul64(cat_w(v246, R([vdupq_n_u32(0); 1])), v225);
										v283 = ge64(v281, add64(v224, splat64(64u64 as u64)));
										v287 = orr_r(v283, ge64(v224, add64(v281, v225)));
										v288 = and_r(v260, v287);
										v289 = bsl_w(v288, splat64(0u64 as u64), v248);
										v290 = bic_r(v260, v288);
										v292 = ge64(v281, v224);
										v293 = and_r(v290, v292);
										v294 = bic_r(v290, v292);
										v299 = bsl_w(v293, shlv64(v279, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v281, v224))), R([vdupq_n_u32(0); 1]))), splat(63))), v249);
										v304 = bsl_w(v294, shrv64(v279, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v224, v281))), R([vdupq_n_u32(0); 1]))), splat(63))), v299);
										v305 = bsl_w(v290, v304, v289);
										v307 = bsl_w(v260, orr_r(v250, v305), v250);
										v308 = bic_r(v260, v105);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, add_r(v246, splat(1u32 as u32)), v246);
											(v245, v246, v247, v248, v249, v250) = (v308, v312, v279, v305, v304, v307);
											continue 'l19;
										} else {
											v253 = v307;
											break 'b30;
										}
									} else {
										v253 = v250;
										break 'b30;
									}
								} else {
									v253 = v250;
									break 'b30;
								}
							}
							v254 = bic_r(v215, v105);
							v255 = bsl_w(v254, v253, v107);
							v256 = orr_r(v105, v254);
							(v239, v240, v241) = (v256, v253, v255);
							break 'b20;
						}
					} else {
						(v239, v240, v241) = (v105, v106, v107);
						break 'b20;
					}
				}
				v242 = bic_r(v108, v239);
				v243 = any(&v242);
				if v243 {
					'b39: {
						v316 = ceq_r(v58, splat(4u32 as u32));
						v317 = and_r(v242, v316);
						v318 = any(&v317);
						if v318 {
							'b42: {
								v322 = lda_u64(add64(a0, splat64(240u64 as u64)), v317);
								v324 = ceq_r(a4, splat(0u32 as u32));
								v325 = and_r(v317, v324);
								v326 = any(&v325);
								if v326 {
									v336 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									(v345, v346, v347) = (v325, v74, splat(0u32 as u32));
									'l41: loop {
										'b55: {
											v348 = any(&v345);
											if v348 {
												v354 = cgt_r(sub_r(v346, v347), splat(1u32 as u32));
												v355 = and_r(v345, v354);
												v356 = any(&v355);
												if v356 {
													v360 = R(core::array::from_fn(|r| vshlq_u32(add_r(v347, v346).0[r], vdupq_n_s32(-1))));
													v362 = lda_u32(add64(a3, splat64(24u64 as u64)), v355);
													v364 = lda_u32(add64(a3, splat64(28u64 as u64)), v355);
													v370 = lda_u64(add64(v322, cat_w(add_r(add_r(v362, mul_r(v360, v364)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v355);
													v372 = ge64(v336, v370);
													v373 = and_r(v355, v372);
													v374 = bic_r(v355, v372);
													v375 = bsl_r(v373, v360, v347);
													v376 = bsl_r(v374, v360, v346);
													v377 = bic_r(v355, v239);
													(v345, v346, v347) = (v377, v376, v375);
													continue 'l41;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
										v350 = bic_r(v325, v239);
										(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v350, v347, v15, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v240);
										'l61: loop {
											'b78: {
												v393 = any(&v380);
												if v393 {
													v400 = clt_r(v381, v74);
													v401 = and_r(v380, v400);
													v402 = any(&v401);
													if v402 {
														'b98: {
															v406 = lda_u32(add64(a3, splat64(24u64 as u64)), v401);
															v408 = lda_u32(add64(a3, splat64(28u64 as u64)), v401);
															v410 = add_r(v406, mul_r(v381, v408));
															v414 = lda_u64(add64(v322, cat_w(add_r(v410, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v401);
															v415 = add64(v336, splat64(64u64 as u64));
															v417 = ge64(v414, v415);
															v418 = and_r(v401, v417);
															v419 = orr_r(v382, v418);
															v420 = bic_r(v401, v419);
															v421 = bic_r(v420, v239);
															v422 = any(&v421);
															if v422 {
																v427 = lda_u64(add64(v322, cat_w(v410, R([vdupq_n_u32(0); 1]))), v421);
																v431 = lda_u64(add64(v322, cat_w(add_r(v410, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v421);
																v432 = v431;
																v433 = v427;
																v434 = sub64(v432, v433);
																v435 = { let w0 = l64(v434); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v437 = bsl_r(v421, (lo::<1, 2>(v435)), v383);
																v439 = bsl_r(v421, sub_r(splat(64u32 as u32), v437), v384);
																v440 = mul_r(v381, splat(128u32 as u32));
																v441 = sub_r(v66, v440);
																v443 = clt_r(splat(128u32 as u32), v441);
																v444 = and_r(v421, v443);
																v445 = bic_r(v421, v443);
																v447 = bsl_r(v445, v441, bsl_r(v444, splat(128u32 as u32), v385));
																v448 = bsl_r(v421, v447, v386);
																v450 = ceq_r(v439, splat(0u32 as u32));
																v451 = and_r(v421, v450);
																v452 = bic_r(v421, v419);
																v453 = bic_r(v452, v451);
																v454 = bic_r(v453, v239);
																v455 = any(&v454);
																if v455 {
																	'b110: {
																		v470 = ge64(v414, v336);
																		v471 = and_r(v454, v470);
																		v472 = bic_r(v454, v470);
																		v473 = bsl_r(v471, splat(0u32 as u32), v387);
																		v474 = any(&v472);
																		if v474 {
																			v477 = sub64(v336, v414);
																			v478 = cat_w(v439, R([vdupq_n_u32(0); 1]));
																			v481 = bsl_r(v472, (lo::<1, 2>(bsl_w(v472, { let w0 = l64(v477); let w1 = l64(v478); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v473);
																			v484 = v481;
																			break 'b110;
																		} else {
																			v484 = v473;
																			break 'b110;
																		}
																	}
																	v485 = add64(v336, splat64(63u64 as u64));
																	v486 = sub64(v485, v414);
																	v487 = cat_w(v439, R([vdupq_n_u32(0); 1]));
																	v490 = add_r((lo::<1, 2>(bsl_w(v454, { let w0 = l64(v486); let w1 = l64(v487); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																	v492 = clt_r(v448, v490);
																	v493 = and_r(v454, v492);
																	v494 = bic_r(v454, v492);
																	v496 = bsl_r(v494, v490, bsl_r(v493, v448, v388));
																	v497 = bsl_r(v454, v496, v389);
																	v499 = lt64(v485, v414);
																	v500 = and_r(v454, v499);
																	v501 = bsl_r(v500, splat(0u32 as u32), v497);
																	(v503, v504, v505, v506, v507) = (v454, v484, v390, v391, v392);
																	'l116: loop {
																		v508 = any(&v503);
																		if v508 {
																			v511 = clt_r(v504, v501);
																			v512 = and_r(v503, v511);
																			v513 = any(&v512);
																			if v513 {
																				v517 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v512, a0, a3, add_r(v440, v504));
																				v519 = sub64(v517, v433);
																				v522 = add64(v414, mul64(cat_w(v504, R([vdupq_n_u32(0); 1])), v487));
																				v523 = ge64(v522, v415);
																				v527 = orr_r(v523, ge64(v336, add64(v522, v487)));
																				v528 = and_r(v512, v527);
																				v529 = bsl_w(v528, splat64(0u64 as u64), v505);
																				v530 = bic_r(v512, v528);
																				v532 = ge64(v522, v336);
																				v533 = and_r(v530, v532);
																				v534 = bic_r(v530, v532);
																				v539 = bsl_w(v533, shlv64(v519, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v522, v336))), R([vdupq_n_u32(0); 1]))), splat(63))), v506);
																				v544 = bsl_w(v534, shrv64(v519, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v336, v522))), R([vdupq_n_u32(0); 1]))), splat(63))), v539);
																				v545 = bsl_w(v530, v544, v529);
																				v547 = bsl_w(v512, orr_r(v507, v545), v507);
																				v548 = bic_r(v512, v239);
																				v549 = any(&v548);
																				if v549 {
																					v553 = bsl_r(v548, add_r(v504, splat(1u32 as u32)), v504);
																					(v503, v504, v505, v506, v507) = (v548, v553, v545, v544, v547);
																					continue 'l116;
																				} else {
																					(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v545, v544, v547);
																					break 'b98;
																				}
																			} else {
																				(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																				break 'b98;
																			}
																		} else {
																			(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																			break 'b98;
																		}
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v387, v388, v389, v390, v391, v392);
																	break 'b98;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v383, v384, v385, v386, v387, v388, v389, v390, v391, v392);
																break 'b98;
															}
														}
														if v422 {
															v557 = bsl_r(v421, add_r(v381, splat(1u32 as u32)), v381);
															(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v421, v557, v419, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467);
															continue 'l61;
														} else {
															v395 = v467;
															break 'b78;
														}
													} else {
														v395 = v392;
														break 'b78;
													}
												} else {
													v395 = v392;
													break 'b78;
												}
											}
											v396 = bsl_w(v350, v395, v241);
											v397 = orr_r(v239, v350);
											(v339, v340, v341) = (v397, v395, v396);
											break 'b42;
										}
									}
								} else {
									(v339, v340, v341) = (v239, v240, v241);
									break 'b42;
								}
							}
							v342 = bic_r(v317, v339);
							v343 = any(&v342);
							if v343 {
								'b63: {
									v561 = cgt_r(v62, splat(0u32 as u32));
									v562 = and_r(v342, v561);
									v563 = any(&v562);
									if v563 {
										v567 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v568 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v570 = lo::<1, 2>(bsl_w(v562, { let w0 = l64(v567); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v571 = add64(v567, splat64(63u64 as u64));
										v573 = add64(bsl_w(v562, { let w0 = l64(v571); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v576 = lt64(v573, cat_w(v74, R([vdupq_n_u32(0); 1])));
										v577 = bic_r(v562, v576);
										v579 = bsl_r(v577, v74, (lo::<1, 2>(v573)));
										(v601, v602, v603, v604, v605) = (v562, v570, splat64(v26 as u64), splat64(v26 as u64), v340);
										'l62: loop {
											v606 = any(&v601);
											if v606 {
												v609 = clt_r(v602, v579);
												v610 = and_r(v601, v609);
												v611 = any(&v610);
												if v611 {
													v615 = mul64(cat_w(v602, R([vdupq_n_u32(0); 1])), v568);
													v617 = lda_u32(add64(a3, splat64(24u64 as u64)), v610);
													v619 = lda_u32(add64(a3, splat64(28u64 as u64)), v610);
													v624 = lda_u64(add64(v322, cat_w(add_r(v617, mul_r(v602, v619)), R([vdupq_n_u32(0); 1]))), v610);
													v625 = v624;
													v627 = sub64(v625, v78);
													v629 = ge64(v615, add64(v567, splat64(64u64 as u64)));
													v633 = orr_r(v629, ge64(v567, add64(v615, v568)));
													v634 = and_r(v610, v633);
													v635 = bsl_w(v634, splat64(0u64 as u64), v603);
													v636 = bic_r(v610, v634);
													v638 = ge64(v615, v567);
													v639 = and_r(v636, v638);
													v640 = bic_r(v636, v638);
													v645 = bsl_w(v639, shlv64(v627, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v615, v567))), R([vdupq_n_u32(0); 1]))), splat(63))), v604);
													v650 = bsl_w(v640, shrv64(v627, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v567, v615))), R([vdupq_n_u32(0); 1]))), splat(63))), v645);
													v651 = bsl_w(v636, v650, v635);
													v653 = bsl_w(v610, orr_r(v605, v651), v605);
													v654 = bic_r(v610, v339);
													v655 = any(&v654);
													if v655 {
														v659 = bsl_r(v654, add_r(v602, splat(1u32 as u32)), v602);
														(v601, v602, v603, v604, v605) = (v654, v659, v651, v650, v653);
														continue 'l62;
													} else {
														v582 = v653;
														break 'b63;
													}
												} else {
													v582 = v605;
													break 'b63;
												}
											} else {
												v582 = v605;
												break 'b63;
											}
										}
									} else {
										v582 = v340;
										break 'b63;
									}
								}
								v583 = cat_w(v74, R([vdupq_n_u32(0); 1]));
								v589 = mul64(add64(shr64(add64(mul64(v583, cat_w(v62, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v591 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v592 = add64(v591, splat64(64u64 as u64));
								v594 = ge64(v589, v592);
								v595 = and_r(v342, v594);
								v596 = bsl_w(v595, v582, v341);
								v597 = orr_r(v339, v595);
								v598 = bic_r(v342, v597);
								v599 = any(&v598);
								if v599 {
									'b91: {
										v663 = lt64(v589, v591);
										v664 = and_r(v598, v663);
										v665 = bic_r(v598, v663);
										v666 = any(&v664);
										if v666 {
											v669 = sub64(v591, v589);
											v670 = cat_w(v70, R([vdupq_n_u32(0); 1]));
											v672 = lo::<1, 2>(bsl_w(v664, { let w0 = l64(v669); let w1 = l64(v670); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
											v675 = v672;
											break 'b91;
										} else {
											v675 = splat(v17 as u32);
											break 'b91;
										}
									}
									v676 = bsl_r(v665, splat(0u32 as u32), v675);
									v678 = sub64(add64(v591, splat64(63u64 as u64)), v589);
									v679 = cat_w(v70, R([vdupq_n_u32(0); 1]));
									v682 = add_r((lo::<1, 2>(bsl_w(v598, { let w0 = l64(v678); let w1 = l64(v679); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
									v684 = clt_r(v74, v682);
									v685 = bic_r(v598, v684);
									v686 = bsl_r(v685, v682, v74);
									(v688, v689, v690, v691, v692, v693, v694) = (v598, v676, splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v582);
									'l99: loop {
										'b113: {
											v695 = any(&v688);
											if v695 {
												v702 = clt_r(v689, v686);
												v703 = and_r(v688, v702);
												v704 = any(&v703);
												if v704 {
													v708 = lda_u32(add64(a3, splat64(24u64 as u64)), v703);
													v710 = lda_u32(add64(a3, splat64(28u64 as u64)), v703);
													v712 = add_r(v708, mul_r(v689, v710));
													v716 = lda_u64(add64(v322, cat_w(add_r(v712, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v703);
													v717 = v716;
													v720 = lda_u64(add64(v322, cat_w(v712, R([vdupq_n_u32(0); 1]))), v703);
													v722 = sub64(v717, v720);
													v723 = { let w0 = l64(v722); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v725 = bsl_r(v703, (lo::<1, 2>(v723)), v690);
													v727 = bsl_r(v703, sub_r(splat(64u32 as u32), v725), v691);
													v731 = lda_u64(add64(v322, cat_w(add_r(v712, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v703);
													v732 = shl64(v731, (7u64 as u32) % 64);
													v734 = orr_r(v732, cat_w(v727, R([vdupq_n_u32(0); 1])));
													v737 = add64(v589, mul64(cat_w(v689, R([vdupq_n_u32(0); 1])), v679));
													v738 = ge64(v737, v592);
													v742 = orr_r(v738, ge64(v591, add64(v737, v679)));
													v743 = and_r(v703, v742);
													v744 = bsl_w(v743, splat64(0u64 as u64), v692);
													v745 = bic_r(v703, v743);
													v747 = ge64(v737, v591);
													v748 = and_r(v745, v747);
													v749 = bic_r(v745, v747);
													v754 = bsl_w(v748, shlv64(v734, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v737, v591))), R([vdupq_n_u32(0); 1]))), splat(63))), v693);
													v759 = bsl_w(v749, shrv64(v734, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v591, v737))), R([vdupq_n_u32(0); 1]))), splat(63))), v754);
													v760 = bsl_w(v745, v759, v744);
													v762 = bsl_w(v703, orr_r(v694, v760), v694);
													v763 = bic_r(v703, v597);
													v764 = any(&v763);
													if v764 {
														v768 = bsl_r(v763, add_r(v689, splat(1u32 as u32)), v689);
														(v688, v689, v690, v691, v692, v693, v694) = (v763, v768, v725, v727, v760, v759, v762);
														continue 'l99;
													} else {
														v697 = v762;
														break 'b113;
													}
												} else {
													v697 = v694;
													break 'b113;
												}
											} else {
												v697 = v694;
												break 'b113;
											}
										}
										v698 = bsl_w(v598, v697, v596);
										v699 = orr_r(v597, v598);
										(v329, v330, v331) = (v699, v697, v698);
										break 'b39;
									}
								} else {
									(v329, v330, v331) = (v597, v582, v596);
									break 'b39;
								}
							} else {
								(v329, v330, v331) = (v339, v340, v341);
								break 'b39;
							}
						} else {
							(v329, v330, v331) = (v239, v240, v241);
							break 'b39;
						}
					}
					v332 = bic_r(v242, v329);
					v333 = any(&v332);
					if v333 {
						'b60: {
							v772 = ceq_r(v58, splat(5u32 as u32));
							v773 = and_r(v332, v772);
							v774 = any(&v773);
							if v774 {
								'b65: {
									v778 = lda_u64(add64(a0, splat64(240u64 as u64)), v773);
									v780 = lda_u32(add64(a0, splat64(296u64 as u64)), v773);
									v782 = add64(v778, cat_w(v780, R([vdupq_n_u32(0); 1])));
									v783 = mul_r(splat(8u32 as u32), a5);
									v785 = lda_u32(add64(a0, splat64(304u64 as u64)), v773);
									v788 = add64(v782, cat_w(mul_r(v783, v785), R([vdupq_n_u32(0); 1])));
									v790 = ceq_r(a4, splat(1u32 as u32));
									v791 = and_r(v773, v790);
									v792 = any(&v791);
									if v792 {
										v801 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v802 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v804 = lo::<1, 2>(bsl_w(v791, { let w0 = l64(v801); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v805 = add64(v801, splat64(63u64 as u64));
										v807 = add64(bsl_w(v791, { let w0 = l64(v805); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v810 = lt64(v807, cat_w(v74, R([vdupq_n_u32(0); 1])));
										v811 = bic_r(v791, v810);
										v813 = bsl_r(v811, v74, (lo::<1, 2>(v807)));
										(v822, v823, v824, v825, v826) = (v791, v804, splat64(v26 as u64), splat64(v26 as u64), v330);
										'l64: loop {
											'b85: {
												v827 = any(&v822);
												if v827 {
													v835 = clt_r(v823, v813);
													v836 = and_r(v822, v835);
													v837 = any(&v836);
													if v837 {
														v841 = mul64(cat_w(v823, R([vdupq_n_u32(0); 1])), v802);
														v845 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v823), R([vdupq_n_u32(0); 1]))), v836);
														v846 = v845;
														v848 = sub64(v846, v78);
														v850 = ge64(v841, add64(v801, splat64(64u64 as u64)));
														v854 = orr_r(v850, ge64(v801, add64(v841, v802)));
														v855 = and_r(v836, v854);
														v856 = bsl_w(v855, splat64(0u64 as u64), v824);
														v857 = bic_r(v836, v855);
														v859 = ge64(v841, v801);
														v860 = and_r(v857, v859);
														v861 = bic_r(v857, v859);
														v866 = bsl_w(v860, shlv64(v848, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v841, v801))), R([vdupq_n_u32(0); 1]))), splat(63))), v825);
														v871 = bsl_w(v861, shrv64(v848, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v801, v841))), R([vdupq_n_u32(0); 1]))), splat(63))), v866);
														v872 = bsl_w(v857, v871, v856);
														v874 = bsl_w(v836, orr_r(v826, v872), v826);
														v875 = bic_r(v836, v329);
														v876 = any(&v875);
														if v876 {
															v880 = bsl_r(v875, add_r(v823, splat(1u32 as u32)), v823);
															(v822, v823, v824, v825, v826) = (v875, v880, v872, v871, v874);
															continue 'l64;
														} else {
															v829 = v874;
															break 'b85;
														}
													} else {
														v829 = v826;
														break 'b85;
													}
												} else {
													v829 = v826;
													break 'b85;
												}
											}
											v830 = bic_r(v791, v329);
											v831 = bsl_w(v830, v829, v331);
											v832 = orr_r(v329, v830);
											(v816, v817, v818) = (v832, v829, v831);
											break 'b65;
										}
									} else {
										(v816, v817, v818) = (v329, v330, v331);
										break 'b65;
									}
								}
								v819 = bic_r(v773, v816);
								v820 = any(&v819);
								if v820 {
									v884 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v885 = cat_w(v70, R([vdupq_n_u32(0); 1]));
									v887 = lo::<1, 2>(bsl_w(v819, { let w0 = l64(v884); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v888 = add64(v884, splat64(63u64 as u64));
									v890 = add64(bsl_w(v819, { let w0 = l64(v888); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v893 = lt64(v890, cat_w(v66, R([vdupq_n_u32(0); 1])));
									v894 = bic_r(v819, v893);
									v896 = bsl_r(v894, v66, (lo::<1, 2>(v890)));
									(v899, v900, v901, v902, v903) = (v819, v887, splat64(v26 as u64), splat64(v26 as u64), v817);
									'l86: loop {
										'b102: {
											v904 = any(&v899);
											if v904 {
												v911 = clt_r(v900, v896);
												v912 = and_r(v899, v911);
												v913 = any(&v912);
												if v913 {
													v916 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, a3, v900);
													v917 = v916;
													(v920, v921, v922) = (v912, splat(0u32 as u32), v74);
													'l109: loop {
														'b121: {
															v923 = any(&v920);
															if v923 {
																v958 = clt_r(v921, v922);
																v959 = and_r(v920, v958);
																v960 = any(&v959);
																if v960 {
																	v964 = R(core::array::from_fn(|r| vshlq_u32(add_r(v921, v922).0[r], vdupq_n_s32(-1))));
																	v968 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v964), R([vdupq_n_u32(0); 1]))), v959);
																	v971 = lt64s(v968, v917);
																	v972 = and_r(v959, v971);
																	v973 = bic_r(v959, v971);
																	v975 = bsl_r(v972, add_r(v964, splat(1u32 as u32)), v921);
																	v976 = bsl_r(v973, v964, v922);
																	v977 = bic_r(v959, v816);
																	(v920, v921, v922) = (v977, v975, v976);
																	continue 'l109;
																} else {
																	break 'b121;
																}
															} else {
																break 'b121;
															}
														}
														v925 = bic_r(v912, v816);
														v927 = mul64(cat_w(v900, R([vdupq_n_u32(0); 1])), v885);
														v928 = cat_w(v921, R([vdupq_n_u32(0); 1]));
														v930 = ge64(v927, add64(v884, splat64(64u64 as u64)));
														v934 = orr_r(v930, ge64(v884, add64(v927, v885)));
														v935 = and_r(v925, v934);
														v936 = bsl_w(v935, splat64(0u64 as u64), v901);
														v937 = bic_r(v925, v935);
														v939 = ge64(v927, v884);
														v940 = and_r(v937, v939);
														v941 = bic_r(v937, v939);
														v946 = bsl_w(v940, shlv64(v928, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v927, v884))), R([vdupq_n_u32(0); 1]))), splat(63))), v902);
														v951 = bsl_w(v941, shrv64(v928, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v884, v927))), R([vdupq_n_u32(0); 1]))), splat(63))), v946);
														v952 = bsl_w(v937, v951, v936);
														v954 = bsl_w(v925, orr_r(v903, v952), v903);
														v955 = any(&v925);
														if v955 {
															v981 = bsl_r(v925, add_r(v900, splat(1u32 as u32)), v900);
															(v899, v900, v901, v902, v903) = (v925, v981, v952, v951, v954);
															continue 'l86;
														} else {
															v906 = v954;
															break 'b102;
														}
													}
												} else {
													v906 = v903;
													break 'b102;
												}
											} else {
												v906 = v903;
												break 'b102;
											}
										}
										v907 = bsl_w(v819, v906, v818);
										v908 = orr_r(v816, v819);
										(v795, v796) = (v908, v907);
										break 'b60;
									}
								} else {
									(v795, v796) = (v816, v818);
									break 'b60;
								}
							} else {
								(v795, v796) = (v329, v331);
								break 'b60;
							}
						}
						v797 = bic_r(v332, v795);
						v798 = bsl_w(v797, splat64(0u64 as u64), v796);
						v96 = v798;
						break 'b5;
					} else {
						v96 = v331;
						break 'b5;
					}
				} else {
					v96 = v241;
					break 'b5;
				}
			} else {
				v96 = v107;
				break 'b5;
			}
		} else {
			v94 = ieb462dc601761ac6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v39, v43, a2, v48, a4, a5, a6);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcfaf003b411f045(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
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
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v146: R<1>;
	let mut v158: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (l64(a0)[first(&v7)] as u64);
	v24 = eq64(a0, splat64(v22 as u64));
	v25 = bic_r(v7, v24);
	v26 = any(&v25);
	if v26 {
		v29 = cne_r(a3, splat(0u32 as u32));
		v30 = and_r(v7, v29);
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			(v38, v39, v40, v41, v42) = (v31, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
			'l5: loop {
				v43 = any(&v38);
				if v43 {
					v45 = lda_u32(a0, v38);
					v47 = clt_r(v39, v45);
					v48 = and_r(v38, v47);
					v49 = any(&v48);
					if v49 {
						'b12: {
							v55 = mul_r(v39, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v58 = add64(splat64(a1 as u64), mul64(cat_w(v55, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v59 = add64(v58, splat64(360u64 as u64));
							v60 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v48, v55), 4);
							v61 = cne_r(v60, splat(0u32 as u32));
							v62 = v61;
							v63 = bic_r(v48, v62);
							v64 = add64(v58, splat64(364u64 as u64));
							v65 = ld_u32(base_on(&v63, 0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)), ix_on(v63, v55), 4);
							v68 = bsl_r(v48, orr_r(v61, cne_r(v65, splat(0u32 as u32))), v40);
							v69 = v68;
							v70 = and_r(v48, v69);
							v71 = a2.wrapping_add(0u64);
							v72 = (((base_on(&v70, (v71 as u64)) as u64)) as *const u32).read_unaligned();
							v75 = and_r(v68, splat(if ((v72 == 0u32)) { u32::MAX } else { 0 }));
							v76 = and_r(v48, v75);
							v77 = any(&v76);
							if v77 {
								v80 = a2.wrapping_add(4u64);
								v82 = lda_u32(add64(a0, splat64(8u64 as u64)), v76);
								v83 = R(core::array::from_fn(|r| vshlq_u32(v82.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
								v84 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v76, v55), 4);
								v86 = cne_r(v84, splat(0u32 as u32));
								v87 = and_r(v76, v86);
								v88 = bic_r(v76, v86);
								v90 = bsl_r(v88, splat(0u32 as u32), bsl_r(v87, splat(1u32 as u32), v41));
								v91 = orr_r(v83, v90);
								v92 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)) as *const u8, ix_on(v76, v55), 4);
								v94 = cne_r(v92, splat(0u32 as u32));
								v95 = and_r(v76, v94);
								v96 = bic_r(v76, v94);
								v98 = bsl_r(v96, splat(0u32 as u32), bsl_r(v95, splat(2u32 as u32), v42));
								(((v80 as u64)) as *mut u32).write_unaligned((words1(orr_r(v91, v98))[last(&v76)] as u32));
								(((v71 as u64)) as *mut u32).write_unaligned(1u32);
								(v104, v105) = (v90, v98);
								break 'b12;
							} else {
								(v104, v105) = (v41, v42);
								break 'b12;
							}
						}
						(v107, v108) = (v48, splat(0u32 as u32));
						'l13: loop {
							'b18: {
								v109 = any(&v107);
								if v109 {
									v114 = add64(a0, splat64(4u64 as u64));
									v115 = lda_u32(v114, v107);
									v117 = clt_r(v108, v115);
									v118 = and_r(v107, v117);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v123 = lda_u32(add64(a0, splat64(12u64 as u64)), v118);
											v124 = lda_u32(v114, v118);
											v127 = add_r(add_r(v123, mul_r(v39, v124)), v108);
											v131 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v118, v127), 4);
											v133 = cne_r(v131, splat(4294967295u32 as u32));
											v134 = and_r(v118, v133);
											v135 = any(&v134);
											if v135 {
												v138 = add_r(splat(72u32 as u32), v131);
												v141 = add64(splat64(a2 as u64), mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v146 = lda_u32(add64(v58, mul64(cat_w(add_r(splat(60u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v134);
												{ let i = words1(v138); stj_u32(v134, v146, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b23;
											} else {
												break 'b23;
											}
										}
										v150 = bic_r(v118, v30);
										v151 = any(&v150);
										if v151 {
											v154 = bsl_r(v150, add_r(v108, splat(1u32 as u32)), v108);
											(v107, v108) = (v150, v154);
											continue 'l13;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							v111 = bic_r(v48, v30);
							v112 = any(&v111);
							if v112 {
								v158 = bsl_r(v111, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v111, v158, v68, v104, v105);
								continue 'l5;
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
			return ;
		}
	} else {
		i77ed21f06d444efd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v22, a1, a2, a3);
		return ;
	}
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4099a460d6ca58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i84af24a78360588d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd718dba9c0c1592(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = ia1d906911317d560(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd779f6dbb644542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

