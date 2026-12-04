//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81d841da1dfac76b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ifda608425ba4e50e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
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

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i820564846c061b2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i11e9e89c33c1d99b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82141349528a2365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8221ddd657ce7074(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v61: bool;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v379: R<2>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v303: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v390: bool;
	let mut v317: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v319: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v351: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v415: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v424: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v542: R<1>;
	let mut v346: R<1>;
	let mut v370: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v458: bool;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v473: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v540: R<1>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v504: R<1>;
	let mut v506: R<2>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	v17 = k;
	v47 = R([vdupq_n_u32(0); 1]);
	v48 = 0u32;
	v61 = false;
	v70 = (l64(a3)[first(&v17)] as u64);
	v72 = eq64(a3, splat64(v70 as u64));
	v73 = bic_r(v17, v72);
	v74 = any(&v73);
	if v74 {
		v76 = (cx.fp as u64 + 7936);
		v77 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v79 = (cx.fp as u64 + 50176);
		{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v77 as u64) as *mut u8, 176); }
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
		v82 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
		v84 = ceq_r(v82, splat(4294967295u32 as u32));
		v85 = and_r(v17, v84);
		v86 = bic_r(v17, v85);
		v87 = any(&v86);
		if v87 {
			'b7: {
				v91 = (words1(v82)[first(&v86)] as u32);
				v92 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v86, a5, a3, v91);
				v94 = lda_u32(add64(a3, splat64(12u64 as u64)), v86);
				v99 = bsl_w(v86, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v82, v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v101 = lda_u32(add64(a3, splat64(16u64 as u64)), v86);
				v105 = bsl_w(v86, add64(splat64(a2 as u64), cat_w(mul_r(v82, v101), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v111 = mul64(cat_w(mul_r(v82, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v113 = bsl_w(v86, add64(splat64(a4 as u64), v111), splat64(a4 as u64));
				v115 = bsl_w(v86, add64(splat64(a5 as u64), v111), splat64(a5 as u64));
				v118 = add_r(mul_r(sub_r(splat(a27 as u32), v92), splat(8u32 as u32)), a28);
				v119 = lda_u32(a3, v86);
				v124 = lda_u32(add64(v113, mul64(cat_w(add_r(splat(0u32 as u32), v119), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v86);
				v125 = cge_r(v118, v124);
				v126 = v125;
				v127 = bic_r(v86, v126);
				v128 = any(&v127);
				if v128 {
					v132 = lda_u32(add64(v115, splat64(360u64 as u64)), v127);
					v133 = cne_r(v132, splat(0u32 as u32));
					v134 = v133;
					v135 = bic_r(v127, v134);
					v137 = lda_u32(add64(v115, splat64(364u64 as u64)), v135);
					v140 = bsl_r(v127, orr_r(v133, cne_r(v137, splat(0u32 as u32))), v125);
					v143 = v140;
					break 'b7;
				} else {
					v143 = v125;
					break 'b7;
				}
			}
			v144 = v143;
			v145 = and_r(v86, v144);
			v146 = orr_r(v85, v145);
			v147 = bic_r(v86, v146);
			v148 = any(&v147);
			if v148 {
				v151 = lda_u32(add64(v99, splat64(0u64 as u64)), v147);
				v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v151);
				v154 = lda_u32(add64(v99, splat64(8u64 as u64)), v147);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v154);
				v157 = lda_u32(add64(v99, splat64(12u64 as u64)), v147);
				v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v157);
				v160 = lda_u32(add64(v99, splat64(52u64 as u64)), v147);
				v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v160);
				v163 = lda_u32(add64(v99, splat64(4u64 as u64)), v147);
				v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v163);
				v166 = lda_u32(add64(v99, splat64(16u64 as u64)), v147);
				v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v166);
				v168 = add64(v164, splat64(324u64 as u64));
				v169 = lda_u32(v168, v147);
				v176 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v147);
				v179 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v180 = and_r(v147, v179);
				v181 = orr_r(v146, v180);
				v182 = bic_r(v147, v181);
				v183 = any(&v182);
				if v183 {
					'b14: {
						v186 = lda_u32(v105, v182);
						v188 = lda_u32(add64(v105, splat64(12u64 as u64)), v182);
						v189 = (words1(v186)[first(&v182)] as u32);
						v190 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
						v191 = lda_u32(v168, v182);
						v198 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v118), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
						v199 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v198, v186);
						v200 = add64(v167, splat64(320u64 as u64));
						v201 = lda_u32(v200, v182);
						v202 = sub_r(v201, splat(1u32 as u32));
						v203 = fla(cx.fp as u64 + 22784, 48);
						v205 = lda_u32(add64(v99, splat64(56u64 as u64)), v182);
						v206 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v205);
						v208 = lda_u32(add64(v99, splat64(60u64 as u64)), v182);
						v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v208);
						v210 = fla(cx.fp as u64 + 24320, 48);
						v211 = (l64(v206)[first(&v182)] as u64);
						v213 = eq64(v206, splat64(v211 as u64));
						v214 = bic_r(v182, v213);
						v215 = (l64(v209)[first(&v182)] as u64);
						v217 = eq64(v209, splat64(v215 as u64));
						v218 = bic_r(v182, v217);
						v219 = orr_r(v214, v218);
						v220 = any(&v219);
						if v220 {
							v223 = (l64(v99)[first(&v182)] as u64);
							v224 = (words1(v188)[first(&v182)] as u32);
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v223, v206, v209, 5u32, v224, 2u32);
							v226 = fla(cx.fp as u64 + 36352, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v182, 48);
							break 'b14;
						} else {
							v229 = (l64(v99)[first(&v182)] as u64);
							v230 = (words1(v188)[first(&v182)] as u32);
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v229, v211, v215, 5u32, v230, 2u32);
							v232 = (cx.fp as u64 + 36352);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v232 as u64); 8], &v182, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v182, 48);
					v236 = lda_u32(v168, v182);
					v243 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v236, v118), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
					v244 = v243;
					v245 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
					v246 = cne_r(v245, splat(4294967295u32 as u32));
					v247 = (words1(v188)[first(&v182)] as u32);
					v248 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189, v247);
					v249 = i7d7e53f0c844d94e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248);
					v250 = and_r(v249, v202);
					(v252, v253, v254, v255, v256, v257, v258, v259) = (v182, splat(0u32 as u32), v250, splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(v48 as u32), v47, splat(v48 as u32));
					'l15: loop {
						'b20: {
							v260 = any(&v252);
							if v260 {
								v266 = cle_r(v253, v202);
								v267 = and_r(v252, v266);
								v268 = any(&v267);
								if v268 {
									'b25: {
										v271 = add64(v167, splat64(384u64 as u64));
										v274 = add64(v271, cat_w(mul_r(splat(16u32 as u32), v254), R([vdupq_n_u32(0); 1])));
										v275 = { let a = l64(v274); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v267); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v276 = bsl_r(v267, v275, v255);
										v278 = ceq_r(v276, splat(0u32 as u32));
										v279 = and_r(v267, v278);
										v280 = any(&v279);
										if v280 {
											v284 = { let a = l64(v274); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); let b = bits(&v279); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v285 = bsl_r(v279, v284, v276);
											v288 = v285;
											break 'b25;
										} else {
											v288 = v276;
											break 'b25;
										}
									}
									'b32: {
										v290 = ceq_r(v288, splat(0u32 as u32));
										v291 = and_r(v267, v290);
										v292 = any(&v291);
										if v292 {
											v294 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v256);
											v295 = lda_u32(v200, v291);
											v297 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v295));
											v299 = lda_u32(add64(v167, splat64(324u64 as u64)), v291);
											v303 = bsl_r(v291, add_r(v297, mul_r(mul_r(splat(8u32 as u32), v299), v254)), v257);
											(v314, v315, v316) = (v291, splat(0u32 as u32), v259);
											'l31: loop {
												'b44: {
													v317 = any(&v314);
													if v317 {
														v326 = lda_u32(add64(v152, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v314);
														v327 = bsl_r(v314, v326, v316);
														v329 = clt_r(v315, v327);
														v330 = and_r(v314, v329);
														v331 = any(&v330);
														if v331 {
															v337 = add64(v167, cat_w(add_r(v303, mul_r(splat(8u32 as u32), v315)), R([vdupq_n_u32(0); 1])));
															v338 = (words1(v315)[first(&v330)] as u32);
															v339 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v330, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v338);
															sta_u64(v337, v330, v339);
															v341 = bic_r(v330, v181);
															v342 = any(&v341);
															if v342 {
																v346 = bsl_r(v341, add_r(v315, splat(1u32 as u32)), v315);
																(v314, v315, v316) = (v341, v346, v327);
																continue 'l31;
															} else {
																v319 = v327;
																break 'b44;
															}
														} else {
															v319 = v327;
															break 'b44;
														}
													} else {
														v319 = v316;
														break 'b44;
													}
												}
												v320 = bic_r(v291, v181);
												v321 = orr_r(v258, v320);
												(v306, v307, v308, v309) = (v321, v294, v303, v319);
												break 'b32;
											}
										} else {
											(v306, v307, v308, v309) = (v258, v256, v257, v259);
											break 'b32;
										}
									}
									'b45: {
										v310 = bic_r(v267, v306);
										v311 = bic_r(v310, v181);
										v312 = any(&v311);
										if v312 {
											v349 = sub_r(v288, splat(1u32 as u32));
											v350 = (words1(v186)[first(&v311)] as u32);
											v351 = (words1(v188)[first(&v311)] as u32);
											v352 = ifbe881e41bd7f431(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248, v349, v350, v351);
											v353 = v352;
											v354 = and_r(v311, v353);
											v355 = orr_r(v306, v354);
											v356 = bic_r(v311, v355);
											v357 = bic_r(v356, v181);
											v360 = bsl_r(v357, and_r(add_r(v254, splat(1u32 as u32)), v202), v254);
											(v363, v364) = (v355, v360);
											break 'b45;
										} else {
											(v363, v364) = (v306, v254);
											break 'b45;
										}
									}
									v365 = bic_r(v267, v363);
									v366 = bic_r(v365, v181);
									v367 = any(&v366);
									if v367 {
										v370 = bsl_r(v366, add_r(v253, splat(1u32 as u32)), v253);
										(v252, v253, v254, v255, v256, v257, v258, v259) = (v366, v370, v364, v276, v307, v308, v363, v309);
										continue 'l15;
									} else {
										(v262, v263) = (v364, v307);
										break 'b20;
									}
								} else {
									(v262, v263) = (v254, v256);
									break 'b20;
								}
							} else {
								(v262, v263) = (v254, v256);
								break 'b20;
							}
						}
						if v183 {
							'b30: {
								v373 = v246;
								v374 = and_r(v182, v373);
								v375 = bic_r(v182, v373);
								v376 = any(&v374);
								if v376 {
									v379 = add64(v167, splat64(384u64 as u64));
									v384 = add64(v379, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v262), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v384); let xs = words1(v244); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v389 = v263;
									break 'b30;
								} else {
									v389 = splat(if v61 { u32::MAX } else { 0 });
									break 'b30;
								}
							}
							'b41: {
								v390 = any(&v375);
								if v390 {
									'b46: {
										v392 = and_r(v248, splat(2147483647u32 as u32));
										v394 = add_r(mul_r(v188, splat(8u32 as u32)), v392);
										v396 = lda_u32(add64(v161, splat64(324u64 as u64)), v375);
										v402 = lda_u32(add64(v161, cat_w(add_r(add_r(v396, mul_r(splat(128u32 as u32), v394)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v375);
										v403 = cne_r(v402, splat(0u32 as u32));
										v404 = v403;
										v405 = and_r(v375, v404);
										v406 = any(&v405);
										if v406 {
											v415 = add64(v167, splat64(384u64 as u64));
											v420 = add64(v415, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v262), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v421 = i9e82966d69455cab(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v405, splat64(v76 as u64), v152, v161, v203, v164, v118);
											{ let a = l64(v420); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v421)))); let ys = [0; 8]; let b = bits(&v405); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v428 = ceq_r(v263, R([vdupq_n_u32(0); 1]));
									v429 = and_r(v375, v428);
									v430 = bic_r(v375, v428);
									v431 = bsl_r(v429, splat(if false { u32::MAX } else { 0 }), v389);
									v432 = any(&v430);
									if v432 {
										'b59: {
											v434 = and_r(v430, v404);
											v435 = fla(cx.fp as u64 + 22816, 48);
											v436 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
											v439 = and_r(v403, cne_r(v436, splat(0u32 as u32)));
											v440 = and_r(v430, v439);
											v441 = bic_r(v430, v439);
											v442 = any(&v440);
											if v442 {
												v445 = fla(cx.fp as u64 + 27904, 128);
												v446 = i0a179e0824528e0c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v445);
												v447 = i01ca9b91ff56f488(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v76 as u64), v161, v203, v392, v445, v446);
												v449 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v450 = and_r(v440, v449);
												v451 = bic_r(v440, v449);
												v452 = ceq_r(v447, splat(0u32 as u32));
												v453 = bsl_r(v450, v452, v431);
												v454 = any(&v451);
												if v454 {
													'b66: {
														v460 = v452;
														v461 = and_r(v451, v460);
														v462 = bic_r(v451, v460);
														v463 = any(&v461);
														if v463 {
															'b69: {
																v466 = ceq_r(v190, splat(4294967295u32 as u32));
																v467 = v466;
																v468 = bic_r(v461, v467);
																v469 = any(&v468);
																if v469 {
																	v475 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v468, splat64(v76 as u64), v161, v167, v262, v446, v190);
																	v477 = bsl_r(v468, ceq_r(v475, splat(4294967295u32 as u32)), v466);
																	v480 = v477;
																	break 'b69;
																} else {
																	v480 = v466;
																	break 'b69;
																}
															}
															v481 = bsl_r(v461, v480, v453);
															v472 = v481;
															break 'b66;
														} else {
															v472 = v453;
															break 'b66;
														}
													}
													v473 = any(&v462);
													if v473 {
														'b75: {
															v484 = ceq_r(and_r(v447, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v485 = v484;
															v486 = and_r(v462, v485);
															v487 = any(&v486);
															if v487 {
																v490 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v76 as u64); 8], &v486, 176);
																v492 = fla(cx.fp as u64 + 38912, 48);
																cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v486, 48);
																v494 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
																v495 = fla(cx.fp as u64 + 38936, 48);
																v496 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
																v501 = lda_u32(add64(v494, mul64(cat_w(add_r(v496, v392), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v486);
																v502 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v486, v490, v501);
																v504 = sub_r(and_r(v447, splat(268435455u32 as u32)), splat(1u32 as u32));
																v506 = lda_u64(add64(v502, splat64(600u64 as u64)), v486);
																v512 = lda_u32(add64(v502, add64(v506, cat_w(mul_r(splat(4u32 as u32), v504), R([vdupq_n_u32(0); 1])))), v486);
																v514 = bsl_r(v486, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v512.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v484);
																v517 = v514;
																break 'b75;
															} else {
																v517 = v484;
																break 'b75;
															}
														}
														v518 = bsl_r(v462, v517, v472);
														v457 = v518;
														break 'b59;
													} else {
														v457 = v472;
														break 'b59;
													}
												} else {
													v457 = v453;
													break 'b59;
												}
											} else {
												v457 = v431;
												break 'b59;
											}
										}
										v458 = any(&v441);
										if v458 {
											'b72: {
												v520 = ceq_r(v190, splat(4294967295u32 as u32));
												v521 = v520;
												v522 = bic_r(v441, v521);
												v523 = any(&v522);
												if v523 {
													v529 = lda_u32(add64(v152, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v522);
													v530 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v522, splat64(v76 as u64), v161, v167, v262, v529, v190);
													v531 = cne_r(v530, splat(4294967295u32 as u32));
													v532 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v533 = and_r(v531, splat(1));
													v536 = bsl_r(v522, ceq_r(v533, and_r(v532, splat(1))), v520);
													v539 = v536;
													break 'b72;
												} else {
													v539 = v520;
													break 'b72;
												}
											}
											v540 = bsl_r(v441, v539, v457);
											v409 = v540;
											break 'b41;
										} else {
											v409 = v457;
											break 'b41;
										}
									} else {
										v409 = v431;
										break 'b41;
									}
								} else {
									v409 = v389;
									break 'b41;
								}
							}
							v411 = ceq_r(v409, R([vdupq_n_u32(0); 1]));
							v412 = and_r(v182, v411);
							v413 = any(&v412);
							if v413 {
								v542 = lda_u32(v168, v412);
								sta_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v542, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v412, splat(1879048191u32 as u32));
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
		} else {
			return ;
		}
	} else {
		ie2877b49283616d5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, a0, a1, a2, v70, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8234e710e81b0873(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v69: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v137: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v126: R<1>;
	let mut v151: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v166: bool;
	let mut v122: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v220: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v214: R<1>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v210: R<1>;
	let mut v255: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v274: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = 0i64;
		v20 = 0i32;
		v22 = (l64(a0)[first(&v3)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v3)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45, v46, v47, v48) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v10, splat(if v18 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, a5);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							(v64, v65, v66, v67, v68) = (v58, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v45, v46);
							'l10: loop {
								'b18: {
									v69 = any(&v64);
									if v69 {
										v83 = clt_r(v65, splat(4u32 as u32));
										v84 = and_r(v64, v83);
										v85 = any(&v84);
										if v85 {
											'b28: {
												v88 = v66;
												v89 = and_r(v84, v88);
												v90 = any(&v89);
												if v90 {
													v94 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v44));
													v95 = mul_r(splat(8u32 as u32), v65);
													v99 = lda_u64(add64(a1, cat_w(add_r(v94, v95), R([vdupq_n_u32(0); 1]))), v89);
													v101 = bsl_w(v89, v99, v67);
													v107 = lda_u64(add64(a1, cat_w(add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v95), R([vdupq_n_u32(0); 1]))), v89);
													v109 = bsl_w(v89, v107, v68);
													v111 = bsl_r(v89, eq64(v101, v109), v66);
													(v114, v115, v116) = (v111, v101, v109);
													break 'b28;
												} else {
													(v114, v115, v116) = (v66, v67, v68);
													break 'b28;
												}
											}
											v117 = bsl_r(v84, v114, v66);
											v118 = bic_r(v84, v47);
											v119 = any(&v118);
											if v119 {
												v122 = bsl_r(v118, add_r(v65, splat(1u32 as u32)), v65);
												(v64, v65, v66, v67, v68) = (v118, v122, v117, v115, v116);
												continue 'l10;
											} else {
												(v71, v72, v73) = (v117, v115, v116);
												break 'b18;
											}
										} else {
											(v71, v72, v73) = (v66, v67, v68);
											break 'b18;
										}
									} else {
										(v71, v72, v73) = (v66, v67, v68);
										break 'b18;
									}
								}
								v74 = bic_r(v58, v47);
								v75 = v71;
								v76 = and_r(v74, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v48);
								v78 = orr_r(v47, v76);
								v79 = bic_r(v58, v78);
								v80 = any(&v79);
								if v80 {
									v126 = bsl_r(v79, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48) = (v79, v126, v72, v73, v78, v77);
									continue 'l3;
								} else {
									(v51, v52) = (v78, v77);
									break 'b9;
								}
							}
						} else {
							(v51, v52) = (v47, v48);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v48);
						break 'b9;
					}
				}
				v53 = bic_r(v3, v51);
				v54 = any(&v53);
				if v54 {
					(v131, v132, v133, v134, v135, v136) = (v53, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v51, v52);
					'l15: loop {
						'b27: {
							v137 = any(&v131);
							if v137 {
								v145 = clt_r(v132, a3);
								v146 = and_r(v131, v145);
								v147 = any(&v146);
								if v147 {
									v151 = lda_u64(add64(a2, splat64(600u64 as u64)), v146);
									v157 = lda_u32(add64(a2, add64(v151, cat_w(mul_r(splat(4u32 as u32), v132), R([vdupq_n_u32(0); 1])))), v146);
									v158 = bsl_r(v146, v157, v133);
									v159 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									(v162, v163, v164, v165) = (v146, splat(0u32 as u32), v159, v134);
									'l29: loop {
										'b40: {
											v166 = any(&v162);
											if v166 {
												v179 = clt_r(v163, splat(4u32 as u32));
												v180 = and_r(v162, v179);
												v181 = any(&v180);
												if v181 {
													'b49: {
														v184 = v164;
														v185 = and_r(v180, v184);
														v186 = any(&v185);
														if v186 {
															v189 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v185, a2, v132, v163);
															v191 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
															v196 = lda_u64(add64(a1, cat_w(add_r(v191, mul_r(splat(8u32 as u32), v163)), R([vdupq_n_u32(0); 1]))), v185);
															v198 = bsl_w(v185, v196, v165);
															v200 = bsl_r(v185, eq64(v189, v198), v164);
															(v203, v204) = (v200, v198);
															break 'b49;
														} else {
															(v203, v204) = (v164, v165);
															break 'b49;
														}
													}
													v205 = bsl_r(v180, v203, v164);
													v206 = bic_r(v180, v135);
													v207 = any(&v206);
													if v207 {
														v210 = bsl_r(v206, add_r(v163, splat(1u32 as u32)), v163);
														(v162, v163, v164, v165) = (v206, v210, v205, v204);
														continue 'l29;
													} else {
														(v168, v169) = (v205, v204);
														break 'b40;
													}
												} else {
													(v168, v169) = (v164, v165);
													break 'b40;
												}
											} else {
												(v168, v169) = (v164, v165);
												break 'b40;
											}
										}
										v170 = bic_r(v146, v135);
										v171 = v168;
										v172 = and_r(v170, v171);
										v173 = bsl_r(v172, splat(if false { u32::MAX } else { 0 }), v136);
										v174 = orr_r(v135, v172);
										v175 = bic_r(v146, v174);
										v176 = any(&v175);
										if v176 {
											v214 = bsl_r(v175, add_r(v132, splat(1u32 as u32)), v132);
											(v131, v132, v133, v134, v135, v136) = (v175, v214, v158, v169, v174, v173);
											continue 'l15;
										} else {
											(v139, v140) = (v174, v173);
											break 'b27;
										}
									}
								} else {
									(v139, v140) = (v135, v136);
									break 'b27;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b27;
							}
						}
						v141 = bic_r(v53, v139);
						v142 = any(&v141);
						if v142 {
							if ((a4 == 4294967295u32)) {
								v220 = bsl_r(v141, splat(if true { u32::MAX } else { 0 }), v140);
								v41 = v220;
								break 'b4;
							} else {
								if v142 {
									'b50: {
										v223 = fla(cx.fp as u64 + 6912, 368);
										v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
										v229 = lda_u64(add64(a1, cat_w(add_r(v225, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v141);
										v230 = v229;
										v231 = fla(cx.fp as u64 + 18688, 368);
										v232 = (l64(a0)[first(&v141)] as u64);
										v234 = eq64(a0, splat64(v232 as u64));
										v235 = bic_r(v141, v234);
										v236 = any(&v235);
										if v236 {
											if97bc7d175cd950d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v141, a0, splat(a4 as u32), 0u32, v230);
											v240 = fla(cx.fp as u64 + 61952, 368);
											cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v141, 368);
											break 'b50;
										} else {
											i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v141, v232, a4, 0u32, v230);
											v244 = fla(cx.fp as u64 + 61952, 368);
											cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v141, 368);
											break 'b50;
										}
									}
									cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v141, 368);
									v248 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v141, v223);
									(v250, v251, v252, v253, v254) = (v141, v248, splat64(v19 as u64), v139, v140);
									'l53: loop {
										'b58: {
											v255 = any(&v250);
											if v255 {
												v263 = cne_r(v251, splat(4294967295u32 as u32));
												v264 = and_r(v250, v263);
												v265 = any(&v264);
												if v265 {
													(v270, v271, v272, v273) = (v264, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v252);
													'l59: loop {
														'b64: {
															v274 = any(&v270);
															if v274 {
																v287 = clt_r(v271, splat(4u32 as u32));
																v288 = and_r(v270, v287);
																v289 = any(&v288);
																if v289 {
																	'b69: {
																		v292 = v272;
																		v293 = and_r(v288, v292);
																		v294 = any(&v293);
																		if v294 {
																			v297 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v293, a0, splat(a4 as u32), v251, v271);
																			v302 = lda_u64(add64(a1, cat_w(add_r(v225, mul_r(splat(8u32 as u32), v271)), R([vdupq_n_u32(0); 1]))), v293);
																			v304 = bsl_w(v293, v302, v273);
																			v306 = bsl_r(v293, eq64(v297, v304), v272);
																			(v309, v310) = (v306, v304);
																			break 'b69;
																		} else {
																			(v309, v310) = (v272, v273);
																			break 'b69;
																		}
																	}
																	v311 = bsl_r(v288, v309, v272);
																	v312 = bic_r(v288, v253);
																	v313 = any(&v312);
																	if v313 {
																		v316 = bsl_r(v312, add_r(v271, splat(1u32 as u32)), v271);
																		(v270, v271, v272, v273) = (v312, v316, v311, v310);
																		continue 'l59;
																	} else {
																		(v276, v277) = (v311, v310);
																		break 'b64;
																	}
																} else {
																	(v276, v277) = (v272, v273);
																	break 'b64;
																}
															} else {
																(v276, v277) = (v272, v273);
																break 'b64;
															}
														}
														v278 = bic_r(v264, v253);
														v279 = v276;
														v280 = and_r(v278, v279);
														v281 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), v254);
														v282 = orr_r(v253, v280);
														v283 = bic_r(v264, v282);
														v284 = any(&v283);
														if v284 {
															v319 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v283, v223);
															v320 = bsl_r(v283, v319, v251);
															(v250, v251, v252, v253, v254) = (v283, v320, v277, v282, v281);
															continue 'l53;
														} else {
															(v257, v258) = (v282, v281);
															break 'b58;
														}
													}
												} else {
													(v257, v258) = (v253, v254);
													break 'b58;
												}
											} else {
												(v257, v258) = (v253, v254);
												break 'b58;
											}
										}
										v259 = bic_r(v141, v257);
										v260 = bsl_r(v259, splat(if true { u32::MAX } else { 0 }), v258);
										v41 = v260;
										break 'b4;
									}
								} else {
									v41 = v140;
									break 'b4;
								}
							}
						} else {
							v41 = v140;
							break 'b4;
						}
					}
				} else {
					v41 = v52;
					break 'b4;
				}
			}
		} else {
			v39 = i245588a51c29f616(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, v31, a3, a4, a5);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8238a1fbb0f6a8ce(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i824bc44ed16653ff(cx: Cx) {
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
	ic06289e83ebbca9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i826e68b598d2b3b8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i888c195f0c684163(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82707bd2c1e110d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = ia33283cf07538227(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i827bf975c166828e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37376);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				v127 = lda_u32(add64(v81, splat64(32u64 as u64)), v123);
				v131 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v132 = and_r(v123, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add64(v75, splat64(8u64 as u64));
					v137 = lda_u32(v136, v132);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v137);
					v140 = lda_u64(add64(v81, splat64(0u64 as u64)), v132);
					v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, (lo::<1, 2>(v140)));
					v143 = (l64(v138)[first(&v132)] as u64);
					v144 = (l64(v142)[first(&v132)] as u64);
					ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v143, v144);
					v146 = lda_u32(v136, v132);
					v147 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v52, v146);
					v148 = (((v52 as u64)) as *const u64).read_unaligned();
					v149 = lda_u32(v136, v132);
					v150 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v148, v149);
					v152 = lda_u64(add64(v150, splat64(24u64 as u64)), v132);
					v153 = (l64(v147)[first(&v132)] as u64);
					v154 = (l64(v152)[first(&v132)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v153, v154);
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
		i12d0483484e2c05c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82b0f7603a269bc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 216);
		v7 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, a1, a2, true);
		v9 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v1, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v1, 216);
		v12 = fla(cx.fp as u64 + 21248, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7636, 216);
		v17 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v18 = fla(cx.fp as u64 + 23296, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, v33);
	v35 = fla(cx.fp as u64 + 21260, 64);
	v36 = ld_u32(((cx.fp as u64 + 21260)) as *const u8, iota(0), 64);
	return v36;
}

