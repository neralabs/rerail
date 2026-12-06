//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_measure`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2291f78d1a584db(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v196: i64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v193: R<2>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v28 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v30 = add64(a1, cat_w(v28, R([vdupq_n_u32(0); 2])));
	sta_u32(v30, v5, splat(0u32 as u32));
	v34 = add64(a1, cat_w(add_r(v28, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v34, v5, splat(0u32 as u32));
	v38 = add64(a1, cat_w(add_r(v28, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v38, v5, splat(0u32 as u32));
	v42 = add64(a1, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v42, v5, splat(0u32 as u32));
	v44 = if4c2f3f2609acd8f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v5, a0, a2);
	v46 = ceq_r(v44, splat(4294967295u32 as u32));
	v47 = and_r(v5, v46);
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = add64(a0, splat64(176u64 as u64));
		v52 = lda_u32(v51, v48);
		v53 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v52, a2, splat(0u32 as u32));
		v54 = lda_u32(v51, v48);
		v55 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v54, a2, splat(1u32 as u32));
		v56 = i62a4034873f530a5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, a1, v53, v55);
		v57 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v53, v55, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v48, v57, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v60);
				if v70 {
					v79 = cne_r(v61, splat(4294967295u32 as u32));
					v80 = and_r(v60, v79);
					v81 = any(&v80);
					if v81 {
						'b15: {
							v84 = add64(a0, splat64(180u64 as u64));
							v85 = lda_u32(v84, v80);
							v86 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v80, a0, v85, v61, splat(2u32 as u32));
							v87 = bsl_w(v80, v86, v62);
							v88 = lda_u32(v84, v80);
							v89 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v80, a0, v88, v61, splat(3u32 as u32));
							v90 = bsl_w(v80, v89, v63);
							v91 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v64);
							v92 = ib6d8ab371c11f313(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v80, a0, v53, v55, v87, v90);
							v94 = bsl_r(v80, add_r(v65, splat(1u32 as u32)), v65);
							v95 = cgt_r(v92, splat(16u32 as u32));
							v98 = and_r(v95, ceq_r(v66, splat(0u32 as u32)));
							v99 = and_r(v80, v98);
							v100 = bsl_r(v99, splat(2u32 as u32), v66);
							v101 = lda_u32(v84, v80);
							v102 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v80, a0, v101, v61, splat(4u32 as u32));
							v104 = lda_u32(add64(a1, splat64(440u64 as u64)), v80);
							v107 = eq64(v102, cat_w(v104, R([vdupq_n_u32(0); 2])));
							v108 = and_r(v80, v107);
							v109 = any(&v108);
							if v109 {
								'b18: {
									v112 = lda_u32(v84, v108);
									v113 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v108, a0, v112, v61, splat(5u32 as u32));
									v115 = ceq_r(v92, splat(0u32 as u32));
									v116 = bic_r(v108, v115);
									v119 = i94aa21e156adacf4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v108, a1, v113, bsl_r(v116, sub_r(v92, splat(1u32 as u32)), splat(0u32 as u32)));
									v121 = cne_r(v119, splat(4294967295u32 as u32));
									v122 = and_r(v108, v121);
									v123 = bic_r(v108, v121);
									v124 = any(&v122);
									if v124 {
										v134 = i27dda814d5a6ff7e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v122, a1, v119);
										v136 = cgt_r(v134, v92);
										v137 = bic_r(v122, v136);
										v140 = bsl_r(v122, add_r(v67, bsl_r(v137, v92, v134)), v67);
										v143 = v140;
										break 'b18;
									} else {
										v143 = v67;
										break 'b18;
									}
								}
								v145 = ceq_r(v100, splat(0u32 as u32));
								v146 = and_r(v123, v145);
								v147 = bsl_r(v146, splat(10u32 as u32), v100);
								(v127, v128, v129) = (v108, v143, v147);
								break 'b15;
							} else {
								(v127, v128, v129) = (v16, v67, v100);
								break 'b15;
							}
						}
						'b24: {
							v130 = bic_r(v80, v127);
							v131 = bic_r(v130, v47);
							v132 = any(&v131);
							if v132 {
								v150 = bsl_r(v131, add_r(v128, v92), v128);
								v151 = lda_u32(v84, v131);
								v152 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v131, a0, v151, v61, splat(4u32 as u32));
								v154 = lda_u32(add64(a1, splat64(436u64 as u64)), v131);
								v157 = eq64(v152, cat_w(v154, R([vdupq_n_u32(0); 2])));
								v158 = and_r(v131, v157);
								v159 = orr_r(v127, v158);
								v160 = bic_r(v131, v159);
								v161 = bic_r(v160, v47);
								v162 = any(&v161);
								if v162 {
									v173 = bsl_r(v161, add_r(v68, splat(1u32 as u32)), v68);
									v174 = lda_u32(v84, v161);
									v175 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v161, a0, v174, v61, splat(5u32 as u32));
									v176 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v161, a1, v175, v92);
									v178 = ceq_r(v176, splat(4294967295u32 as u32));
									v179 = and_r(v161, v178);
									v180 = bic_r(v161, v178);
									v182 = bsl_r(v179, add_r(v69, splat(1u32 as u32)), v69);
									v183 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
									v185 = and_r(v183, cne_r(v176, splat(6u32 as u32)));
									v188 = and_r(v185, ceq_r(v129, splat(0u32 as u32)));
									v189 = and_r(v180, v188);
									v190 = bsl_r(v189, splat(3u32 as u32), v129);
									(v165, v166, v167, v168) = (v190, v150, v173, v182);
									break 'b24;
								} else {
									(v165, v166, v167, v168) = (v129, v150, v68, v69);
									break 'b24;
								}
							} else {
								(v165, v166, v167, v168) = (v129, v128, v68, v69);
								break 'b24;
							}
						}
						v169 = bic_r(v80, v47);
						v170 = any(&v169);
						if v170 {
							v193 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v169, a0, v53, v55, v91, v87, v90);
							(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v169, v193, v87, v90, v91, v94, v165, v166, v167, v168);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v94, v165, v166, v167, v168);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
					break 'b8;
				}
			}
			if v49 {
				'b21: {
					v196 = ((-1i64 as i32) as i64);
					v197 = ib6d8ab371c11f313(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v48, a0, v53, v55, splat64(v196 as u64), splat64(v196 as u64));
					v199 = cgt_r(v72, splat(64u32 as u32));
					v200 = and_r(v48, v199);
					v201 = bic_r(v48, v199);
					v202 = bsl_r(v200, splat(1u32 as u32), v73);
					v203 = cgt_r(v197, splat(16u32 as u32));
					v206 = and_r(v203, ceq_r(v202, splat(0u32 as u32)));
					v207 = and_r(v201, v206);
					v208 = bsl_r(v207, splat(2u32 as u32), v202);
					v210 = cne_r(v208, splat(0u32 as u32));
					v211 = and_r(v48, v210);
					v212 = any(&v211);
					if v212 {
						sta_u32(v42, v211, v208);
						v216 = orr_r(v47, v211);
						v219 = v216;
						break 'b21;
					} else {
						v219 = v47;
						break 'b21;
					}
				}
				v220 = bic_r(v48, v219);
				v221 = any(&v220);
				if v221 {
					v223 = v56;
					v224 = bic_r(v220, v223);
					v226 = add_r(v72, bsl_r(v224, splat(1u32 as u32), splat(0u32 as u32)));
					v229 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v226, splat(1u32 as u32))));
					sta_u32(v30, v220, add_r(v229, mul_r(splat(4u32 as u32), add_r(v74, v197))));
					sta_u32(v34, v220, bsl_r(v224, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)));
					sta_u32(v38, v220, orr_r(v226, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie246c51172de2bbf(cx: Cx) {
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
	i23e31992b979ad31(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie27b5c13d981d331(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i7b666e9490addc34(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2d36ddb9bfad3bf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_seeds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2d7bd2ee3094f9a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	'b10: {
		'b5: {
			v10 = k;
			v22 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v63 = i7879674360f84e1f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
								v64 = v62.wrapping_sub(v63);
								v37 = v64;
								break 'b10;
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
				if v51 {
					v69 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v70 = i7879674360f84e1f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
					v71 = v69.wrapping_sub(v70);
					v37 = v71;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v76 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v76 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v22 != 0u32)) {
						v85 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v87 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v88 = v85.wrapping_mul(v87);
						v37 = v88;
						break 'b10;
					} else {
						v91 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v93 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v94 = v91.wrapping_mul(v93);
						v37 = v94;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3094176a3dac8bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v116: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v152: u32;
	let mut v135: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v158: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v116.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v122 = v70.wrapping_add(8u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v123);
					v126 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v126);
					v129 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v132 = v127.wrapping_add(((((v129 as u32)) as u64)));
					if v104 {
						v152 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v152)) {
							v135 = 0u32;
							'l18: loop {
								v138 = (344u32.wrapping_add(4u32.wrapping_mul(v135)) as u64);
								v139 = v124.wrapping_add(v138);
								v141 = (((v132.wrapping_add(v138) as u64)) as *const u32).read_unaligned();
								(((v139 as u64)) as *mut u32).write_unaligned(v141);
								if v104 {
									v158 = v135.wrapping_add(1u32);
									if v104 {
										if ((v158 < v152)) {
											v135 = v158;
											continue 'l18;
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
					} else {
						break 'b17;
					}
				}
				v144 = (((v122 as u64)) as *const u32).read_unaligned();
				v145 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v144);
				v146 = (((v122 as u64)) as *const u32).read_unaligned();
				v147 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v61, v146);
				v149 = (((v147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if696b246a1d95bf0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v145, v149);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie321520472527d02(cx: Cx) {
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
	ic170ecdcb10a1a58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3331b49fb76389c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v35: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v16 = a4.wrapping_mul(v15);
		v21 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = v16.wrapping_add(v21);
		if ((a3 == 0u32)) {
			v35 = v22;
			break 'b3;
		} else {
			'b6: {
				v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v32 = v30.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v32 < 1024u32)) {
					v39 = v32;
					break 'b6;
				} else {
					v39 = 1024u32;
					break 'b6;
				}
			}
			v46 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v48 = v22.wrapping_add(v39.wrapping_mul(v46));
			v35 = v48;
			break 'b3;
		}
	}
	return v35;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie33f47b22821ddad(cx: Cx) {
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
	i963e179d2fe6378d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie36e8aeeb41f4752(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: i64;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v38: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 2]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<2, 4>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie38901542f9d1859(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i59ec08a76c059227(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3b71f37b3fcb0c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3f51a00e3f8560e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = id02abe6c05a9edee(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i69b4935881b6d772(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = icaaa79d7efd037b0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i31aa70cc8c014511(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3ff8800cdfcd9ad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `member_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie44ad5eb2e8af989(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i409e18fdd79b925a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie4634470f9f2d275(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie472ac929669f4c2(cx: Cx) {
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
	i71d86fbb1f7af3dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie47e606ac5001bc3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v251: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v212: R<2>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: bool;
	let mut v308: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: bool;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v312: u32;
	let mut v323: u64;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u64;
	let mut v375: i64;
	let mut v377: i64;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v233: u32;
	let mut v385: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v738: R<2>;
	let mut v739: u32;
	let mut v740: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v316: u32;
	let mut v388: R<4>;
	let mut v392: bool;
	let mut v445: bool;
	let mut v728: u32;
	let mut v742: u32;
	let mut v743: u32;
	let mut v744: u64;
	let mut v746: u64;
	let mut v747: u32;
	let mut v748: u32;
	let mut v751: u32;
	let mut v752: u64;
	let mut v754: u64;
	let mut v756: u64;
	let mut v758: u64;
	let mut v760: u64;
	let mut v762: u64;
	let mut v764: u64;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: bool;
	let mut v225: u32;
	let mut v317: bool;
	let mut v395: u64;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u64;
	let mut v426: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v779: R<2>;
	let mut v783: R<2>;
	let mut v781: bool;
	let mut v320: R<2>;
	let mut v455: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v784: R<2>;
	let mut v785: bool;
	let mut v787: u32;
	let mut v789: u32;
	let mut v802: u64;
	let mut v804: bool;
	let mut v456: u64;
	let mut v457: bool;
	let mut v716: u32;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v843: u32;
	let mut v808: R<2>;
	let mut v459: bool;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v811: u32;
	let mut v813: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v834: u64;
	let mut v836: bool;
	let mut v840: R<2>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v579: u32;
	let mut v580: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v604: u64;
	let mut v607: R<4>;
	let mut v608: R<2>;
	let mut v610: u32;
	let mut v611: u32;
	let mut v618: u32;
	let mut v628: u64;
	let mut v631: u64;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: u32;
	let mut v641: u32;
	let mut v648: u32;
	let mut v658: u64;
	let mut v660: R<4>;
	let mut v663: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v666: bool;
	let mut v667: u64;
	let mut v668: u64;
	let mut v500: u64;
	let mut v502: u32;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v674: u32;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v542: u64;
	let mut v543: u32;
	let mut v535: u64;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v510: u32;
	let mut v511: u64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v570: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v520: u32;
	let mut v521: u64;
	let mut v529: u64;
	let mut v532: u32;
	let mut v557: u64;
	let mut v550: u64;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u64;
	let mut v555: u64;
	let mut v559: u64;
	let mut v561: u32;
	let mut v564: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (cx.fp as u64).wrapping_add(12800);
						id68cac017738230f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, v51, v76, v86);
						v89 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (cx.fp as u64).wrapping_add(44544);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (cx.fp as u64).wrapping_add(44592);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						ibdefc3dfb9f2c134(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (cx.fp as u64).wrapping_add(44544);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (cx.fp as u64).wrapping_add(44584);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (cx.fp as u64).wrapping_add(44640);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (cx.fp as u64).wrapping_add(47104);
								ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v9, v52, v188);
								v191 = (cx.fp as u64).wrapping_add(55808);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (cx.fp as u64).wrapping_add(52224);
								core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(55040);
								i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v193, 4294967295u32, v195);
								v197 = (cx.fp as u64).wrapping_add(62976);
								iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v195);
								v199 = (cx.fp as u64).wrapping_add(79872);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (cx.fp as u64).wrapping_add(65024);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(45056);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(50176);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v205 as u64) as *const u8, (v207 as u64) as *mut u8, 64);
								v209 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a1, v51, v176, v207, 0u32, v154, 0u32, v173, a2);
								if ((!v209)) {
									v218 = orr_r(v174, v9);
									v221 = v218;
									break 'b52;
								} else {
									v221 = v174;
									break 'b52;
								}
							}
							v222 = bic_r(v9, v221);
							v223 = any(&v222);
							if v223 {
								v225 = v173.wrapping_add(1u32);
								if v223 {
									if ((v225 < v62)) {
										(v173, v174) = (v225, v221);
										continue 'l32;
									} else {
										v212 = v221;
										break 'b33;
									}
								} else {
									v212 = v221;
									break 'b33;
								}
							} else {
								v212 = v221;
								break 'b33;
							}
						}
					} else {
						v212 = v155;
						break 'b33;
					}
				}
				v213 = bic_r(v9, v212);
				v214 = any(&v213);
				if v214 {
					v233 = v154.wrapping_add(1u32);
					if v214 {
						if ((v233 < v60)) {
							(v154, v155) = (v233, v212);
							continue 'l17;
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
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v241, v242, v243, v244, v245, v246) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v248 = v141.wrapping_add(v242.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v264 = v56.wrapping_add(v242);
								v265 = (cx.fp as u64).wrapping_add(13824);
								v266 = (cx.fp as u64).wrapping_add(44544);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v268 = (cx.fp as u64).wrapping_add(44584);
								v269 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v270 = (cx.fp as u64).wrapping_add(44640);
								v271 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v277 = v269.wrapping_add(v242.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v278 = (cx.fp as u64).wrapping_add(17920);
								ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v277);
								v280 = (cx.fp as u64).wrapping_add(48128);
								if any(&v241) { core::ptr::copy((v280 as u64) as *const u8, (v278 as u64) as *mut u8, 88); }
								v282 = v60.wrapping_add(v264);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v284 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v285 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (((base_on(&v241, (v52.wrapping_add(((v284.wrapping_add(v282.wrapping_mul(v285).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v296 = (cx.fp as u64).wrapping_add(15872);
								i87cade53e5a62099(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v278, v295);
								v298 = (cx.fp as u64).wrapping_add(59904);
								if any(&v241) { core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 64); }
								if any(&v241) { core::ptr::copy((v296 as u64) as *const u8, (v265 as u64) as *mut u8, 64); }
								v302 = (((base_on(&v241, (v296.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v303 = bsl_r(v241, splat(v302 as u32), v243);
								v304 = v248.wrapping_add(8u32);
								v305 = v302;
								v306 = (v305 == 5u32);
								if v306 {
									v312 = 2u32;
									break 'b46;
								} else {
									v312 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v306 {
									v316 = v264;
									break 'b67;
								} else {
									v316 = 0u32;
									break 'b67;
								}
							}
							v317 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a1, v51, v304, v265, v312, v242, v316, 0u32, a2);
							if ((!v317)) {
								v320 = orr_r(v244, v241);
								(v257, v258, v259, v260) = (v320, v303, v245, v246);
								break 'b49;
							} else {
								(v257, v258, v259, v260) = (v244, v303, v245, v246);
								break 'b49;
							}
						} else {
							v308 = any(&v241);
							if v308 {
								'b59: {
									v323 = (cx.fp as u64).wrapping_add(13568);
									v324 = (cx.fp as u64).wrapping_add(44544);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v326 = (cx.fp as u64).wrapping_add(44584);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = (cx.fp as u64).wrapping_add(44640);
									v329 = (((v328 as u64)) as *const u32).read_unaligned();
									v335 = v327.wrapping_add(v242.wrapping_mul(v329).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v336 = (cx.fp as u64).wrapping_add(47104);
									ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v241, v52, v335);
									v338 = (cx.fp as u64).wrapping_add(55808);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v340 = (cx.fp as u64).wrapping_add(52224);
									core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
									v342 = (cx.fp as u64).wrapping_add(55040);
									i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v340, 4294967295u32, v342);
									v344 = (cx.fp as u64).wrapping_add(62976);
									iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v342);
									v346 = (cx.fp as u64).wrapping_add(79872);
									core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v348 = (cx.fp as u64).wrapping_add(65024);
									core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (cx.fp as u64).wrapping_add(45056);
									core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (cx.fp as u64).wrapping_add(50176);
									core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									v354 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v352 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
									core::ptr::copy((v354 as u64) as *const u8, (v323 as u64) as *mut u8, 64);
									v357 = (cx.fp as u64).wrapping_add(17664);
									core::ptr::copy((v323 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
									v359 = (cx.fp as u64).wrapping_add(19712);
									core::ptr::copy((v323 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v362 = (((v326 as u64)) as *const u32).read_unaligned();
									v363 = (((v328 as u64)) as *const u32).read_unaligned();
									v369 = v362.wrapping_add(v242.wrapping_mul(v363).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v370 = (cx.fp as u64).wrapping_add(25600);
									ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v369);
									v372 = (cx.fp as u64).wrapping_add(48128);
									core::ptr::copy((v372 as u64) as *const u8, (v370 as u64) as *mut u8, 88);
									v375 = (((v370.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v377 = (((v370.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v378 = bsl_w(v241, splat64(v375 as u64), v245);
									v379 = bsl_w(v241, splat64(v377 as u64), v246);
									v380 = i6d8336715eb602e7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v50, v60, v242);
									if ((v64 > 16u32)) {
										v385 = (words2(ge64s(v379, v378))[first(&v241) & 7] != 0);
										if v385 {
											v388 = v379;
											v392 = (words2(ge64(sub64(v388, v378), splat64(262144u64 as u64)))[first(&v241) & 7] != 0);
											if v392 {
												'b91: {
													v395 = (cx.fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v395 as u64) as *mut u8, 0, 12);
													(((v395 as u64)) as *mut u32).write_unaligned(1u32);
													v398 = (cx.fp as u64).wrapping_add(29188);
													(((v398 as u64)) as *mut u32).write_unaligned(3u32);
													v400 = (cx.fp as u64).wrapping_add(29192);
													(((v400 as u64)) as *mut u32).write_unaligned(4u32);
													v402 = (cx.fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v402 as u64) as *mut u8, 0, 12);
													(((v402 as u64)) as *mut u32).write_unaligned(3u32);
													v405 = (cx.fp as u64).wrapping_add(29700);
													(((v405 as u64)) as *mut u32).write_unaligned(4u32);
													v407 = (cx.fp as u64).wrapping_add(29704);
													(((v407 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v410 = (((v326 as u64)) as *const u32).read_unaligned();
													v411 = (((v328 as u64)) as *const u32).read_unaligned();
													v417 = v410.wrapping_add(v242.wrapping_mul(v411).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v418 = (cx.fp as u64).wrapping_add(32512);
													i45509137f8ae0802(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, 0u32, v64, v417);
													v420 = (cx.fp as u64).wrapping_add(67584);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
													v422 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
													v424 = (cx.fp as u64).wrapping_add(47360);
													i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v422, 4294967295u32, v424);
													v426 = (cx.fp as u64).wrapping_add(55296);
													iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v424);
													v428 = (cx.fp as u64).wrapping_add(72192);
													core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
													v430 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
													v432 = (cx.fp as u64).wrapping_add(30464);
													core::ptr::copy((v430 as u64) as *const u8, (v432 as u64) as *mut u8, 64);
													v434 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v432 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
													v436 = (((v434 as u64)) as *const u32).read_unaligned();
													if ((v436 == 0u32)) {
														v455 = 0u64;
														break 'b91;
													} else {
														v448 = (cx.fp as u64).wrapping_add(44592);
														v449 = (((v448 as u64)) as *const u64).read_unaligned();
														v450 = (cx.fp as u64).wrapping_add(44600);
														v451 = (((v450 as u64)) as *const u64).read_unaligned();
														v453 = 8u64.wrapping_mul(v449.wrapping_add(v451));
														v455 = v453;
														break 'b91;
													}
												}
												'b105: {
													v456 = v455.wrapping_add(128u64);
													v457 = (v380 != 0u32);
													if v457 {
														v459 = i084f228216b4484b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, v64);
														v460 = bsl_r(v241, splat(if v459 { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
														v463 = v460;
														break 'b105;
													} else {
														v463 = splat(if v457 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v308 {
														(v465, v466, v467, v468) = (v241, 0u32, splat64(v456 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v469 = (v466 > 0u32);
																if v469 {
																	v478 = bsl_r(v465, splat(if ((v380 == 0u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v481 = v478;
																	break 'b118;
																} else {
																	v481 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v482 = v481;
																v483 = bic_r(v465, v482);
																v484 = (v466 == 1u32);
																if v484 {
																	v487 = bsl_r(v483, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 }), splat(if v484 { u32::MAX } else { 0 }));
																	v490 = v487;
																	break 'b125;
																} else {
																	v490 = splat(if v484 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v493 = orr_r(v481, and_r(v490, v463));
																v494 = and_r(v465, v493);
																v495 = bic_r(v465, v494);
																v496 = bic_r(v495, v244);
																v497 = any(&v496);
																if v497 {
																	'b136: {
																		v500 = ((v466 as u64)).wrapping_mul(4u64);
																		v502 = (((v395.wrapping_add(v500) as u64)) as *const u32).read_unaligned();
																		if v497 {
																			v542 = v402.wrapping_add(v500);
																			v543 = (((v542 as u64)) as *const u32).read_unaligned();
																			if ((v502 < v543)) {
																				(v510, v511) = (v502, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																						v513 = (((v326 as u64)) as *const u32).read_unaligned();
																						v514 = (((v328 as u64)) as *const u32).read_unaligned();
																						v520 = v513.wrapping_add(v242.wrapping_mul(v514).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v510).wrapping_mul(128u32));
																						v521 = (cx.fp as u64).wrapping_add(38400);
																						i45509137f8ae0802(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v496, a0, v242, v510, v64, v520);
																						core::ptr::copy((v420 as u64) as *const u8, (v521 as u64) as *mut u8, 88);
																						core::ptr::copy((v521 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
																						i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v422, 4294967295u32, v424);
																						iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v424);
																						core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
																						core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
																						v529 = (cx.fp as u64).wrapping_add(36352);
																						core::ptr::copy((v430 as u64) as *const u8, (v529 as u64) as *mut u8, 64);
																						core::ptr::copy((v529 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
																						v532 = (((v434 as u64)) as *const u32).read_unaligned();
																						if ((v532 == 0u32)) {
																							v557 = 0u64;
																							break 'b146;
																						} else {
																							v550 = (cx.fp as u64).wrapping_add(44592);
																							v551 = (((v550 as u64)) as *const u64).read_unaligned();
																							v552 = (cx.fp as u64).wrapping_add(44600);
																							v553 = (((v552 as u64)) as *const u64).read_unaligned();
																							v555 = 8u64.wrapping_mul(v551.wrapping_add(v553));
																							v557 = v555;
																							break 'b146;
																						}
																					}
																					v559 = v511.wrapping_add(v557.wrapping_add(128u64));
																					if v497 {
																						v561 = v510.wrapping_add(1u32);
																						if v497 {
																							v564 = (((v542 as u64)) as *const u32).read_unaligned();
																							if ((v561 < v564)) {
																								(v510, v511) = (v561, v559);
																								continue 'l139;
																							} else {
																								v535 = v559;
																								break 'b136;
																							}
																						} else {
																							v535 = v559;
																							break 'b136;
																						}
																					} else {
																						v535 = v559;
																						break 'b136;
																					}
																				}
																			} else {
																				v535 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v535 = 0u64;
																			break 'b136;
																		}
																	}
																	v537 = lt64(splat64(v535 as u64), v467);
																	v538 = and_r(v496, v537);
																	v539 = bsl_w(v538, splat64(v535 as u64), v467);
																	v540 = bsl_r(v538, splat(v466 as u32), v468);
																	(v505, v506) = (v539, v540);
																	break 'b133;
																} else {
																	(v505, v506) = (v467, v468);
																	break 'b133;
																}
															}
															v507 = bic_r(v465, v244);
															v508 = any(&v507);
															if v508 {
																v570 = v466.wrapping_add(1u32);
																if v508 {
																	if ((v570 < 3u32)) {
																		(v465, v466, v467, v468) = (v507, v570, v505, v506);
																		continue 'l112;
																	} else {
																		v471 = v506;
																		break 'b113;
																	}
																} else {
																	v471 = v506;
																	break 'b113;
																}
															} else {
																v471 = v506;
																break 'b113;
															}
														}
													} else {
														v471 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v472 = bic_r(v241, v244);
												v473 = any(&v472);
												if v473 {
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v579 = (((v326 as u64)) as *const u32).read_unaligned();
													v580 = (((v328 as u64)) as *const u32).read_unaligned();
													v590 = (((v52.wrapping_add(((v579.wrapping_add(v242.wrapping_mul(v580).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v591 = (v590 != 0u32);
													v592 = clt_r(v471, splat(3u32 as u32));
													v593 = ceq_r(v471, splat(1u32 as u32));
													v599 = and_r(v592, ceq_r(and_r(and_r(v593, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 })), splat(if v591 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v600 = and_r(v472, v599);
													v601 = any(&v600);
													if v601 {
														'b126: {
															v604 = (cx.fp as u64).wrapping_add(35840);
															v607 = add64(splat64(v395 as u64), mul64(cat_w(v471, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v608 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
															v610 = (((v326 as u64)) as *const u32).read_unaligned();
															v611 = (((v328 as u64)) as *const u32).read_unaligned();
															v618 = (words2(add_r(splat(v610 as u32), mul_r(add_r(splat(v242.wrapping_mul(v611).wrapping_add(0u32).wrapping_mul(6u32) as u32), v608), splat(128u32 as u32))))[first(&v600) & 7] as u32);
															ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v600, v52, v618);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
															i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v340, 4294967295u32, v342);
															iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v342);
															core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
															core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v628 = (cx.fp as u64).wrapping_add(37888);
															core::ptr::copy((v352 as u64) as *const u8, (v628 as u64) as *mut u8, 64);
															core::ptr::copy((v628 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v631 = (cx.fp as u64).wrapping_add(39936);
															v632 = v593;
															v633 = bic_r(v600, v632);
															v634 = any(&v633);
															if v634 {
																v637 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v633, v471), 4);
																v638 = add_r(v637, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																v640 = (((v326 as u64)) as *const u32).read_unaligned();
																v641 = (((v328 as u64)) as *const u32).read_unaligned();
																v648 = (words2(add_r(splat(v640 as u32), mul_r(add_r(splat(v242.wrapping_mul(v641).wrapping_add(0u32).wrapping_mul(6u32) as u32), v638), splat(128u32 as u32))))[first(&v633) & 7] as u32);
																ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v633, v52, v648);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
																i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v340, 4294967295u32, v342);
																iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v342);
																core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
																core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
																v658 = (cx.fp as u64).wrapping_add(41984);
																core::ptr::copy((v352 as u64) as *const u8, (v658 as u64) as *mut u8, 64);
																v660 = bsl_w(v633, splat64(v658 as u64), splat64(v604 as u64));
																v663 = v660;
																break 'b126;
															} else {
																v663 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v663); core::ptr::copy(f[first(&v600) & 7] as *const u8, (v631 as u64) as *mut u8, 64); }
														v666 = (words2(cne_r(v471, splat(1u32 as u32)))[first(&v600) & 7] != 0);
														v667 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v604, v631, v666);
														v668 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v323, v323, false);
														if ((v667 < v668)) {
															core::ptr::copy((v604 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
															core::ptr::copy((v631 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															v674 = (words2(bsl_r(v633, splat(18u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v675 = bsl_r(v600, splat(v674 as u32), splat(0u32 as u32));
															v677 = ceq_r(v471, splat(0u32 as u32));
															v678 = bic_r(v600, v677);
															v680 = (words2(bsl_r(v678, splat(1u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v681 = bsl_r(v600, splat(v680 as u32), splat(0u32 as u32));
															v682 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															v683 = bsl_r(v600, v682, splat(0u32 as u32));
															v684 = ld_u32(base_on(&v633, 0u64.wrapping_add((v395 as u64))), ix_on(v633, v471), 4);
															v687 = (words2(bsl_r(v633, add_r(v684, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v688 = bsl_r(v600, splat(v687 as u32), splat(0u32 as u32));
															(v440, v441, v442, v443, v444) = (v472, v675, v681, v683, v688);
															break 'b59;
														} else {
															(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v445 = any(&v440);
								if v445 {
									(((a1.wrapping_add(((v248.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v441)[last(&v440)] as u32));
									(((a1.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v442)[last(&v440)] as u32));
									v699 = v248.wrapping_add(8u32);
									v700 = (words2(v443)[first(&v440) & 7] as u32);
									v701 = i59760d2ea3be8be1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v440, a1, v51, v699, v357, 0u32, v242, v700, 0u32, a2);
									v703 = ceq_r(v701, R([vdupq_n_u32(0); 2]));
									v704 = and_r(v440, v703);
									v705 = orr_r(v244, v704);
									v706 = bic_r(v440, v705);
									v707 = any(&v706);
									if v707 {
										'b100: {
											v710 = cne_r(v441, splat(0u32 as u32));
											v711 = v710;
											v712 = and_r(v706, v711);
											v713 = any(&v712);
											if v713 {
												v716 = v248.wrapping_add(72u32);
												v717 = (words2(v444)[first(&v712) & 7] as u32);
												v718 = i59760d2ea3be8be1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v712, a1, v51, v716, v359, 0u32, v242, v717, 0u32, a2);
												v720 = bsl_r(v712, ceq_r(v718, R([vdupq_n_u32(0); 2])), v710);
												v723 = v720;
												break 'b100;
											} else {
												v723 = v710;
												break 'b100;
											}
										}
										v724 = v723;
										v725 = and_r(v706, v724);
										v726 = orr_r(v705, v725);
										(v257, v258, v259, v260) = (v726, v243, v378, v379);
										break 'b49;
									} else {
										(v257, v258, v259, v260) = (v705, v243, v378, v379);
										break 'b49;
									}
								} else {
									(v257, v258, v259, v260) = (v244, v243, v378, v379);
									break 'b49;
								}
							} else {
								(v257, v258, v259, v260) = (v244, v243, v245, v246);
								break 'b49;
							}
						}
					}
					v261 = bic_r(v241, v257);
					v262 = any(&v261);
					if v262 {
						v728 = v242.wrapping_add(1u32);
						if v262 {
							if ((v728 < v60)) {
								(v241, v242, v243, v244, v245, v246) = (v261, v728, v258, v257, v259, v260);
								continue 'l18;
							} else {
								v251 = v257;
								break 'b19;
							}
						} else {
							v251 = v257;
							break 'b19;
						}
					} else {
						v251 = v257;
						break 'b19;
					}
				}
			} else {
				v251 = v18;
				break 'b19;
			}
		}
		v252 = bic_r(v9, v251);
		v253 = any(&v252);
		if v253 {
			if v253 {
				if v74 {
					(v738, v739, v740) = (v252, 0u32, v251);
					'l62: loop {
						'b86: {
							v742 = v151.wrapping_add(v739.wrapping_mul(200u32));
							v743 = v742.wrapping_add(8u32);
							v744 = (cx.fp as u64).wrapping_add(44544);
							if any(&v738) { core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104); }
							v746 = (cx.fp as u64).wrapping_add(44592);
							v747 = (((base_on(&v738, (v746 as u64)) as u64)) as *const u32).read_unaligned();
							v748 = 2u32.wrapping_mul(v739);
							v751 = v747.wrapping_add(v748.wrapping_add(0u32).wrapping_mul(128u32));
							v752 = (cx.fp as u64).wrapping_add(47104);
							ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v751);
							v754 = (cx.fp as u64).wrapping_add(55808);
							if any(&v738) { core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88); }
							v756 = (cx.fp as u64).wrapping_add(52224);
							if any(&v738) { core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88); }
							v758 = (cx.fp as u64).wrapping_add(55040);
							i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
							v760 = (cx.fp as u64).wrapping_add(62976);
							iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
							v762 = (cx.fp as u64).wrapping_add(79872);
							if any(&v738) { core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64); }
							v764 = (cx.fp as u64).wrapping_add(65024);
							if any(&v738) { core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64); }
							v766 = (cx.fp as u64).wrapping_add(45056);
							if any(&v738) { core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64); }
							v768 = (cx.fp as u64).wrapping_add(50176);
							if any(&v738) { core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64); }
							v770 = (cx.fp as u64).wrapping_add(13568);
							if any(&v738) { core::ptr::copy((v768 as u64) as *const u8, (v770 as u64) as *mut u8, 64); }
							v772 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v743, v770, 1u32, v739, 0u32, 0u32, a2);
							if ((!v772)) {
								v779 = orr_r(v740, v738);
								v783 = v779;
								break 'b86;
							} else {
								v781 = any(&v738);
								if v781 {
									v787 = v742.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
									v789 = (((v746 as u64)) as *const u32).read_unaligned();
									ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v789.wrapping_add(v748.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
									core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
									i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
									iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
									core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
									core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
									core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
									core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
									v802 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v768 as u64) as *const u8, (v802 as u64) as *mut u8, 64);
									v804 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v787, v802, 1u32, v739, 1u32, 0u32, a2);
									if ((!v804)) {
										v808 = orr_r(v740, v738);
										v783 = v808;
										break 'b86;
									} else {
										if v781 {
											v811 = v742.wrapping_add(136u32);
											v813 = v60.wrapping_add(v66).wrapping_add(v739);
											core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
											v815 = (cx.fp as u64).wrapping_add(44584);
											v816 = (((v815 as u64)) as *const u32).read_unaligned();
											v817 = (cx.fp as u64).wrapping_add(44640);
											v818 = (((v817 as u64)) as *const u32).read_unaligned();
											ib88dbf8fec22ad0f(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v816.wrapping_add(v813.wrapping_mul(v818).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
											core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
											i9bf8cf585cea0bf2(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
											iecbed8d90ec5d1cb(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
											core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
											core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
											core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
											core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
											v834 = (cx.fp as u64).wrapping_add(17664);
											core::ptr::copy((v768 as u64) as *const u8, (v834 as u64) as *mut u8, 64);
											v836 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v811, v834, 0u32, v813, 0u32, 0u32, a2);
											if ((!v836)) {
												v840 = orr_r(v740, v738);
												v783 = v840;
												break 'b86;
											} else {
												v783 = v740;
												break 'b86;
											}
										} else {
											v783 = v740;
											break 'b86;
										}
									}
								} else {
									v783 = v740;
									break 'b86;
								}
							}
						}
						v784 = bic_r(v738, v783);
						v785 = any(&v784);
						if v785 {
							v843 = v739.wrapping_add(1u32);
							if v785 {
								if ((v843 < v56)) {
									(v738, v739, v740) = (v784, v843, v783);
									continue 'l62;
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
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_parts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie47ebfff704e7c4d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((cx.fp as u64).wrapping_add(13568), 24);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			ia9b5a14a1a53ab54(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			ic4f563258536c538(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v18, a4);
			v29 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v37 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v43 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v44 = fla((cx.fp as u64).wrapping_add(14336), 48);
	zrob((cx.fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ifbbda4214fd16496(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v33);
	{ let i = words2(iota(0)); stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14344), 48);
	v49 = ifb68f361d47c441b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v35);
	v50 = ifb68f361d47c441b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v33);
	{ let i = words2(iota(0)); stj_u64(v1, sub64(v49, v50), |j| (((cx.fp as u64).wrapping_add(14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(14352), 48);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(14360), 48);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v41, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v60 = fla((cx.fp as u64).wrapping_add(14368), 48);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v37, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(14376), 48);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<2, 4>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v74 = ld_u64(((cx.fp as u64).wrapping_add(14336).wrapping_add((v72 as u64))) as *const u8, iota(0), 48);
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = id8e2f51787260abc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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
}

