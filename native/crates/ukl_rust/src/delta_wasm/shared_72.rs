//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_admitted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9233b07fcbd8188(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: i32;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v77: R<4>;
	let mut v80: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v158: R<4>;
	let mut v162: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	'b5: {
		v4 = k;
		v18 = 0i32;
		v19 = (l64(a0)[first(&v4) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(208u64 as u64));
				v31 = lda_u32(v30, v4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib6ef4b873c1521b7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v34, a0, a1, a2);
					v43 = bsl_r(v34, ceq_r(v41, R([vdupq_n_u32(0); 2])), v32);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v32;
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v4, v47);
			v49 = bic_r(v4, v48);
			v50 = any(&v49);
			if v50 {
				'b11: {
					v52 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, a0, a1, a2);
					v53 = lda_u64(a1, v49);
					v55 = lda_u32(add64(v53, splat64(408u64 as u64)), v49);
					v56 = cat_w(v55, R([vdupq_n_u32(0); 2]));
					v57 = lda_u64(a1, v49);
					v59 = lda_u32(add64(v57, splat64(412u64 as u64)), v49);
					v60 = cat_w(v59, R([vdupq_n_u32(0); 2]));
					v61 = fla((cx.fp as u64).wrapping_add(10240), 368);
					v62 = lda_u32(v30, v49);
					v64 = lda_u64(add64(a1, splat64(24u64 as u64)), v49);
					v66 = lda_u64(add64(a1, splat64(40u64 as u64)), v49);
					v67 = fla((cx.fp as u64).wrapping_add(22016), 368);
					v68 = (l64(a0)[first(&v49) & 7] as u64);
					v70 = eq64(a0, splat64(v68 as u64));
					v71 = bic_r(v49, v70);
					v72 = any(&v71);
					if v72 {
						v75 = (words2(v62)[first(&v49) & 7] as u32);
						i95059990c2acfd4a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, a0, v75, 0u32, v64, 1u32, v66);
						v77 = fla((cx.fp as u64).wrapping_add(66560), 368);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v49, 368);
						break 'b11;
					} else {
						v80 = (words2(v62)[first(&v49) & 7] as u32);
						i1ccd86b5f1680346(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v68, v80, 0u32, v64, 1u32, v66);
						v82 = fla((cx.fp as u64).wrapping_add(66560), 368);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v49, 368);
						break 'b11;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v49, 368);
				v86 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v61);
				(v88, v89, v90, v91) = (v49, v86, v48, splat(if true { u32::MAX } else { 0 }));
				'l12: loop {
					'b17: {
						v92 = any(&v88);
						if v92 {
							v100 = cne_r(v89, splat(4294967295u32 as u32));
							v101 = and_r(v88, v100);
							v102 = any(&v101);
							if v102 {
								'b20: {
									v105 = lda_u32(v30, v101);
									v106 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v101, a0, v105, v89);
									v107 = fla((cx.fp as u64).wrapping_add(42240), 80);
									v108 = (l64(a0)[first(&v101) & 7] as u64);
									v110 = eq64(a0, splat64(v108 as u64));
									v111 = bic_r(v101, v110);
									v112 = any(&v111);
									if v112 {
										idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v101, a0, v106);
										v116 = fla((cx.fp as u64).wrapping_add(54272), 80);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v101, 80);
										break 'b20;
									} else {
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v101, v108, v106);
										v120 = fla((cx.fp as u64).wrapping_add(54272), 80);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v101, 80);
										break 'b20;
									}
								}
								'b25: {
									v123 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v101, v107, v89, splat(2u32 as u32));
									v125 = ne64(v123, v52);
									v126 = and_r(v101, v125);
									v127 = bic_r(v101, v126);
									v128 = bic_r(v127, v90);
									v129 = any(&v128);
									if v129 {
										'b26: {
											v131 = lda_u32(v30, v128);
											v132 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, a0, v131, v89);
											v133 = (l64(a0)[first(&v128) & 7] as u64);
											v135 = eq64(a0, splat64(v133 as u64));
											v136 = bic_r(v128, v135);
											v137 = any(&v136);
											if v137 {
												idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, a0, v132);
												v146 = fla((cx.fp as u64).wrapping_add(54272), 80);
												cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v128, 80);
												break 'b26;
											} else {
												i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, v133, v132);
												v150 = fla((cx.fp as u64).wrapping_add(54272), 80);
												cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v128, 80);
												break 'b26;
											}
										}
										'b31: {
											v153 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, v107, v89, splat(3u32 as u32));
											v154 = lda_u32(v30, v128);
											v155 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, a0, v154, v89);
											if v137 {
												idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, a0, v155);
												v158 = fla((cx.fp as u64).wrapping_add(54272), 80);
												cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v128, 80);
												break 'b31;
											} else {
												i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, v133, v155);
												v162 = fla((cx.fp as u64).wrapping_add(54272), 80);
												cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v128, 80);
												break 'b31;
											}
										}
										'b34: {
											v165 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v128, v107, v89, splat(4u32 as u32));
											v166 = eq64(v153, v56);
											v167 = eq64(v153, v60);
											v168 = v167;
											v169 = and_r(v128, v168);
											v170 = bic_r(v128, v168);
											v171 = any(&v169);
											if v171 {
												v173 = i17b6597b001fa28d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v169, a0, a1, v165, a3);
												v174 = and_r(v173, splat(1));
												v177 = v174;
												break 'b34;
											} else {
												v177 = splat(v18 as u32);
												break 'b34;
											}
										}
										'b37: {
											v178 = any(&v170);
											if v178 {
												v180 = i2c4b516d480b8731(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v170, a0, a1, a2, a3, true, v166, v165);
												v182 = bsl_r(v170, and_r(v180, splat(1)), v177);
												v185 = v182;
												break 'b37;
											} else {
												v185 = v177;
												break 'b37;
											}
										}
										v186 = cne_r(v185, R([vdupq_n_u32(0); 2]));
										v187 = i2c4b516d480b8731(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v128, a0, a1, a2, a3, false, v166, v165);
										v189 = orr_r(v187, and_r(v167, v186));
										v192 = and_r(ceq_r(v186, R([vdupq_n_u32(0); 2])), v189);
										v193 = and_r(v128, v192);
										v194 = bsl_r(v193, splat(if false { u32::MAX } else { 0 }), v91);
										v195 = orr_r(v90, v193);
										(v140, v141) = (v195, v194);
										break 'b25;
									} else {
										(v140, v141) = (v90, v91);
										break 'b25;
									}
								}
								v142 = bic_r(v101, v140);
								v143 = any(&v142);
								if v143 {
									v197 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v142, v61);
									v198 = bsl_r(v142, v197, v89);
									(v88, v89, v90, v91) = (v142, v198, v140, v141);
									continue 'l12;
								} else {
									(v94, v95) = (v140, v141);
									break 'b17;
								}
							} else {
								(v94, v95) = (v90, v91);
								break 'b17;
							}
						} else {
							(v94, v95) = (v90, v91);
							break 'b17;
						}
					}
					v96 = bic_r(v49, v94);
					v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v95);
					v39 = v97;
					break 'b5;
				}
			} else {
				v39 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v37 = i19f54c63e8425738(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9310094d0b3e61d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i8616ebe061d5e1c4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9313bcf2dbcd21b(cx: Cx) {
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
	i6cf08587f27d7e6c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9617995d32d98c3(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i8139950946b05316(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie98139255aa24b0c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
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
			v45 = i25019b17afcf3a81(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie995e60dd281a9eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v79: R<2>;
	let mut v83: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b4: {
		v2 = k;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v15 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v17 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v20 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v22);
		v24 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v26 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23, v25);
		v28 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v2);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = bic_r(v2, v39);
		v41 = any(&v40);
		if v41 {
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v44 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v46 = lda_u32(add64(v44, splat64(0u64 as u64)), v40);
			v47 = fla((cx.fp as u64).wrapping_add(25600), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			v49 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v52 = fla((cx.fp as u64).wrapping_add(32512), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v57 = add_r(v51, v56);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v59 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v61 = lda_u32(add64(v59, splat64(4u64 as u64)), v40);
			v62 = mul_r(v57, v61);
			v64 = cgt_r(v46, v62);
			v65 = bic_r(v40, v64);
			v66 = bsl_r(v65, v62, v46);
			v67 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v69 = i466ff9a96d4d96c9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v68);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v71 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v40);
			v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v73, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v81, v82) = (v40, splat(1u32 as u32));
			'l3: loop {
				'b9: {
					v83 = any(&v81);
					if v83 {
						v93 = clt_r(v82, v76);
						v94 = and_r(v81, v93);
						v95 = any(&v94);
						if v95 {
							v99 = bsl_r(v94, mul_r(v82, splat(2u32 as u32)), v82);
							(v81, v82) = (v94, v99);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v85 = mul_r(v69, v82);
				v87 = cgt_r(v66, v85);
				v88 = bic_r(v40, v87);
				v90 = bsl_r(v40, bsl_r(v88, v85, v66), splat(0u32 as u32));
				v79 = v90;
				break 'b4;
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
}

/// `wv_run_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie99bc051dc3ac17f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `clif_col_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9a8977fb74a39d8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = iaefb9e8752fc0ed8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `own_print`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9dcaa96ec021eec(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v32: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v34: R<2>;
	let mut v54: R<2>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v37 = clt_r(v28, a3);
						v38 = and_r(v27, v37);
						v39 = any(&v38);
						if v39 {
							v45 = lda_u32(add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v38);
							v46 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v38, a0, a1, v45);
							v50 = bsl_w(v38, mul64(eor_r(v29, v46), splat64(15485907386658061715u64 as u64)), v29);
							if v39 {
								v54 = bsl_r(v38, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29) = (v38, v54, v50);
								continue 'l3;
							} else {
								v32 = v50;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v34 = lo::<2, 4>(shr64(v32, (56u64 as u32) % 64));
				v25 = v34;
				break 'b4;
			}
		} else {
			v23 = i8dc1f46fa9d7d255(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `atoms_append`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9e3690b624d187b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v111: R<2>;
	let mut v116: bool;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v146: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v162: u32;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v196: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v198: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v199: R<2>;
	let mut v222: R<2>;
	'b3: {
		v3 = k;
		v14 = 0u32;
		v24 = lda_u64(a0, v3);
		v25 = add64(a0, splat64(8u64 as u64));
		v26 = lda_u32(v25, v3);
		v30 = lda_u32(add64(v24, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v31 = lda_u64(a0, v3);
		v32 = lda_u32(v25, v3);
		v36 = lda_u32(add64(v31, cat_w(add_r(v32, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v37 = lda_u64(a0, v3);
		v38 = lda_u32(v25, v3);
		v42 = lda_u32(add64(v37, cat_w(add_r(v38, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v43 = id04c8be64896b5a7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a1);
		v44 = lda_u64(a0, v3);
		v45 = lda_u32(v25, v3);
		v49 = lda_u32(add64(v44, cat_w(add_r(v45, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v50 = lda_u64(a0, v3);
		v51 = lda_u32(v25, v3);
		v55 = lda_u32(add64(v50, cat_w(add_r(v51, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v56 = cge_r(v30, v55);
		v57 = v56;
		v58 = bic_r(v3, v57);
		v59 = any(&v58);
		if v59 {
			v61 = add_r(v36, v43);
			v62 = lda_u64(a0, v58);
			v63 = lda_u32(v25, v58);
			v67 = lda_u32(add64(v62, cat_w(add_r(v63, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v58);
			v69 = bsl_r(v58, cgt_r(v61, v67), v56);
			v72 = v69;
			break 'b3;
		} else {
			v72 = v56;
			break 'b3;
		}
	}
	'b7: {
		v73 = v72;
		v74 = bic_r(v3, v73);
		v80 = orr_r(v72, cge_r(v49, mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v42, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32))));
		v81 = and_r(v3, v80);
		v82 = bic_r(v3, v81);
		v83 = any(&v82);
		if v83 {
			v85 = lda_u64(a0, v82);
			v86 = lda_u32(v25, v82);
			v90 = lda_u32(add64(v85, cat_w(add_r(v86, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v82);
			v91 = add_r(v90, v30);
			v92 = lda_u32(v25, v82);
			v93 = add_r(v92, splat(88u32 as u32));
			v96 = and_r(v93, splat(((!0u32)) as u32));
			v97 = lda_u64(a0, v82);
			v100 = lda_u32(add64(v97, cat_w(v93, R([vdupq_n_u32(0); 2]))), v82);
			v104 = add_r(add_r(v96, mul_r(v100, splat((1i64 as i32) as u32))), v36);
			v105 = fla((cx.fp as u64).wrapping_add(3328), 4);
			v107 = lda_u32(add64(a1, splat64(8u64 as u64)), v82);
			{ let i = words2(iota(0)); stj_u32(v82, v107, |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v113, v114, v115) = (v82, splat(v14 as u32), v104);
			'l6: loop {
				'b12: {
					v116 = any(&v113);
					if v116 {
						v180 = fla((cx.fp as u64).wrapping_add(3584), 4);
						v181 = ia425a34a6e6db00d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, a1, v105, v180);
						v182 = bsl_r(v113, v181, v114);
						v183 = cne_r(v181, splat(0u32 as u32));
						v186 = and_r(v183, cne_r(v182, splat(4294967295u32 as u32)));
						v187 = and_r(v113, v186);
						v188 = any(&v187);
						if v188 {
							(v193, v194, v195) = (v187, splat(0u32 as u32), v115);
							'l13: loop {
								'b18: {
									v196 = any(&v193);
									if v196 {
										v202 = clt_r(v194, v182);
										v203 = and_r(v193, v202);
										v204 = any(&v203);
										if v204 {
											v207 = lda_u64(a0, v203);
											v209 = bsl_r(v203, add_r(v195, splat(1u32 as u32)), v195);
											v211 = add64(v207, cat_w(v195, R([vdupq_n_u32(0); 2])));
											v212 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(3584)) as *const u32).add(4 * r))));
											sta_u8(v211, v203, and_r(R(core::array::from_fn(|r| vshlq_u32(v212.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v194).0[r], vdupq_n_u32(31))))))), splat(0xff)));
											v217 = bic_r(v203, v81);
											v218 = any(&v217);
											if v218 {
												v222 = bsl_r(v217, add_r(v194, splat(1u32 as u32)), v194);
												(v193, v194, v195) = (v217, v222, v209);
												continue 'l13;
											} else {
												v198 = v209;
												break 'b18;
											}
										} else {
											v198 = v195;
											break 'b18;
										}
									} else {
										v198 = v195;
										break 'b18;
									}
								}
								v199 = bic_r(v187, v81);
								(v113, v114, v115) = (v199, v182, v198);
								continue 'l6;
							}
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v118 = lda_u64(a0, v82);
				v119 = lda_u32(v25, v82);
				v120 = add_r(v119, splat(64u32 as u32));
				v121 = (!7u32);
				v123 = and_r(v120, splat(v121 as u32));
				v124 = lda_u64(a0, v82);
				v127 = lda_u32(add64(v124, cat_w(v120, R([vdupq_n_u32(0); 2]))), v82);
				v130 = add_r(v123, mul_r(v127, splat((8i64 as i32) as u32)));
				v131 = mul_r(splat(8u32 as u32), v30);
				v134 = add64(v118, cat_w(add_r(v130, v131), R([vdupq_n_u32(0); 2])));
				v136 = cat_w(add_r(v36, v43), R([vdupq_n_u32(0); 2]));
				sta_u64(v134, v82, v136);
				v138 = lda_u64(a0, v82);
				v139 = lda_u32(v25, v82);
				v140 = add_r(v139, splat(72u32 as u32));
				v142 = and_r(v140, splat(v121 as u32));
				v143 = lda_u64(a0, v82);
				v146 = lda_u32(add64(v143, cat_w(v140, R([vdupq_n_u32(0); 2]))), v82);
				sta_u64(add64(v138, cat_w(add_r(add_r(v142, mul_r(v146, splat((8i64 as i32) as u32))), v131), R([vdupq_n_u32(0); 2]))), v82, splat64(a2 as u64));
				v154 = add_r(v49, splat(1u32 as u32));
				v155 = lda_u64(a0, v82);
				v156 = lda_u32(v25, v82);
				v159 = add64(v155, cat_w(add_r(v156, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
				sta_u64(v159, v82, cat_w(v154, R([vdupq_n_u32(0); 2])));
				v162 = (words2(v91)[first(&v82) & 7] as u32);
				ie1dc5f422553ad24(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v82, a0, v162, a2);
				v164 = lda_u64(a0, v82);
				v165 = lda_u32(v25, v82);
				sta_u64(add64(v164, cat_w(add_r(v165, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v82, v136);
				v170 = add_r(v30, splat(1u32 as u32));
				v171 = lda_u64(a0, v82);
				v172 = lda_u32(v25, v82);
				v175 = add64(v171, cat_w(add_r(v172, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
				sta_u64(v175, v82, cat_w(v170, R([vdupq_n_u32(0); 2])));
				v178 = bsl_r(v82, v91, splat(4294967295u32 as u32));
				v111 = v178;
				break 'b7;
			}
		} else {
			v111 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v111;
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iea459d0114211af6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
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
			v106 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v107 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v94, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v94, 216);
			v112 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v118 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v128 as u64), v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i3dc0299e7b14a593(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v124 as u64), v125);
			v141 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v94, 360);
			if5e5305a32c725cf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, splat64(v124 as u64), v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `rows_init`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iea5a21932b0b1a78(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
				v29 = add64(a3, splat64((((v21 as u64)).wrapping_mul(4u64)) as u64));
				v30 = lda_u32(v29, v0);
				{ let i = words2(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = lda_u32(v29, v0);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words2(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
	v45 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v45); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v49 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v49); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i2335995508b7a39f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iea5f0734c38dbe8d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iea63e1b9cec109b5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, a1, |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieaac8cf75cc0fe3f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieab090ba2f291a1b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v22: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v118: R<4>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v134: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v163: R<2>;
	let mut v148: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v206: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<2, 4>(shrv64(v35, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<2, 4>(v35)), v52);
		v57 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = if899aef3f6f337a6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(splat(a1 as u32), and_r((lo::<2, 4>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v83 = id7e5a14a9208f1e0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				if ((((((v82 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
						v95 = bsl_r(v67, v94, splat(0u32 as u32));
						v97 = bsl_w(v67, cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v101 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v67, splat(v101 as u32), splat(0u32 as u32));
						v106 = cne_r(and_r(ceq_r(v102, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v107 = and_r(v67, v106);
						v108 = bic_r(v67, v106);
						v109 = bsl_w(v107, v97, splat64(0u64 as u64));
						v110 = any(&v108);
						if v110 {
							'b17: {
								v124 = cne_r(and_r(ceq_r(v102, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v125 = and_r(v108, v124);
								v126 = bic_r(v108, v124);
								v129 = bsl_w(v125, sx64(v95), splat64(0u64 as u64));
								v130 = any(&v126);
								if v130 {
									'b19: {
										v140 = bsl_r(v126, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v140), 1);
										v144 = bsl_r(v126, v143, splat(0u32 as u32));
										if v130 {
											(v150, v151, v152, v153, v154) = (v126, splat(0u32 as u32), v144, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v158 = cne_r(and_r(clt_r(v151, v152), splat(1)), splat((0i64 as i32) as u32));
													v159 = and_r(v150, v158);
													v160 = bic_r(v150, v158);
													v161 = any(&v159);
													if v161 {
														v169 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(sub_r(v152, v151).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v172 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v159, v172), 1);
														v177 = and_r(cle_r(v175, a3), splat(1));
														v178 = add_r(v169, splat(1u32 as u32));
														v180 = cne_r(v177, splat((0i64 as i32) as u32));
														v181 = bic_r(v159, v180);
														v182 = bsl_r(v181, v151, v178);
														v183 = bsl_r(v181, v169, v152);
														v184 = bsl_r(v159, v182, v151);
														v185 = bsl_r(v159, v183, v152);
														(v188, v189) = (v184, v185);
														break 'b24;
													} else {
														(v188, v189) = (v151, v152);
														break 'b24;
													}
												}
												v190 = bsl_r(v160, v188, v153);
												v191 = orr_r(v154, v160);
												v192 = bic_r(v150, v191);
												v193 = any(&v192);
												if v193 {
													(v150, v151, v152, v153, v154) = (v192, v188, v189, v190, v191);
													continue 'l18;
												} else {
													v163 = v190;
													break 'b19;
												}
											}
										} else {
											v163 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v130 {
										v199 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v202 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v199), 1);
										v206 = bsl_w(v126, orr_r(shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v97), v129);
										v147 = v206;
										break 'b17;
									} else {
										v147 = v129;
										break 'b17;
									}
								} else {
									v147 = v129;
									break 'b17;
								}
							}
							v148 = bsl_w(v108, v147, v109);
							v133 = v148;
							break 'b14;
						} else {
							v133 = v109;
							break 'b14;
						}
					}
					v134 = bsl_w(v67, v133, splat64(0u64 as u64));
					v117 = v134;
					break 'b11;
				} else {
					v114 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
					v115 = bsl_w(v67, v114, splat64(0u64 as u64));
					v117 = v115;
					break 'b11;
				}
			}
			v118 = bsl_w(v67, v117, v77);
			v90 = v118;
			break 'b8;
		} else {
			v90 = v77;
			break 'b8;
		}
	}
	return v90;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieab5951c197b474a(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v133: u64;
	let mut v134: bool;
	let mut v137: bool;
	let mut v91: u32;
	let mut v94: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v111: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v162: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v175: u64;
	v21 = k;
	v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = (cx.fp as u64).wrapping_add(6216);
	v31 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	(((v30 as u64)) as *mut u64).write_unaligned(v31);
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b7: {
			v37 = (cx.fp as u64).wrapping_add(6208);
			(((v37 as u64)) as *mut u8).write_unaligned((true as u8));
			v39 = (cx.fp as u64).wrapping_add(6144);
			(((v39 as u64)) as *mut u64).write_unaligned(v29);
			v41 = (cx.fp as u64).wrapping_add(6152);
			(((v41 as u64)) as *mut u64).write_unaligned(v29);
			v43 = (cx.fp as u64).wrapping_add(6160);
			(((v43 as u64)) as *mut u64).write_unaligned(v29);
			v45 = (cx.fp as u64).wrapping_add(6196);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v84 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 > 0u32);
				v88 = v85;
				break 'b7;
			} else {
				v88 = v48;
				break 'b7;
			}
		}
		'b13: {
			if v88 {
				v91 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v94 = v91;
				break 'b13;
			} else {
				v94 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			(((v45 as u64)) as *mut u32).write_unaligned(v94);
			v96 = (cx.fp as u64).wrapping_add(6188);
			v97 = (((v45 as u64)) as *const u32).read_unaligned();
			v98 = idbcea5fda0a4eb3e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v97);
			v99 = (words2(v98)[first(&v21) & 7] as u32);
			(((v96 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(6192);
			v102 = (((v96 as u64)) as *const u32).read_unaligned();
			v104 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v104 < v106)) {
				v111 = v104;
				break 'b19;
			} else {
				v111 = v106;
				break 'b19;
			}
		}
		(((v101 as u64)) as *mut u32).write_unaligned(v102.wrapping_add(v111));
		v114 = (cx.fp as u64).wrapping_add(6200);
		v115 = v29.wrapping_add(344u64);
		v116 = (((v115 as u64)) as *const u32).read_unaligned();
		(((v114 as u64)) as *mut u32).write_unaligned(v116);
		v118 = (cx.fp as u64).wrapping_add(6204);
		v120 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		(((v118 as u64)) as *mut u32).write_unaligned(v120);
		v122 = (cx.fp as u64).wrapping_add(6168);
		(((v122 as u64)) as *mut u64).write_unaligned(v115.wrapping_add(48u64));
		v125 = (cx.fp as u64).wrapping_add(6176);
		(((v125 as u64)) as *mut u64).write_unaligned(0u64);
		v127 = (cx.fp as u64).wrapping_add(6184);
		(((v127 as u64)) as *mut u32).write_unaligned(0u32);
		v129 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v39 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
		return ;
	} else {
		'b8: {
			v50 = (cx.fp as u64).wrapping_add(6208);
			(((v50 as u64)) as *mut u8).write_unaligned((false as u8));
			v52 = (cx.fp as u64).wrapping_add(6144);
			v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			(((v52 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v54 as u64))));
			v58 = (cx.fp as u64).wrapping_add(6152);
			v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			(((v58 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v60 as u64))));
			v64 = (cx.fp as u64).wrapping_add(6160);
			v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			(((v64 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v66 as u64))));
			v70 = (cx.fp as u64).wrapping_add(6188);
			v71 = (((v52 as u64)) as *const u64).read_unaligned();
			v73 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			(((v70 as u64)) as *mut u32).write_unaligned(v73);
			v75 = (cx.fp as u64).wrapping_add(6184);
			v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			(((v75 as u64)) as *mut u32).write_unaligned(v77);
			v79 = (cx.fp as u64).wrapping_add(6176);
			v80 = (((v75 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v133 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 != 0u64);
				v137 = v134;
				break 'b8;
			} else {
				v137 = v81;
				break 'b8;
			}
		}
		'b14: {
			if v137 {
				v140 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v142 = v29.wrapping_add(((v140 as u64)));
				v145 = v142;
				break 'b14;
			} else {
				v145 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			(((v79 as u64)) as *mut u64).write_unaligned(v145);
			v147 = (cx.fp as u64).wrapping_add(6192);
			v148 = i31b08881b6f0db7c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
			(((v147 as u64)) as *mut u32).write_unaligned(v148);
			v150 = (cx.fp as u64).wrapping_add(6196);
			v151 = (((v52 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v153 & 64u32)) != 0u32)) {
				v157 = (((v52 as u64)) as *const u64).read_unaligned();
				v159 = (((v157.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v162 = v159;
				break 'b20;
			} else {
				v162 = 4294967295u32;
				break 'b20;
			}
		}
		(((v150 as u64)) as *mut u32).write_unaligned(v162);
		v164 = (cx.fp as u64).wrapping_add(6200);
		v165 = v29.wrapping_add(432u64);
		v166 = (((v165 as u64)) as *const u32).read_unaligned();
		(((v164 as u64)) as *mut u32).write_unaligned(v166);
		v168 = (cx.fp as u64).wrapping_add(6204);
		v170 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		(((v168 as u64)) as *mut u32).write_unaligned(v170);
		v172 = (cx.fp as u64).wrapping_add(6168);
		(((v172 as u64)) as *mut u64).write_unaligned(v165.wrapping_add(48u64));
		v175 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v52 as u64) as *const u8, (v175 as u64) as *mut u8, 80);
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieac7e7908d5b5985(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i04210dbbdd0b5b51(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `wv_given`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieaefdc09650842d6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = add64(a0, splat64(184u64 as u64));
				v38 = lda_u64(v37, v4);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v4);
				v44 = lda_u32(add64(v40, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v45 = i2222030952adbdad(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v38, v44);
				v46 = ceq_r(v45, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v4, v47);
				v49 = any(&v48);
				if v49 {
					v55 = add64(a0, splat64(192u64 as u64));
					v56 = lda_u64(v55, v48);
					v57 = lda_u64(v55, v48);
					v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v48);
					v61 = lda_u32(add64(v57, splat64(324u64 as u64)), v48);
					v68 = lda_u32(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, v59), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v75 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v68), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v77 = bsl_r(v48, cne_r(v75, v45), v46);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v46;
					break 'b6;
				}
			}
			'b9: {
				v81 = v80;
				v82 = bic_r(v4, v81);
				v83 = any(&v82);
				if v83 {
					v85 = add64(a0, splat64(208u64 as u64));
					v86 = add64(a0, splat64(192u64 as u64));
					v87 = lda_u64(v86, v82);
					v88 = lda_u64(v86, v82);
					v90 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v92 = lda_u32(add64(v88, splat64(324u64 as u64)), v82);
					v99 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, v90), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82);
					v100 = i3623fd20265e6880(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v82, v85, v99);
					v102 = bsl_r(v82, ceq_r(v100, R([vdupq_n_u32(0); 2])), v80);
					v105 = v102;
					break 'b9;
				} else {
					v105 = v80;
					break 'b9;
				}
			}
			v106 = v105;
			v107 = and_r(v4, v106);
			v108 = bic_r(v4, v107);
			v109 = any(&v108);
			if v109 {
				v111 = lda_u64(v37, v108);
				v118 = lda_u32(add64(v111, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v45), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v119 = add64(a0, splat64(192u64 as u64));
				v120 = lda_u64(v119, v108);
				v121 = lda_u64(v119, v108);
				v123 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
				v125 = lda_u32(add64(v121, splat64(324u64 as u64)), v108);
				v132 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v123), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v134 = ceq_r(v118, splat(4294967295u32 as u32));
				v135 = and_r(v108, v134);
				v136 = orr_r(v107, v135);
				v137 = bic_r(v108, v136);
				v138 = any(&v137);
				if v138 {
					(v143, v144, v145, v146) = (v137, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v136);
					'l14: loop {
						'b19: {
							v147 = any(&v143);
							if v147 {
								v154 = lda_u64(v39, v143);
								v158 = lda_u32(add64(v154, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
								v160 = clt_r(v144, v158);
								v161 = and_r(v143, v160);
								v162 = any(&v161);
								if v162 {
									'b22: {
										v168 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v144))));
										v169 = lda_u64(v39, v161);
										v172 = lda_u32(add64(v169, cat_w(v168, R([vdupq_n_u32(0); 2]))), v161);
										v173 = ceq_r(v172, splat(3u32 as u32));
										v174 = v173;
										v175 = and_r(v161, v174);
										v176 = any(&v175);
										if v176 {
											v179 = lda_u64(v37, v175);
											v180 = id1631a9945359bcd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v179, v45, v118, v132, v144);
											v181 = lda_u64(v37, v175);
											v182 = lda_u64(v39, v175);
											v186 = lda_u32(add64(v182, cat_w(add_r(v168, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
											v189 = id1631a9945359bcd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v181, v45, v118, v132, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v191 = bsl_r(v175, ne64(v180, v189), v173);
											v194 = v191;
											break 'b22;
										} else {
											v194 = v173;
											break 'b22;
										}
									}
									'b27: {
										v195 = v194;
										v196 = and_r(v161, v195);
										v197 = bsl_r(v196, splat(if false { u32::MAX } else { 0 }), v145);
										v198 = orr_r(v146, v196);
										v199 = bic_r(v161, v198);
										v200 = any(&v199);
										if v200 {
											'b28: {
												v202 = ceq_r(v172, splat(4u32 as u32));
												v204 = orr_r(v202, ceq_r(v172, splat(5u32 as u32)));
												v205 = v204;
												v206 = and_r(v199, v205);
												v207 = any(&v206);
												if v207 {
													v215 = lda_u64(v37, v206);
													v216 = id1631a9945359bcd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v206, a0, v215, v45, v118, v132, v144);
													v217 = lda_u64(v39, v206);
													v221 = lda_u32(add64(v217, cat_w(add_r(v168, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v222 = cat_w(v221, R([vdupq_n_u32(0); 2]));
													v226 = lda_u32(add64(v217, cat_w(add_r(v168, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v232 = bsl_r(v206, ne64(v216, orr_r(v222, shl64(cat_w(v226, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v204);
													v235 = v232;
													break 'b28;
												} else {
													v235 = v204;
													break 'b28;
												}
											}
											v236 = v235;
											v237 = and_r(v199, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v197);
											v239 = orr_r(v198, v237);
											(v210, v211) = (v239, v238);
											break 'b27;
										} else {
											(v210, v211) = (v198, v197);
											break 'b27;
										}
									}
									v212 = bic_r(v161, v210);
									v213 = any(&v212);
									if v213 {
										v242 = bsl_r(v212, add_r(v144, splat(1u32 as u32)), v144);
										(v143, v144, v145, v146) = (v212, v242, v211, v210);
										continue 'l14;
									} else {
										(v149, v150) = (v210, v211);
										break 'b19;
									}
								} else {
									(v149, v150) = (v146, v145);
									break 'b19;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b19;
							}
						}
						v151 = bic_r(v137, v149);
						v152 = bsl_r(v151, splat(if true { u32::MAX } else { 0 }), v150);
						v53 = v152;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = iab6007cfac2da375(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb03f49cb17fb0e1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v54: R<2>;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = i064df1aabec4223f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i60d365cd1f4104c2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v54 = bsl_r(v49, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v49, v54, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb0b4bb5952f6f48(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ia465d85760dacdc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `i128_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb11ef3804b5602b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `wv_xv`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb1dd94dd8e91f98(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i6ec66b5c02b76ec9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
			v37 = id90a88da3689fa6c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = ic2dcbb6836c53f3c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb61e3d515ebe887(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25600), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32512), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `delta_tab`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb80a7aaea84a78f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	v0 = k;
	v24 = (cx.fp as u64).wrapping_add(5632);
	(((v24 as u64)) as *mut u64).write_unaligned(a0);
	v26 = v24.wrapping_add(8u64);
	v27 = (cx.fp as u64).wrapping_add(11264);
	ic79edc3f44a26f61(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v24 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	return ;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb830537f88f5f9a(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i02c2ba2fe9803872(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_map_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb87585aec03e42e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i5da76dfa1913cf04(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, splat(0u32 as u32), v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(v29, v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = id50a585ffe6e82f2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v46); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v98 = bsl_r(v94, add_r(v29, splat(1u32 as u32)), v29);
					(v28, v29, v30, v31) = (v94, v98, v93, v88);
					continue 'l1;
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

/// `wv_xfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb8c30ea50952350(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<4>;
	let mut v91: u32;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(v25, v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v48 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v25))));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i1025f7aba72a99f0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i1025f7aba72a99f0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = (words2(v25)[first(&v55) & 7] as u32);
								v79 = i227c2df7a15d91c0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v78);
								v80 = v79;
								v81 = and_r(v55, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i1025f7aba72a99f0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, v22, a2, a3, a4, v25);
									v91 = (words2(v25)[first(&v81) & 7] as u32);
									v92 = ieb1dd94dd8e91f98(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, a1, v91);
									v94 = bsl_r(v81, ne64(v90, v92), v79);
									v97 = v94;
									break 'b15;
								} else {
									v97 = v79;
									break 'b15;
								}
							}
							v98 = v97;
							v99 = and_r(v55, v98);
							v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v74);
							v101 = orr_r(v75, v99);
							(v85, v86) = (v101, v100);
							break 'b14;
						} else {
							(v85, v86) = (v75, v74);
							break 'b14;
						}
					}
					v87 = bic_r(v41, v85);
					v88 = any(&v87);
					if v88 {
						v104 = bsl_r(v87, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v87, v104, v86, v85);
						continue 'l1;
					} else {
						(v30, v31) = (v85, v86);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

