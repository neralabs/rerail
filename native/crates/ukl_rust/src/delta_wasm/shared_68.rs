//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_part_sizes`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie58fa68aa998c395(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>, a8: u64, a9: u64, a10: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v53: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v54: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v101: bool;
	let mut v186: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v219: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v221 = fla((fp as u64).wrapping_add(0), 4);
		v222 = (fp as u64).wrapping_add(0);
		v223 = a8.wrapping_sub(v222);
		v224 = add64(v221, splat64(v223 as u64));
		v225 = fla((fp as u64).wrapping_add(0), 4);
		v226 = (fp as u64).wrapping_add(0);
		v227 = a9.wrapping_sub(v226);
		v228 = add64(v225, splat64(v227 as u64));
		v229 = fla((fp as u64).wrapping_add(0), 4);
		v230 = (fp as u64).wrapping_add(0);
		v231 = a10.wrapping_sub(v230);
		v232 = add64(v229, splat64(v231 as u64));
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(9728), 376);
		v30 = fla((fp as u64).wrapping_add(21760), 376);
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			idc7de34ca0933c76(cx, fp.wrapping_add(36352), v3, a0, a2, a3);
			v38 = fla((fp as u64).wrapping_add(55808), 376);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(55808), &v3, 376);
			break 'b3;
		} else {
			id4245475120c9d77(cx, fp.wrapping_add(36352), v3, v31, a2, a3);
			v42 = fla((fp as u64).wrapping_add(55808), 376);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(55808), &v3, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21760), &v3, 376);
	v46 = i299de39ca2e47a90(cx, fp.wrapping_add(36352), v3, v29);
	(v48, v49, v50) = (v3, v46, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v51 = any(&v48);
			if v51 {
				v57 = cne_r(v49, splat(4294967295u32 as u32));
				v58 = and_r(v48, v57);
				v59 = any(&v58);
				if v59 {
					'b16: {
						v62 = i80b0e6e74c8360d3(cx, fp.wrapping_add(36352), v58, a0, a1, splat(a4 as u32), a5, v49);
						v64 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
						v65 = and_r(v58, v64);
						v66 = bic_r(v58, v65);
						v67 = any(&v66);
						if v67 {
							'b20: {
								v70 = add64(a0, splat64(180u64 as u64));
								v71 = lda_u32(v70, v66);
								v72 = idd9f8fe4a68cb271(cx, fp.wrapping_add(44032), v66, a0, v71, v49, splat(2u32 as u32));
								v73 = lda_u32(v70, v66);
								v74 = idd9f8fe4a68cb271(cx, fp.wrapping_add(44032), v66, a0, v73, v49, splat(3u32 as u32));
								v75 = lda_u32(v70, v66);
								v76 = idd9f8fe4a68cb271(cx, fp.wrapping_add(36352), v66, a0, v75, v49, splat(4u32 as u32));
								v77 = lda_u32(v70, v66);
								v78 = idd9f8fe4a68cb271(cx, fp.wrapping_add(36352), v66, a0, v77, v49, splat(5u32 as u32));
								v79 = ib2d3cdedef2b17f3(cx, fp.wrapping_add(36352), v66, a0, a2, a3, v72, v74);
								v81 = bsl_r(v66, add_r(v50, splat(1u32 as u32)), v50);
								v83 = lda_u32(add64(a1, splat64(432u64 as u64)), v66);
								v86 = eq64(v76, cat_w(v83, R([vdupq_n_u32(0); 2])));
								v87 = and_r(v66, v86);
								v88 = bic_r(v66, v86);
								v89 = any(&v87);
								if v89 {
									'b25: {
										v94 = i99f6aa3642f2074f(cx, fp.wrapping_add(36352), v87, a1, a6, a7, v72);
										v96 = ceq_r(v94, splat(4294967295u32 as u32));
										v97 = bic_r(v87, v96);
										v98 = any(&v97);
										if v98 {
											v106 = lda_u32(add64(a1, cat_w(add_r(v94, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v97);
											v107 = bsl_r(v97, v106, splat(0u32 as u32));
											v110 = v107;
											break 'b25;
										} else {
											v110 = splat(0u32 as u32);
											break 'b25;
										}
									}
									v111 = add_r(v110, splat(1u32 as u32));
									v112 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
									{ let v = add_r(v112, v111); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v115 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
									{ let v = add_r(v115, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v118 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
									{ let v = add_r(v118, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v101 = any(&v88);
							if v101 {
								'b33: {
									v123 = lda_u32(add64(a1, splat64(428u64 as u64)), v88);
									v126 = eq64(v76, cat_w(v123, R([vdupq_n_u32(0); 2])));
									v127 = and_r(v88, v126);
									v128 = bic_r(v88, v126);
									v129 = any(&v127);
									if v129 {
										'b34: {
											v133 = ceq_r(v79, splat(0u32 as u32));
											v134 = bic_r(v127, v133);
											v137 = i594647e95162f7dc(cx, fp.wrapping_add(36352), v127, a1, v78, bsl_r(v134, sub_r(v79, splat(1u32 as u32)), splat(0u32 as u32)));
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = bic_r(v127, v139);
											v141 = any(&v140);
											if v141 {
												v146 = i55213dbc902c1123(cx, fp.wrapping_add(36352), v140, a1, v137);
												v147 = bsl_r(v140, v146, v79);
												v150 = v147;
												break 'b34;
											} else {
												v150 = v79;
												break 'b34;
											}
										}
										v152 = cgt_r(v150, v79);
										v153 = bic_r(v127, v152);
										v154 = bsl_r(v153, v79, v150);
										v155 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
										{ let v = add_r(v155, v154); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b33;
									} else {
										break 'b33;
									}
								}
								v144 = any(&v128);
								if v144 {
									v159 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
									{ let v = add_r(v159, v79); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v163 = lda_u32(add64(a1, splat64(424u64 as u64)), v128);
									v166 = ne64(v76, cat_w(v163, R([vdupq_n_u32(0); 2])));
									v167 = and_r(v128, v166);
									v168 = any(&v167);
									if v168 {
										v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
										{ let v = add_r(v171, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v167, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v174 = i667364f0b6790664(cx, fp.wrapping_add(36352), v167, a1, v78, v79);
										v176 = ceq_r(v174, splat(4294967295u32 as u32));
										v177 = and_r(v167, v176);
										v178 = any(&v177);
										if v178 {
											v181 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
											{ let v = add_r(v181, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v177, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v92 = v81;
											break 'b16;
										} else {
											v92 = v81;
											break 'b16;
										}
									} else {
										v92 = v81;
										break 'b16;
									}
								} else {
									v92 = v81;
									break 'b16;
								}
							} else {
								v92 = v81;
								break 'b16;
							}
						} else {
							v92 = v50;
							break 'b16;
						}
					}
					if v59 {
						v186 = i299de39ca2e47a90(cx, fp.wrapping_add(36352), v58, v29);
						(v48, v49, v50) = (v58, v186, v92);
						continue 'l4;
					} else {
						v53 = v92;
						break 'b9;
					}
				} else {
					v53 = v50;
					break 'b9;
				}
			} else {
				v53 = v50;
				break 'b9;
			}
		}
		'b17: {
			v54 = (a4 == 2u32);
			if v54 {
				v192 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v193 = cne_r(v192, splat(0u32 as u32));
				v196 = v193;
				break 'b17;
			} else {
				v196 = splat(if v54 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b28: {
			v197 = v196;
			v198 = and_r(v3, v197);
			v199 = any(&v198);
			if v199 {
				v202 = bsl_r(v198, add_r(v53, splat(1u32 as u32)), v53);
				v206 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v198);
				v207 = R(core::array::from_fn(|r| vpopcntq_u32(v206.0[r])));
				v208 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = add_r(v208, v207); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v211 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = add_r(v211, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v214 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = add_r(v214, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v219 = v202;
				break 'b28;
			} else {
				v219 = v53;
				break 'b28;
			}
		}
		return v219;
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5a03f3672474480(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib73df97b95bae13c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5b0165aa7c711e0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic884063017d9300e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `room_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5d7c7fd2ccb4d4c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i243d8b46747b711b(cx, fp.wrapping_add(3584), v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = add_r(v55, v54); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
						continue 'l3;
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

/// `span_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5faa597d617a641(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v29);
	v31 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v0, a3);
	return ;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie63d2179e5a72b08(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i67101e42af2b09f6(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie64a486f4a858539(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie64f519a97fa5d83(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					i7f2369e7e182d623(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `layer_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie66f2434bb413f5e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = ib0cdc86cb028c362(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie69541f4abeec66a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5395041dad793311(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie6b8fd021a4a4d96(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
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
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v247: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v208: R<2>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v280: u32;
	let mut v281: u32;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v304: bool;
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
	let mut v205: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v308: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u64;
	let mut v367: i64;
	let mut v369: i64;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v229: u32;
	let mut v377: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v721: R<2>;
	let mut v722: u32;
	let mut v723: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v312: u32;
	let mut v380: R<4>;
	let mut v384: bool;
	let mut v433: bool;
	let mut v711: u32;
	let mut v725: u32;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u32;
	let mut v734: u32;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: bool;
	let mut v221: u32;
	let mut v313: bool;
	let mut v387: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v760: bool;
	let mut v316: R<2>;
	let mut v443: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u64;
	let mut v441: u64;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: u32;
	let mut v768: u32;
	let mut v779: u64;
	let mut v781: bool;
	let mut v444: u64;
	let mut v445: bool;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v818: u32;
	let mut v785: R<2>;
	let mut v447: bool;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v788: u32;
	let mut v790: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v795: u32;
	let mut v809: u64;
	let mut v811: bool;
	let mut v815: R<2>;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v566: u32;
	let mut v567: u32;
	let mut v577: u32;
	let mut v578: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v591: u64;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v605: u32;
	let mut v613: u64;
	let mut v616: u64;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v633: u32;
	let mut v641: u64;
	let mut v643: R<4>;
	let mut v646: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v649: bool;
	let mut v650: u64;
	let mut v651: u64;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: u32;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v529: u64;
	let mut v530: u32;
	let mut v522: u64;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v557: u32;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u64;
	let mut v515: u64;
	let mut v519: u32;
	let mut v544: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u64;
	let mut v542: u64;
	let mut v546: u64;
	let mut v548: u32;
	let mut v551: u32;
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
						v87 = (fp as u64).wrapping_add(12800);
						i765e24c1809becdb(cx, fp.wrapping_add(57856), v9, v51, v76, v86);
						v89 = (fp as u64).wrapping_add(62976);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i89676ecf9b95d104(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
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
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v9, v52, v188);
								v191 = (fp as u64).wrapping_add(76800);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (fp as u64).wrapping_add(60416);
								i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32);
								v195 = (fp as u64).wrapping_add(88576);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 248);
								v197 = (fp as u64).wrapping_add(58368);
								i800de2b5a2f01182(cx, fp.wrapping_add(73216), v9, v193);
								v199 = (fp as u64).wrapping_add(86016);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = ifc9822d15c6ae845(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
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
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(13824);
								v262 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v264 = (fp as u64).wrapping_add(57896);
								v265 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v266 = (fp as u64).wrapping_add(57952);
								v267 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v273 = v265.wrapping_add(v238.wrapping_mul(v267).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v274 = (fp as u64).wrapping_add(17920);
								ia82ab92d1af07ddf(cx, fp.wrapping_add(57856), v237, v52, v273);
								v276 = (fp as u64).wrapping_add(61440);
								if any(&v237) { core::ptr::copy((v276 as u64) as *const u8, (v274 as u64) as *mut u8, 88); }
								v278 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v280 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (((base_on(&v237, (v52.wrapping_add(((v280.wrapping_add(v278.wrapping_mul(v281).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v292 = (fp as u64).wrapping_add(15872);
								ied08b49ee4a5ad87(cx, fp.wrapping_add(57856), v237, v274, v291);
								v294 = (fp as u64).wrapping_add(81408);
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								if any(&v237) { core::ptr::copy((v292 as u64) as *const u8, (v261 as u64) as *mut u8, 64); }
								v298 = (((base_on(&v237, (v292.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v299 = bsl_r(v237, splat(v298 as u32), v239);
								v300 = v244.wrapping_add(8u32);
								v301 = v298;
								v302 = (v301 == 5u32);
								if v302 {
									v308 = 2u32;
									break 'b46;
								} else {
									v308 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v302 {
									v312 = v260;
									break 'b67;
								} else {
									v312 = 0u32;
									break 'b67;
								}
							}
							v313 = ifc9822d15c6ae845(cx, fp.wrapping_add(57856), v237, a1, v51, v300, v261, v308, v238, v312, 0u32, a2);
							if ((!v313)) {
								v316 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v316, v299, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v299, v241, v242);
								break 'b49;
							}
						} else {
							v304 = any(&v237);
							if v304 {
								'b59: {
									v319 = (fp as u64).wrapping_add(13568);
									v320 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(57896);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(57952);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v238.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(68352);
									ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v237, v52, v331);
									v334 = (fp as u64).wrapping_add(76800);
									core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
									v336 = (fp as u64).wrapping_add(60416);
									i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v237, v332, 4294967295u32);
									v338 = (fp as u64).wrapping_add(88576);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
									v340 = (fp as u64).wrapping_add(58368);
									i800de2b5a2f01182(cx, fp.wrapping_add(73216), v237, v336);
									v342 = (fp as u64).wrapping_add(86016);
									core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v344 = (fp as u64).wrapping_add(71168);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v344 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									core::ptr::copy((v346 as u64) as *const u8, (v319 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v319 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v319 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v354 = (((v322 as u64)) as *const u32).read_unaligned();
									v355 = (((v324 as u64)) as *const u32).read_unaligned();
									v361 = v354.wrapping_add(v238.wrapping_mul(v355).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v362 = (fp as u64).wrapping_add(25600);
									ia82ab92d1af07ddf(cx, fp.wrapping_add(57856), v237, v52, v361);
									v364 = (fp as u64).wrapping_add(61440);
									core::ptr::copy((v364 as u64) as *const u8, (v362 as u64) as *mut u8, 88);
									v367 = (((v362.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v369 = (((v362.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v370 = bsl_w(v237, splat64(v367 as u64), v241);
									v371 = bsl_w(v237, splat64(v369 as u64), v242);
									v372 = ifaedb28c53bb84c0(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v377 = (words2(ge64s(v371, v370))[first(&v237) & 7] != 0);
										if v377 {
											v380 = v371;
											v384 = (words2(ge64(sub64(v380, v370), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v384 {
												'b91: {
													v387 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v387 as u64) as *mut u8, 0, 12);
													(((v387 as u64)) as *mut u32).write_unaligned(1u32);
													v390 = (fp as u64).wrapping_add(29188);
													(((v390 as u64)) as *mut u32).write_unaligned(3u32);
													v392 = (fp as u64).wrapping_add(29192);
													(((v392 as u64)) as *mut u32).write_unaligned(4u32);
													v394 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v394 as u64) as *mut u8, 0, 12);
													(((v394 as u64)) as *mut u32).write_unaligned(3u32);
													v397 = (fp as u64).wrapping_add(29700);
													(((v397 as u64)) as *mut u32).write_unaligned(4u32);
													v399 = (fp as u64).wrapping_add(29704);
													(((v399 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v402 = (((v322 as u64)) as *const u32).read_unaligned();
													v403 = (((v324 as u64)) as *const u32).read_unaligned();
													v409 = v402.wrapping_add(v238.wrapping_mul(v403).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v410 = (fp as u64).wrapping_add(40448);
													ia93472deb968f3fe(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v409);
													v412 = (fp as u64).wrapping_add(80896);
													core::ptr::copy((v412 as u64) as *const u8, (v410 as u64) as *mut u8, 88);
													v414 = (fp as u64).wrapping_add(32512);
													i10c4e557960d1cc2(cx, fp.wrapping_add(57856), v237, v410, 4294967295u32);
													v416 = (fp as u64).wrapping_add(73216);
													core::ptr::copy((v416 as u64) as *const u8, (v414 as u64) as *mut u8, 248);
													v418 = (fp as u64).wrapping_add(30464);
													i800de2b5a2f01182(cx, fp.wrapping_add(57856), v237, v414);
													v420 = (fp as u64).wrapping_add(70656);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 64);
													v422 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
													v424 = (((v422 as u64)) as *const u32).read_unaligned();
													if ((v424 == 0u32)) {
														v443 = 0u64;
														break 'b91;
													} else {
														v436 = (fp as u64).wrapping_add(57904);
														v437 = (((v436 as u64)) as *const u64).read_unaligned();
														v438 = (fp as u64).wrapping_add(57912);
														v439 = (((v438 as u64)) as *const u64).read_unaligned();
														v441 = 8u64.wrapping_mul(v437.wrapping_add(v439));
														v443 = v441;
														break 'b91;
													}
												}
												'b105: {
													v444 = v443.wrapping_add(128u64);
													v445 = (v372 != 0u32);
													if v445 {
														v447 = ib5dc97a59a4cceb3(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v448 = bsl_r(v237, splat(if v447 { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
														v451 = v448;
														break 'b105;
													} else {
														v451 = splat(if v445 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v304 {
														(v453, v454, v455, v456) = (v237, 0u32, splat64(v444 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v457 = (v454 > 0u32);
																if v457 {
																	v466 = bsl_r(v453, splat(if ((v372 == 0u32)) { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b118;
																} else {
																	v469 = splat(if v457 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v470 = v469;
																v471 = bic_r(v453, v470);
																v472 = (v454 == 1u32);
																if v472 {
																	v475 = bsl_r(v471, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 }), splat(if v472 { u32::MAX } else { 0 }));
																	v478 = v475;
																	break 'b125;
																} else {
																	v478 = splat(if v472 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v481 = orr_r(v469, and_r(v478, v451));
																v482 = and_r(v453, v481);
																v483 = bic_r(v453, v482);
																v484 = bic_r(v483, v240);
																v485 = any(&v484);
																if v485 {
																	'b136: {
																		v488 = ((v454 as u64)).wrapping_mul(4u64);
																		v490 = (((v387.wrapping_add(v488) as u64)) as *const u32).read_unaligned();
																		if v485 {
																			v529 = v394.wrapping_add(v488);
																			v530 = (((v529 as u64)) as *const u32).read_unaligned();
																			if ((v490 < v530)) {
																				(v498, v499) = (v490, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v238.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(54272);
																						ia93472deb968f3fe(cx, fp.wrapping_add(57856), v484, a0, v238, v498, v64, v508);
																						core::ptr::copy((v412 as u64) as *const u8, (v509 as u64) as *mut u8, 88);
																						v512 = (fp as u64).wrapping_add(46336);
																						i10c4e557960d1cc2(cx, fp.wrapping_add(57856), v484, v509, 4294967295u32);
																						core::ptr::copy((v416 as u64) as *const u8, (v512 as u64) as *mut u8, 248);
																						v515 = (fp as u64).wrapping_add(44288);
																						i800de2b5a2f01182(cx, fp.wrapping_add(57856), v484, v512);
																						core::ptr::copy((v420 as u64) as *const u8, (v515 as u64) as *mut u8, 64);
																						core::ptr::copy((v515 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
																						v519 = (((v422 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v544 = 0u64;
																							break 'b146;
																						} else {
																							v537 = (fp as u64).wrapping_add(57904);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v539 = (fp as u64).wrapping_add(57912);
																							v540 = (((v539 as u64)) as *const u64).read_unaligned();
																							v542 = 8u64.wrapping_mul(v538.wrapping_add(v540));
																							v544 = v542;
																							break 'b146;
																						}
																					}
																					v546 = v499.wrapping_add(v544.wrapping_add(128u64));
																					if v485 {
																						v548 = v498.wrapping_add(1u32);
																						if v485 {
																							v551 = (((v529 as u64)) as *const u32).read_unaligned();
																							if ((v548 < v551)) {
																								(v498, v499) = (v548, v546);
																								continue 'l139;
																							} else {
																								v522 = v546;
																								break 'b136;
																							}
																						} else {
																							v522 = v546;
																							break 'b136;
																						}
																					} else {
																						v522 = v546;
																						break 'b136;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b136;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v455);
																	v525 = and_r(v484, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v455);
																	v527 = bsl_r(v525, splat(v454 as u32), v456);
																	(v493, v494) = (v526, v527);
																	break 'b133;
																} else {
																	(v493, v494) = (v455, v456);
																	break 'b133;
																}
															}
															v495 = bic_r(v453, v240);
															v496 = any(&v495);
															if v496 {
																v557 = v454.wrapping_add(1u32);
																if v496 {
																	if ((v557 < 3u32)) {
																		(v453, v454, v455, v456) = (v495, v557, v493, v494);
																		continue 'l112;
																	} else {
																		v459 = v494;
																		break 'b113;
																	}
																} else {
																	v459 = v494;
																	break 'b113;
																}
															} else {
																v459 = v494;
																break 'b113;
															}
														}
													} else {
														v459 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v460 = bic_r(v237, v240);
												v461 = any(&v460);
												if v461 {
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v566 = (((v322 as u64)) as *const u32).read_unaligned();
													v567 = (((v324 as u64)) as *const u32).read_unaligned();
													v577 = (((v52.wrapping_add(((v566.wrapping_add(v238.wrapping_mul(v567).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v578 = (v577 != 0u32);
													v579 = clt_r(v459, splat(3u32 as u32));
													v580 = ceq_r(v459, splat(1u32 as u32));
													v586 = and_r(v579, ceq_r(and_r(and_r(v580, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 })), splat(if v578 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v587 = and_r(v460, v586);
													v588 = any(&v587);
													if v588 {
														'b126: {
															v591 = (fp as u64).wrapping_add(43776);
															v594 = add64(splat64(v387 as u64), mul64(cat_w(v459, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v595 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v587, v459), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v597 = (((v322 as u64)) as *const u32).read_unaligned();
															v598 = (((v324 as u64)) as *const u32).read_unaligned();
															v605 = (words2(add_r(splat(v597 as u32), mul_r(add_r(splat(v238.wrapping_mul(v598).wrapping_add(0u32).wrapping_mul(6u32) as u32), v595), splat(128u32 as u32))))[first(&v587) & 7] as u32);
															ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v587, v52, v605);
															core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
															i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v587, v332, 4294967295u32);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
															i800de2b5a2f01182(cx, fp.wrapping_add(73216), v587, v336);
															core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v344 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															core::ptr::copy((v613 as u64) as *const u8, (v591 as u64) as *mut u8, 64);
															v616 = (fp as u64).wrapping_add(47872);
															v617 = v580;
															v618 = bic_r(v587, v617);
															v619 = any(&v618);
															if v619 {
																v622 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v618, v459), 4);
																v623 = add_r(v622, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																v633 = (words2(add_r(splat(v625 as u32), mul_r(add_r(splat(v238.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32) as u32), v623), splat(128u32 as u32))))[first(&v618) & 7] as u32);
																ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v618, v52, v633);
																core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
																i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v618, v332, 4294967295u32);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
																i800de2b5a2f01182(cx, fp.wrapping_add(73216), v618, v336);
																core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																v641 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v344 as u64) as *const u8, (v641 as u64) as *mut u8, 64);
																v643 = bsl_w(v618, splat64(v641 as u64), splat64(v591 as u64));
																v646 = v643;
																break 'b126;
															} else {
																v646 = splat64(v591 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v646); core::ptr::copy(f[first(&v587) & 7] as *const u8, (v616 as u64) as *mut u8, 64); }
														v649 = (words2(cne_r(v459, splat(1u32 as u32)))[first(&v587) & 7] != 0);
														v650 = i64e7adf599bf1d7a(cx, fp.wrapping_add(57856), v587, v591, v616, v649);
														v651 = i64e7adf599bf1d7a(cx, fp.wrapping_add(57856), v587, v319, v319, false);
														if ((v650 < v651)) {
															core::ptr::copy((v591 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v616 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v657 = (words2(bsl_r(v618, splat(18u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v658 = bsl_r(v587, splat(v657 as u32), splat(0u32 as u32));
															v660 = ceq_r(v459, splat(0u32 as u32));
															v661 = bic_r(v587, v660);
															v663 = (words2(bsl_r(v661, splat(1u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v664 = bsl_r(v587, splat(v663 as u32), splat(0u32 as u32));
															v665 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v587, v459), 4);
															v666 = bsl_r(v587, v665, splat(0u32 as u32));
															v667 = ld_u32(base_on(&v618, 0u64.wrapping_add((v387 as u64))), ix_on(v618, v459), 4);
															v670 = (words2(bsl_r(v618, add_r(v667, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v671 = bsl_r(v587, splat(v670 as u32), splat(0u32 as u32));
															(v428, v429, v430, v431, v432) = (v460, v658, v664, v666, v671);
															break 'b59;
														} else {
															(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v433 = any(&v428);
								if v433 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v428)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v428)] as u32));
									v682 = v244.wrapping_add(8u32);
									v683 = (words2(v431)[first(&v428) & 7] as u32);
									v684 = i7b798cd87ae07b9e(cx, fp.wrapping_add(57856), v428, a1, v51, v682, v349, 0u32, v238, v683, 0u32, a2);
									v686 = ceq_r(v684, R([vdupq_n_u32(0); 2]));
									v687 = and_r(v428, v686);
									v688 = orr_r(v240, v687);
									v689 = bic_r(v428, v688);
									v690 = any(&v689);
									if v690 {
										'b100: {
											v693 = cne_r(v429, splat(0u32 as u32));
											v694 = v693;
											v695 = and_r(v689, v694);
											v696 = any(&v695);
											if v696 {
												v699 = v244.wrapping_add(72u32);
												v700 = (words2(v432)[first(&v695) & 7] as u32);
												v701 = i7b798cd87ae07b9e(cx, fp.wrapping_add(57856), v695, a1, v51, v699, v351, 0u32, v238, v700, 0u32, a2);
												v703 = bsl_r(v695, ceq_r(v701, R([vdupq_n_u32(0); 2])), v693);
												v706 = v703;
												break 'b100;
											} else {
												v706 = v693;
												break 'b100;
											}
										}
										v707 = v706;
										v708 = and_r(v689, v707);
										v709 = orr_r(v688, v708);
										(v253, v254, v255, v256) = (v709, v239, v370, v371);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v688, v239, v370, v371);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v370, v371);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v711 = v238.wrapping_add(1u32);
						if v258 {
							if ((v711 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v711, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v721, v722, v723) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v725 = v151.wrapping_add(v722.wrapping_mul(200u32));
							v726 = v725.wrapping_add(8u32);
							v727 = (fp as u64).wrapping_add(57856);
							if any(&v721) { core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104); }
							v729 = (fp as u64).wrapping_add(57904);
							v730 = (((base_on(&v721, (v729 as u64)) as u64)) as *const u32).read_unaligned();
							v731 = 2u32.wrapping_mul(v722);
							v734 = v730.wrapping_add(v731.wrapping_add(0u32).wrapping_mul(128u32));
							v735 = (fp as u64).wrapping_add(68352);
							ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v721, v52, v734);
							v737 = (fp as u64).wrapping_add(76800);
							if any(&v721) { core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88); }
							v739 = (fp as u64).wrapping_add(60416);
							i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
							v741 = (fp as u64).wrapping_add(88576);
							if any(&v721) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248); }
							v743 = (fp as u64).wrapping_add(58368);
							i800de2b5a2f01182(cx, fp.wrapping_add(73216), v721, v739);
							v745 = (fp as u64).wrapping_add(86016);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(71168);
							if any(&v721) { core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = (fp as u64).wrapping_add(13568);
							if any(&v721) { core::ptr::copy((v747 as u64) as *const u8, (v749 as u64) as *mut u8, 64); }
							v751 = ifc9822d15c6ae845(cx, fp.wrapping_add(57856), v721, a1, v51, v726, v749, 1u32, v722, 0u32, 0u32, a2);
							if ((!v751)) {
								v758 = orr_r(v723, v721);
								v762 = v758;
								break 'b86;
							} else {
								v760 = any(&v721);
								if v760 {
									v766 = v725.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
									v768 = (((v729 as u64)) as *const u32).read_unaligned();
									ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v721, v52, v768.wrapping_add(v731.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
									i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
									i800de2b5a2f01182(cx, fp.wrapping_add(73216), v721, v739);
									core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									v779 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v747 as u64) as *const u8, (v779 as u64) as *mut u8, 64);
									v781 = ifc9822d15c6ae845(cx, fp.wrapping_add(57856), v721, a1, v51, v766, v779, 1u32, v722, 1u32, 0u32, a2);
									if ((!v781)) {
										v785 = orr_r(v723, v721);
										v762 = v785;
										break 'b86;
									} else {
										if v760 {
											v788 = v725.wrapping_add(136u32);
											v790 = v60.wrapping_add(v66).wrapping_add(v722);
											core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
											v792 = (fp as u64).wrapping_add(57896);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											v794 = (fp as u64).wrapping_add(57952);
											v795 = (((v794 as u64)) as *const u32).read_unaligned();
											ia82ab92d1af07ddf(cx, fp.wrapping_add(73216), v721, v52, v793.wrapping_add(v790.wrapping_mul(v795).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
											i10c4e557960d1cc2(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
											i800de2b5a2f01182(cx, fp.wrapping_add(73216), v721, v739);
											core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											v809 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v747 as u64) as *const u8, (v809 as u64) as *mut u8, 64);
											v811 = ifc9822d15c6ae845(cx, fp.wrapping_add(57856), v721, a1, v51, v788, v809, 0u32, v790, 0u32, 0u32, a2);
											if ((!v811)) {
												v815 = orr_r(v723, v721);
												v762 = v815;
												break 'b86;
											} else {
												v762 = v723;
												break 'b86;
											}
										} else {
											v762 = v723;
											break 'b86;
										}
									}
								} else {
									v762 = v723;
									break 'b86;
								}
							}
						}
						v763 = bic_r(v721, v762);
						v764 = any(&v763);
						if v764 {
							v818 = v722.wrapping_add(1u32);
							if v764 {
								if ((v818 < v56)) {
									(v721, v722, v723) = (v763, v818, v762);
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

/// `fx_hi`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie6ecf062b3af6037(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	v0 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v21 = lda_u32_o(add64(v15, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
	v24 = ceq_r(v23, splat(2u32 as u32));
	v25 = v24;
	v26 = and_r(v0, v25);
	v28 = lda_u32(add64(a0, splat64(44u64 as u64)), v26);
	v30 = and_r(v24, ceq_r(v28, splat(1u32 as u32)));
	v31 = v30;
	v32 = and_r(v0, v31);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v32);
	v37 = and_r(v30, cne_r(v34, splat(0u32 as u32)));
	v38 = and_r(v0, v37);
	v39 = bic_r(v0, v37);
	v40 = lda_u64(v14, v38);
	v45 = lda_u32_o(add64(v40, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v38);
	return sub_r(v21, bsl_r(v39, splat(0u32 as u32), v45));
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie709fa1d5c11dd10(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7123bfc6196b6a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

