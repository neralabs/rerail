//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddc2dc08a4df2116(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddce9756a490d29d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v21);
					v39 = i748f21cf8c9fab23(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i0eefeaf3cd60357e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = ia3ec42176f6c71d9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idde38e5e2da18c85(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = iccdf8f66ae902f77(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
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
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = i4862526078395e82(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `layer_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddf7d49ba312094c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i5df56efb806d8142(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1))));
							v44 = lda_u64(v15, v38);
							v45 = i5ff0d0486b90c83a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i5ff0d0486b90c83a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = iac84357642dea3bd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide03b1b798ac6e78(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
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
					v41 = i3734c501867ee4ec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i7e2c5b56372bbbf7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ia1b673dd59fafaa7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide6ac117e631cd09(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i190c64ec52785511(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide91733310eddf23(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v356: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v374: bool;
	let mut v434: R<4>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v389: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v397: R<2>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v585: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v409: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v220: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v533: bool;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v431: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v603: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v624: R<2>;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v688: bool;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v643: R<2>;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v703: R<4>;
	let mut v704: u64;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v712: R<4>;
	let mut v716: R<4>;
	let mut v724: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v738: bool;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v670: R<2>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v752: u64;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v868: bool;
	let mut v760: R<4>;
	let mut v764: R<4>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v775: bool;
	let mut v889: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v780: R<2>;
	let mut v781: R<4>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v798: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v809: R<4>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v826: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v944: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v858: R<2>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = (l64(a3)[first(&v3) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v3);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v3);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v50 = i2222030952adbdad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v94 = id7732db905363372(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = i27bc77c24ad40351(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v14 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = iee2ad1c9896da55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v14 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b56: {
									v195 = fla((cx.fp as u64).wrapping_add(12544), 368);
									v196 = fla((cx.fp as u64).wrapping_add(24320), 368);
									v197 = (l64(a0)[first(&v150) & 7] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										ie79b6e6a68712d65(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v150, 368);
										break 'b56;
									} else {
										i787244a58974328d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v150, 368);
										break 'b56;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v150, 368);
								ibab0f16d70d2ac32(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v150, a0, v195, v50, v166);
								v213 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v150, v195);
								(v215, v216, v217, v218, v219) = (v150, v213, v149, splat(0u32 as u32), v148);
								'l62: loop {
									'b77: {
										v220 = any(&v215);
										if v220 {
											v229 = cne_r(v216, splat(4294967295u32 as u32));
											v230 = and_r(v215, v229);
											v231 = any(&v230);
											if v231 {
												'b94: {
													v234 = and_r(v230, v154);
													v235 = any(&v234);
													if v235 {
														'b102: {
															v238 = cge_r(v216, v164);
															v239 = v238;
															v240 = bic_r(v234, v239);
															v241 = any(&v240);
															if v241 {
																v251 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v240, a0, v143, v216);
																v253 = bsl_r(v240, ceq_r(v251, R([vdupq_n_u32(0); 2])), v238);
																v256 = v253;
																break 'b102;
															} else {
																v256 = v238;
																break 'b102;
															}
														}
														v257 = bsl_r(v234, v256, v135);
														v244 = v257;
														break 'b94;
													} else {
														v244 = v135;
														break 'b94;
													}
												}
												'b113: {
													v245 = v244;
													v246 = and_r(v230, v245);
													v247 = bic_r(v230, v246);
													v248 = bic_r(v247, v217);
													v249 = any(&v248);
													if v249 {
														v259 = ie1f13aea5e72a9d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v248, a0, a1, v50, v94, v216);
														v261 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
														v262 = and_r(v248, v261);
														v263 = orr_r(v246, v262);
														v264 = bic_r(v248, v263);
														v265 = bic_r(v264, v217);
														v266 = any(&v265);
														if v266 {
															'b129: {
																v275 = cne_r(v166, splat(4294967295u32 as u32));
																v276 = v275;
																v277 = and_r(v265, v276);
																v278 = any(&v277);
																if v278 {
																	v281 = lda_u64(v42, v277);
																	v282 = i34d20099eaf9b5ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v277, a0, v281, v96, v50, v166, v94, v216, v194);
																	v284 = bsl_r(v277, ceq_r(v282, R([vdupq_n_u32(0); 2])), v275);
																	v287 = v284;
																	break 'b129;
																} else {
																	v287 = v275;
																	break 'b129;
																}
															}
															v288 = v287;
															v289 = and_r(v265, v288);
															v290 = orr_r(v263, v289);
															v291 = bic_r(v265, v290);
															v292 = bic_r(v291, v217);
															v293 = any(&v292);
															if v293 {
																v295 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v292, a0, a1, v216, splat((1i64 as i32) as u32), a3, a4, v218);
																v296 = bsl_r(v292, v295, v218);
																if a2 {
																	v299 = bsl_r(v292, v295, v219);
																	v300 = orr_r(v217, v292);
																	(v269, v270, v271) = (v300, v296, v299);
																	break 'b113;
																} else {
																	(v269, v270, v271) = (v217, v296, v219);
																	break 'b113;
																}
															} else {
																(v269, v270, v271) = (v217, v218, v219);
																break 'b113;
															}
														} else {
															(v269, v270, v271) = (v217, v218, v219);
															break 'b113;
														}
													} else {
														(v269, v270, v271) = (v217, v218, v219);
														break 'b113;
													}
												}
												v272 = bic_r(v230, v269);
												v273 = any(&v272);
												if v273 {
													v303 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v272, v195);
													v304 = bsl_r(v272, v303, v216);
													(v215, v216, v217, v218, v219) = (v272, v304, v269, v270, v271);
													continue 'l62;
												} else {
													(v222, v223, v224) = (v269, v270, v271);
													break 'b77;
												}
											} else {
												(v222, v223, v224) = (v217, v218, v219);
												break 'b77;
											}
										} else {
											(v222, v223, v224) = (v217, v218, v219);
											break 'b77;
										}
									}
									v225 = bic_r(v150, v222);
									v226 = any(&v225);
									if v226 {
										'b105: {
											v308 = cne_r(v166, splat(4294967295u32 as u32));
											v309 = and_r(v225, v308);
											v310 = bic_r(v225, v308);
											v311 = any(&v309);
											if v311 {
												v314 = i27bc77c24ad40351(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v309, a0, a1, v166, a2, a3, a4, v223);
												v317 = v314;
												break 'b105;
											} else {
												v317 = splat(v14 as u32);
												break 'b105;
											}
										}
										v319 = bsl_r(v225, bsl_r(v310, v223, v317), v224);
										v320 = orr_r(v222, v225);
										(v104, v105, v106) = (v320, v319, v223);
										break 'b10;
									} else {
										(v104, v105, v106) = (v222, v224, v223);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v322 = lda_u64(v42, v107);
						v323 = add64(a0, splat64(208u64 as u64));
						v324 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v107, v322, v323, v50);
						v326 = cne_r(v324, splat(4294967295u32 as u32));
						v327 = and_r(v107, v326);
						v328 = any(&v327);
						if v328 {
							v331 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v323), &v327, 56);
							v333 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v334 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v339 = lda_u32(add64(v334, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v324)), R([vdupq_n_u32(0); 2]))), v327);
							v340 = i93f0d5fede1df078(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v327, v323, v324);
							v342 = cge_r(v339, v340);
							v343 = and_r(v327, v342);
							v344 = bsl_r(v343, splat(0u32 as u32), v105);
							v345 = orr_r(v104, v343);
							v346 = bic_r(v327, v345);
							v347 = any(&v346);
							if v347 {
								v356 = fla((cx.fp as u64).wrapping_add(43008), 56);
								cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), l64(v323), &v346, 56);
								v358 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v359 = fla((cx.fp as u64).wrapping_add(43040), 56);
								v360 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v365 = lda_u32(add64(v358, mul64(cat_w(add_r(v360, v324), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v346);
								v366 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, a0, v365);
								(v369, v370, v371, v372, v373) = (v346, v339, v345, v106, v344);
								'l28: loop {
									'b40: {
										v374 = any(&v369);
										if v374 {
											v384 = clt_r(v370, v340);
											v385 = and_r(v369, v384);
											v386 = any(&v385);
											if v386 {
												'b51: {
													v389 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v385, a0);
													v391 = ne64(v389, splat64(0u64 as u64));
													v392 = and_r(v385, v391);
													v393 = any(&v392);
													if v393 {
														{ let a = l64(add64(v389, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v392); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v400 = ic0f6efdf052cd0f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v385, a0, a1, v366, v370);
													v402 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v403 = and_r(v385, v402);
													v404 = bic_r(v385, v403);
													v405 = bic_r(v404, v371);
													v406 = any(&v405);
													if v406 {
														v409 = lda_u64(add64(v366, splat64(600u64 as u64)), v405);
														v415 = lda_u32(add64(v366, add64(v409, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v405);
														v416 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v405, a0, a1, v370, v415, a3, a4, v372);
														v417 = bsl_r(v405, v416, v372);
														if a2 {
															v426 = bsl_r(v405, v416, v373);
															v427 = orr_r(v371, v405);
															(v420, v421, v422) = (v427, v417, v426);
															break 'b65;
														} else {
															(v420, v421, v422) = (v371, v417, v373);
															break 'b65;
														}
													} else {
														(v420, v421, v422) = (v371, v372, v373);
														break 'b65;
													}
												}
												v423 = bic_r(v385, v420);
												v424 = any(&v423);
												if v424 {
													v431 = bsl_r(v423, add_r(v370, splat(1u32 as u32)), v370);
													(v369, v370, v371, v372, v373) = (v423, v431, v420, v421, v422);
													continue 'l28;
												} else {
													(v376, v377, v378) = (v420, v421, v422);
													break 'b40;
												}
											} else {
												(v376, v377, v378) = (v371, v372, v373);
												break 'b40;
											}
										} else {
											(v376, v377, v378) = (v371, v372, v373);
											break 'b40;
										}
									}
									v379 = bic_r(v346, v376);
									v380 = bsl_r(v379, v377, v378);
									v381 = orr_r(v376, v379);
									(v350, v351, v352) = (v381, v380, v377);
									break 'b25;
								}
							} else {
								(v350, v351, v352) = (v345, v344, v106);
								break 'b25;
							}
						} else {
							(v350, v351, v352) = (v104, v105, v106);
							break 'b25;
						}
					}
					v353 = bic_r(v107, v350);
					v354 = any(&v353);
					if v354 {
						v434 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v323), &v353, 56);
						v436 = fla((cx.fp as u64).wrapping_add(37416), 56);
						v437 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v438 = cle_r(v437, splat(1u32 as u32));
						v439 = v438;
						v440 = bic_r(v353, v439);
						v441 = fla((cx.fp as u64).wrapping_add(37420), 56);
						v442 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v446 = ceq_r(orr_r(v438, ceq_r(v442, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v447 = and_r(v353, v446);
						v448 = bsl_r(v447, splat(0u32 as u32), v351);
						v449 = orr_r(v350, v447);
						v450 = bic_r(v353, v449);
						v451 = any(&v450);
						if v451 {
							'b48: {
								v454 = lda_u64(v42, v450);
								v455 = mul_r(splat(8u32 as u32), v50);
								v461 = lda_u32(add64(v454, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v462 = lda_u64(v42, v450);
								v468 = lda_u32(add64(v462, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v469 = iee2ad1c9896da55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, a0, v461);
								v470 = lda_u64(v44, v450);
								v472 = lda_u32(add64(v470, v63), v450);
								v476 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v472.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v477 = bic_r(v450, v476);
								v479 = bsl_r(v477, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v480 = i73287bf9b43655ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, a0);
								v481 = v479;
								v482 = ic34800eff2ab82ea(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, v323, v481, v480);
								v483 = sub_r(R([vdupq_n_u32(0); 2]), v481);
								v484 = ic34800eff2ab82ea(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, v323, v483, v480);
								v486 = ceq_r(v468, splat(4294967295u32 as u32));
								v487 = and_r(v450, v486);
								v488 = any(&v487);
								if v488 {
									v491 = ceq_r(v461, splat(4294967295u32 as u32));
									v494 = orr_r(v491, ceq_r(v484, R([vdupq_n_u32(0); 2])));
									v495 = and_r(v487, v494);
									v496 = bsl_r(v495, splat(0u32 as u32), v448);
									v497 = orr_r(v449, v495);
									v498 = bic_r(v487, v497);
									v499 = any(&v498);
									if v499 {
										'b59: {
											v508 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v509 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v510 = (l64(a0)[first(&v498) & 7] as u64);
											v512 = eq64(a0, splat64(v510 as u64));
											v513 = bic_r(v498, v512);
											v514 = any(&v513);
											if v514 {
												i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v498, a0, v461);
												v518 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v498, 368);
												break 'b59;
											} else {
												i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v498, v510, v461);
												v522 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v498, 368);
												break 'b59;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v498, 368);
										v526 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v498, v508);
										(v528, v529, v530, v531, v532) = (v498, v526, v497, v352, v496);
										'l66: loop {
											'b80: {
												v533 = any(&v528);
												if v533 {
													v543 = cne_r(v529, splat(4294967295u32 as u32));
													v544 = and_r(v528, v543);
													v545 = any(&v544);
													if v545 {
														'b97: {
															v548 = ie1f13aea5e72a9d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v544, a0, a1, v50, v461, v529);
															v549 = ceq_r(v548, R([vdupq_n_u32(0); 2]));
															v550 = v549;
															v551 = bic_r(v544, v550);
															v552 = any(&v551);
															if v552 {
																v555 = i305aee8998da55d6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v551, a0, a1, v50, v529, (-1i64 as i32));
																v557 = bsl_r(v551, ceq_r(v555, R([vdupq_n_u32(0); 2])), v549);
																v560 = v557;
																break 'b97;
															} else {
																v560 = v549;
																break 'b97;
															}
														}
														'b116: {
															v561 = v560;
															v562 = and_r(v544, v561);
															v563 = bic_r(v544, v562);
															v564 = bic_r(v563, v530);
															v565 = any(&v564);
															if v565 {
																v567 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v564, a0, a1, v529, v483, a3, a4, v531);
																v568 = bsl_r(v564, v567, v531);
																if a2 {
																	v577 = bsl_r(v564, v567, v532);
																	v578 = orr_r(v530, v564);
																	(v571, v572, v573) = (v578, v568, v577);
																	break 'b116;
																} else {
																	(v571, v572, v573) = (v530, v568, v532);
																	break 'b116;
																}
															} else {
																(v571, v572, v573) = (v530, v531, v532);
																break 'b116;
															}
														}
														v574 = bic_r(v544, v571);
														v575 = any(&v574);
														if v575 {
															v581 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v574, v508);
															v582 = bsl_r(v574, v581, v529);
															(v528, v529, v530, v531, v532) = (v574, v582, v571, v572, v573);
															continue 'l66;
														} else {
															(v535, v536, v537) = (v571, v572, v573);
															break 'b80;
														}
													} else {
														(v535, v536, v537) = (v530, v531, v532);
														break 'b80;
													}
												} else {
													(v535, v536, v537) = (v530, v531, v532);
													break 'b80;
												}
											}
											v538 = bic_r(v498, v535);
											v539 = bsl_r(v538, v536, v537);
											v540 = orr_r(v535, v538);
											(v502, v503, v504) = (v540, v536, v539);
											break 'b48;
										}
									} else {
										(v502, v503, v504) = (v497, v352, v496);
										break 'b48;
									}
								} else {
									(v502, v503, v504) = (v449, v352, v448);
									break 'b48;
								}
							}
							v505 = bic_r(v450, v502);
							v506 = any(&v505);
							if v506 {
								'b67: {
									v585 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v505, a0);
									v586 = v482;
									v587 = and_r(v505, v586);
									v588 = bic_r(v505, v586);
									v589 = any(&v587);
									if v589 {
										v592 = iee2ad1c9896da55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v587, a0, v468);
										v595 = v592;
										break 'b67;
									} else {
										v595 = splat(v14 as u32);
										break 'b67;
									}
								}
								v596 = bsl_r(v588, v469, v595);
								(v598, v599, v600, v601, v602) = (v505, v469, v502, v503, v504);
								'l74: loop {
									'b91: {
										v603 = any(&v598);
										if v603 {
											v612 = clt_r(v599, v596);
											v613 = and_r(v598, v612);
											v614 = any(&v613);
											if v614 {
												'b108: {
													v618 = ne64(v585, splat64(0u64 as u64));
													v619 = and_r(v613, v618);
													v620 = any(&v619);
													if v620 {
														{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v619); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v627 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v613, a0, v468, v599);
													v628 = ceq_r(v627, R([vdupq_n_u32(0); 2]));
													v629 = v628;
													v630 = bic_r(v613, v629);
													v631 = any(&v630);
													if v631 {
														v633 = ie1f13aea5e72a9d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v630, a0, a1, v50, v468, v599);
														v635 = bsl_r(v630, ceq_r(v633, R([vdupq_n_u32(0); 2])), v628);
														v638 = v635;
														break 'b126;
													} else {
														v638 = v628;
														break 'b126;
													}
												}
												'b137: {
													v639 = v638;
													v640 = bic_r(v613, v639);
													v641 = any(&v640);
													if v641 {
														v643 = i305aee8998da55d6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v640, a0, a1, v50, v599, (1i64 as i32));
														v645 = bsl_r(v640, ceq_r(v643, R([vdupq_n_u32(0); 2])), v638);
														v648 = v645;
														break 'b137;
													} else {
														v648 = v638;
														break 'b137;
													}
												}
												'b151: {
													v649 = v648;
													v650 = and_r(v613, v649);
													v651 = bic_r(v613, v650);
													v652 = bic_r(v651, v600);
													v653 = any(&v652);
													if v653 {
														v655 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v652, a0, a1, v599, v481, a3, a4, v601);
														v656 = bsl_r(v652, v655, v601);
														if a2 {
															v665 = bsl_r(v652, v655, v602);
															v666 = orr_r(v600, v652);
															(v659, v660, v661) = (v666, v656, v665);
															break 'b151;
														} else {
															(v659, v660, v661) = (v600, v656, v602);
															break 'b151;
														}
													} else {
														(v659, v660, v661) = (v600, v601, v602);
														break 'b151;
													}
												}
												v662 = bic_r(v613, v659);
												v663 = any(&v662);
												if v663 {
													v670 = bsl_r(v662, add_r(v599, splat(1u32 as u32)), v599);
													(v598, v599, v600, v601, v602) = (v662, v670, v659, v660, v661);
													continue 'l74;
												} else {
													(v605, v606, v607) = (v659, v660, v661);
													break 'b91;
												}
											} else {
												(v605, v606, v607) = (v600, v601, v602);
												break 'b91;
											}
										} else {
											(v605, v606, v607) = (v600, v601, v602);
											break 'b91;
										}
									}
									v608 = bic_r(v505, v605);
									v609 = any(&v608);
									if v609 {
										v673 = ceq_r(v461, splat(4294967295u32 as u32));
										v676 = orr_r(v673, ceq_r(v484, R([vdupq_n_u32(0); 2])));
										v677 = and_r(v608, v676);
										v678 = bsl_r(v677, v606, v607);
										v679 = orr_r(v605, v677);
										v680 = bic_r(v608, v679);
										v681 = any(&v680);
										if v681 {
											(v686, v687) = (v680, v468);
											'l119: loop {
												'b134: {
													v688 = any(&v686);
													if v688 {
														v695 = cne_r(v687, splat(4294967295u32 as u32));
														v698 = and_r(v695, cne_r(v687, v461));
														v699 = and_r(v686, v698);
														v700 = any(&v699);
														if v700 {
															'b146: {
																v703 = fla((cx.fp as u64).wrapping_add(13312), 80);
																v704 = (l64(a0)[first(&v699) & 7] as u64);
																v706 = eq64(a0, splat64(v704 as u64));
																v707 = bic_r(v699, v706);
																v708 = any(&v707);
																if v708 {
																	idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v699, a0, v687);
																	v712 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v699, 80);
																	break 'b146;
																} else {
																	i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v699, v704, v687);
																	v716 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v699, 80);
																	break 'b146;
																}
															}
															v720 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v721 = bsl_r(v699, v720, v687);
															v722 = bic_r(v699, v679);
															(v686, v687) = (v722, v721);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v691 = ceq_r(v687, v461);
													v692 = and_r(v680, v691);
													v693 = any(&v692);
													if v693 {
														v724 = bsl_r(v692, v468, v687);
														(v733, v734, v735, v736, v737) = (v692, v724, v679, v606, v678);
														'l147: loop {
															'b160: {
																v738 = any(&v733);
																if v738 {
																	v745 = cne_r(v734, v461);
																	v746 = and_r(v733, v745);
																	v747 = any(&v746);
																	if v747 {
																		'b166: {
																			v750 = fla((cx.fp as u64).wrapping_add(13312), 80);
																			v751 = fla((cx.fp as u64).wrapping_add(15872), 80);
																			v752 = (l64(a0)[first(&v746) & 7] as u64);
																			v754 = eq64(a0, splat64(v752 as u64));
																			v755 = bic_r(v746, v754);
																			v756 = any(&v755);
																			if v756 {
																				idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v746, a0, v734);
																				v760 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v746, 80);
																				break 'b166;
																			} else {
																				i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v746, v752, v734);
																				v764 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v746, 80);
																				break 'b166;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v746, 80);
																		v768 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v746, v750);
																		(v770, v771, v772, v773, v774) = (v746, splat(0u32 as u32), v735, v736, v737);
																		'l170: loop {
																			'b178: {
																				v775 = any(&v770);
																				if v775 {
																					v786 = clt_r(v771, v768);
																					v787 = and_r(v770, v786);
																					v788 = any(&v787);
																					if v788 {
																						'b184: {
																							v792 = ne64(v585, splat64(0u64 as u64));
																							v793 = and_r(v787, v792);
																							v794 = any(&v793);
																							if v794 {
																								{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v793); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v801 = ic8c77cc47e2f7162(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v787, a0, v750, v771);
																							v802 = ceq_r(v801, splat(4294967295u32 as u32));
																							v804 = orr_r(v802, cge_r(v801, v469));
																							v805 = v804;
																							v806 = bic_r(v787, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = fla((cx.fp as u64).wrapping_add(13364), 80);
																								v810 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																								v811 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v806, a0, v810, v801);
																								v813 = bsl_r(v806, ceq_r(v811, R([vdupq_n_u32(0); 2])), v804);
																								v816 = v813;
																								break 'b190;
																							} else {
																								v816 = v804;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v817 = v816;
																							v818 = bic_r(v787, v817);
																							v819 = any(&v818);
																							if v819 {
																								v821 = ie1f13aea5e72a9d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v818, a0, a1, v50, v461, v801);
																								v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 2])), v816);
																								v826 = v823;
																								break 'b196;
																							} else {
																								v826 = v816;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v827 = v826;
																							v828 = bic_r(v787, v827);
																							v829 = any(&v828);
																							if v829 {
																								v831 = i305aee8998da55d6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v828, a0, a1, v50, v801, (-1i64 as i32));
																								v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 2])), v826);
																								v836 = v833;
																								break 'b204;
																							} else {
																								v836 = v826;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v837 = v836;
																							v838 = and_r(v787, v837);
																							v839 = bic_r(v787, v838);
																							v840 = bic_r(v839, v772);
																							v841 = any(&v840);
																							if v841 {
																								v843 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v840, a0, a1, v801, v483, a3, a4, v773);
																								v844 = bsl_r(v840, v843, v773);
																								if a2 {
																									v853 = bsl_r(v840, v843, v774);
																									v854 = orr_r(v772, v840);
																									(v847, v848, v849) = (v854, v844, v853);
																									break 'b211;
																								} else {
																									(v847, v848, v849) = (v772, v844, v774);
																									break 'b211;
																								}
																							} else {
																								(v847, v848, v849) = (v772, v773, v774);
																								break 'b211;
																							}
																						}
																						v850 = bic_r(v787, v847);
																						v851 = any(&v850);
																						if v851 {
																							v858 = bsl_r(v850, add_r(v771, splat(1u32 as u32)), v771);
																							(v770, v771, v772, v773, v774) = (v850, v858, v847, v848, v849);
																							continue 'l170;
																						} else {
																							(v777, v778, v779) = (v847, v848, v849);
																							break 'b178;
																						}
																					} else {
																						(v777, v778, v779) = (v772, v773, v774);
																						break 'b178;
																					}
																				} else {
																					(v777, v778, v779) = (v772, v773, v774);
																					break 'b178;
																				}
																			}
																			v780 = bic_r(v746, v777);
																			v781 = fla((cx.fp as u64).wrapping_add(13364), 80);
																			v782 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																			v783 = bsl_r(v780, v782, v734);
																			(v733, v734, v735, v736, v737) = (v780, v783, v777, v778, v779);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v740 = bic_r(v692, v735);
															v741 = bsl_r(v740, v736, v737);
															v742 = orr_r(v735, v740);
															(v727, v728, v729) = (v742, v736, v741);
															break 'b148;
														}
													} else {
														(v727, v728, v729) = (v679, v606, v678);
														break 'b148;
													}
												}
												v730 = bic_r(v680, v727);
												v731 = any(&v730);
												if v731 {
													(v863, v864, v865, v866, v867) = (v730, splat(0u32 as u32), v727, v728, v729);
													'l161: loop {
														'b169: {
															v868 = any(&v863);
															if v868 {
																v877 = clt_r(v864, v469);
																v878 = and_r(v863, v877);
																v879 = any(&v878);
																if v879 {
																	'b175: {
																		v883 = ne64(v585, splat64(0u64 as u64));
																		v884 = and_r(v878, v883);
																		v885 = any(&v884);
																		if v885 {
																			{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v884); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v892 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v878, a0, v461, v864);
																		v893 = ceq_r(v892, R([vdupq_n_u32(0); 2]));
																		v894 = v893;
																		v895 = bic_r(v878, v894);
																		v896 = any(&v895);
																		if v896 {
																			v898 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v895, a0, v468, v864);
																			v899 = bsl_r(v895, v898, v893);
																			v902 = v899;
																			break 'b183;
																		} else {
																			v902 = v893;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v903 = v902;
																		v904 = bic_r(v878, v903);
																		v905 = any(&v904);
																		if v905 {
																			v907 = ie1f13aea5e72a9d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v904, a0, a1, v50, v461, v864);
																			v909 = bsl_r(v904, ceq_r(v907, R([vdupq_n_u32(0); 2])), v902);
																			v912 = v909;
																			break 'b189;
																		} else {
																			v912 = v902;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v913 = v912;
																		v914 = bic_r(v878, v913);
																		v915 = any(&v914);
																		if v915 {
																			v917 = i305aee8998da55d6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v914, a0, a1, v50, v864, (-1i64 as i32));
																			v919 = bsl_r(v914, ceq_r(v917, R([vdupq_n_u32(0); 2])), v912);
																			v922 = v919;
																			break 'b195;
																		} else {
																			v922 = v912;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v923 = v922;
																		v924 = and_r(v878, v923);
																		v925 = bic_r(v878, v924);
																		v926 = bic_r(v925, v865);
																		v927 = any(&v926);
																		if v927 {
																			v929 = id028f04fb3163304(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v926, a0, a1, v864, v483, a3, a4, v866);
																			v930 = bsl_r(v926, v929, v866);
																			if a2 {
																				v939 = bsl_r(v926, v929, v867);
																				v940 = orr_r(v865, v926);
																				(v933, v934, v935) = (v940, v930, v939);
																				break 'b203;
																			} else {
																				(v933, v934, v935) = (v865, v930, v867);
																				break 'b203;
																			}
																		} else {
																			(v933, v934, v935) = (v865, v866, v867);
																			break 'b203;
																		}
																	}
																	v936 = bic_r(v878, v933);
																	v937 = any(&v936);
																	if v937 {
																		v944 = bsl_r(v936, add_r(v864, splat(1u32 as u32)), v864);
																		(v863, v864, v865, v866, v867) = (v936, v944, v933, v934, v935);
																		continue 'l161;
																	} else {
																		(v870, v871, v872) = (v933, v934, v935);
																		break 'b169;
																	}
																} else {
																	(v870, v871, v872) = (v865, v866, v867);
																	break 'b169;
																}
															} else {
																(v870, v871, v872) = (v865, v866, v867);
																break 'b169;
															}
														}
														v873 = bic_r(v730, v870);
														v874 = bsl_r(v873, v871, v872);
														v59 = v874;
														break 'b5;
													}
												} else {
													v59 = v729;
													break 'b5;
												}
											}
										} else {
											v59 = v678;
											break 'b5;
										}
									} else {
										v59 = v607;
										break 'b5;
									}
								}
							} else {
								v59 = v504;
								break 'b5;
							}
						} else {
							v59 = v448;
							break 'b5;
						}
					} else {
						v59 = v351;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i7e756a94b1124c95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ideb7652fce77c6de(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = ife290dc6785afce4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idef298d89e431975(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 2]));
}

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idefdf8fdd3833a2a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ibef59de6936855bd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = iee53156ff1379430(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = i152ed55a388cdde3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idf1efb10bb80677a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: bool;
	let mut v26: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(208u64);
		v15 = (cx.fp as u64).wrapping_add(11776);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 56);
		v17 = (cx.fp as u64).wrapping_add(11828);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v18 == 2u32);
		if v19 {
			v21 = (cx.fp as u64).wrapping_add(11820);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v23 = (v22 == 1u32);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v19;
			break 'b3;
		}
	}
	'b8: {
		v27 = splat(if v26 { u32::MAX } else { 0 });
		v28 = and_r(v0, v27);
		v29 = (cx.fp as u64).wrapping_add(11816);
		v30 = (((base_on(&v28, (v29 as u64)) as u64)) as *const u32).read_unaligned();
		v33 = splat(if ((v26 & ((v30 != 0u32)))) { u32::MAX } else { 0 });
		v34 = and_r(v0, v33);
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(9728), 4);
			{ let i = words2(iota(0)); stj_u32(v35, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v40 = idcb7b7a949ac45ef(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v35, splat64(a0 as u64), a1, a2, v38);
			v42 = ceq_r(v40, splat(4294967295u32 as u32));
			v43 = and_r(v35, v42);
			v44 = orr_r(v34, v43);
			v45 = bic_r(v35, v44);
			v46 = any(&v45);
			if v46 {
				v51 = (cx.fp as u64).wrapping_add(17408);
				core::ptr::copy((v14 as u64) as *const u8, (v51 as u64) as *mut u8, 56);
				v53 = (((v51 as u64)) as *const u64).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(17440);
				v55 = (((v54 as u64)) as *const u32).read_unaligned();
				v56 = add_r(splat(v55 as u32), a2);
				v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v45, v56), 4);
				v61 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, a0, v60);
				v64 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v45, v40), 1);
				(v67, v68, v69) = (v45, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = i3f0a9efced03688c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v77, splat64(a0 as u64), a1, v61, v81);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v44);
								v88 = any(&v87);
								if v88 {
									v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9728)) as *const u32).add(4 * r))));
									v93 = add_r(v91, mul_r(splat(4u32 as u32), v81));
									v96 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v87, v93), 1);
									v97 = bsl_r(v87, v96, v68);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l9;
								} else {
									v72 = v86;
									break 'b14;
								}
							} else {
								v72 = v69;
								break 'b14;
							}
						} else {
							v72 = v69;
							break 'b14;
						}
					}
					v73 = bsl_r(v45, v72, splat(0u32 as u32));
					v49 = v73;
					break 'b8;
				}
			} else {
				v49 = splat(0u32 as u32);
				break 'b8;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idf6df137ba70a3ec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idfb67d4761996bad(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i9a3de05fa970bdfb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ord_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0282b12b4f67feb(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = ifcfedd3fb2541450(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, a0, v46, add_r(v47, a2));
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v61 = bsl_r(v34, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29) = (v34, v61, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = i88dd801acdd9085c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie050dedf8f956be3(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v78: R<2>;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = i466ff9a96d4d96c9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v0, v18);
	(v21, v22, v23) = (v0, splat(0u32 as u32), v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(v22, v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(220u64 as u64)), v28);
				v36 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v28, a3, 1u32, 64u32, 64u32);
						v45 = i4976b91971f7a07a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v28, a3, 1u32, mul_r(splat(8u32 as u32), v40), 64u32);
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i2e635c768104e362(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v52, a1, v43, v45, v40, 8u32);
							v66 = lda_u64(v17, v52);
							v67 = i60641cf4445bcdf4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v52, v66, v22);
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v78 = bsl_r(v52, add_r(v22, splat(1u32 as u32)), v22);
						(v21, v22, v23) = (v52, v78, v51);
						continue 'l1;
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

/// `k0_text`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0652c12d650b008(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v21: R<4>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 2]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = idef298d89e431975(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie096e599a1433a92(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ia62da9825cb53916(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0e5f77a91d4630e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0ec9bc8eeb3bd38(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ib61c36735d108bed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie10b97a32ef36d61(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i19bb890e52f1a2da(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i19bb890e52f1a2da(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `atoms_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1dc5f422553ad24(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v55: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u32(v14, v3);
	v16 = add_r(v15, splat(80u32 as u32));
	v19 = and_r(v16, splat(((!7u32)) as u32));
	v20 = lda_u64(a0, v3);
	v23 = lda_u32(add64(v20, cat_w(v16, R([vdupq_n_u32(0); 2]))), v3);
	v26 = add_r(v19, mul_r(v23, splat((8i64 as i32) as u32)));
	v27 = lda_u64(a0, v3);
	v28 = lda_u32(v14, v3);
	v32 = lda_u32(add64(v27, cat_w(add_r(v28, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v34 = and_r(splat(((a2 as u32)) as u32), v32);
	(v36, v37) = (v3, v34);
	'l1: loop {
		'b6: {
			v38 = any(&v36);
			if v38 {
				v55 = lda_u64(a0, v36);
				v60 = lda_u32(add64(v55, cat_w(add_r(v26, mul_r(splat(8u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v36);
				v62 = cne_r(v60, splat(0u32 as u32));
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v69 = bsl_r(v63, and_r(add_r(v37, splat(1u32 as u32)), v32), v37);
					(v36, v37) = (v63, v69);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v40 = lda_u64(a0, v3);
		v42 = add_r(v26, mul_r(splat(8u32 as u32), v37));
		v45 = add64(v40, cat_w(add_r(v42, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v45, v3, splat(((a2.wrapping_shr(32u64 as u32) as u32)) as u32));
		v49 = lda_u64(a0, v3);
		v51 = add64(v49, cat_w(v42, R([vdupq_n_u32(0); 2])));
		sta_u32(v51, v3, splat(a1.wrapping_add(1u32) as u32));
		return ;
	}
}

