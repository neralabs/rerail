//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_own`, called.
pub(super) unsafe extern "C" fn i0ab393981a68b2b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v18: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v104: u64;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v48: R<2>;
	let mut v87: R<4>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	v2 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = add64(a1, splat64(60u64 as u64));
	v20 = lda_u32(v19, v2);
	v21 = add_r(v20, splat(48u32 as u32));
	v22 = lda_u64(a1, v2);
	v23 = add64(a1, splat64(72u64 as u64));
	v24 = i8083503db94b86a9(cx, fp.wrapping_add(13824), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
	v25 = fla((fp as u64).wrapping_add(11520), 8);
	v26 = fla((fp as u64).wrapping_add(11776), 4);
	v104 = (fp as u64).wrapping_add(11776);
	i03ed6bd7762259de(cx, fp.wrapping_add(13824), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v22[0], v22[1], v22[2], v22[3], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v25[0], v25[1], v25[2], v25[3], v104);
	v28 = ld64n((fp as u64).wrapping_add(11520) as u64);
	v29 = lo::<2, 4>(v28);
	v30 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
	v31 = lo::<2, 4>(v30);
	v32 = lda_u64(a1, v2);
	v33 = lda_u32(v19, v2);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	(v39, v40, v41, v42, v43) = (v2, 0u32, v21, splat(if v18 { u32::MAX } else { 0 }), v12);
	'l1: loop {
		'b6: {
			v44 = any(&v39);
			if v44 {
				v52 = clt_r(splat(v40 as u32), v37);
				v53 = and_r(v39, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v57 = lda_u64(a1, v53);
						v61 = lda_u32(add64(v57, cat_w(add_r(v41, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
						v62 = ceq_r(v61, v29);
						v63 = v62;
						v64 = and_r(v53, v63);
						v65 = lda_u64(a1, v64);
						v69 = lda_u32(add64(v65, cat_w(add_r(v41, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v64);
						v72 = and_r(v62, ceq_r(v69, v31));
						v73 = and_r(v53, v72);
						v74 = lda_u64(a1, v73);
						v78 = lda_u32(add64(v74, cat_w(add_r(v41, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
						v81 = bsl_r(v73, cne_r(and_r(v78, splat(268435456u32 as u32)), splat(0u32 as u32)), v42);
						v82 = orr_r(v43, v73);
						v83 = bic_r(v53, v82);
						v84 = any(&v83);
						if v84 {
							v87 = lda_u64(a1, v83);
							v91 = lda_u32(add64(v87, cat_w(add_r(v41, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
							v96 = bsl_r(v83, add_r(v41, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v91)))), v41);
							v99 = v96;
							break 'b9;
						} else {
							v99 = v41;
							break 'b9;
						}
					}
					if v84 {
						v101 = v40.wrapping_add(1u32);
						(v39, v40, v41, v42, v43) = (v83, v101, v99, v81, v82);
						continue 'l1;
					} else {
						(v46, v47) = (v82, v81);
						break 'b6;
					}
				} else {
					(v46, v47) = (v43, v42);
					break 'b6;
				}
			} else {
				(v46, v47) = (v43, v42);
				break 'b6;
			}
		}
		v48 = bic_r(v2, v46);
		return bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
	}
}

/// `chains_scan_inner`, called.
pub(super) unsafe extern "C" fn i0ad1a0318b7aaefd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v14: R<2>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<4>;
	let mut v73: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v211: u32;
	let mut v182: u32;
	let mut v160: u32;
	let mut v166: u32;
	let mut v179: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v189: u32;
	let mut v191: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v195: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v207: bool;
	let mut v169: u32;
	let mut v180: u32;
	let mut v171: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v230: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v237: u32;
	let mut v306: u32;
	let mut v258: u32;
	let mut v259: u32;
	let mut v282: u32;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v256: u32;
	let mut v274: u32;
	let mut v312: u32;
	let mut v266: u32;
	v14 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (fp as u64).wrapping_add(7936);
	v69 = (fp as u64).wrapping_add(42496);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25600), v14[0], v14[1], v68.wrapping_sub(v69));
	v72 = fla((fp as u64).wrapping_add(7936), 176);
	v73 = (l64(v72)[first(&v14) & 7] as u64);
	core::ptr::copy((v73 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v75 = i21caf6f2fed31640(cx, fp.wrapping_add(25600), v14[0], v14[1], a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25600), v14[0], v14[1], v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v66) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v96 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v14, v116);
			v118 = bic_r(v14, v117);
			v119 = any(&v118);
			if v119 {
				'b14: {
					v122 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v123 = ifb64803d849ff25c(cx, fp.wrapping_add(25600), v118[0], v118[1], v68, v122);
					v124 = id5e0ce1f36411396(cx, fp.wrapping_add(25600), v118[0], v118[1], v68, v86);
					if v119 {
						if ((0u32 < v124)) {
							(v127, v128, v129, v130, v131) = (0u32, 0u32, 0u32, 0u32, 0u32);
							'l15: loop {
								'b25: {
									v133 = 2560u32.wrapping_add(24u32.wrapping_mul(v127));
									v137 = (((v123.wrapping_add(((v133.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v141 = (((v123.wrapping_add(((v133.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v142 = v128.wrapping_add(v137);
									v145 = (((v123.wrapping_add(((v133 as u64))) as u64)) as *const u32).read_unaligned();
									v147 = v129.wrapping_add(v137.wrapping_mul(v145));
									if ((v137 > 0u32)) {
										v160 = (v141 & 65535u32);
										if ((v160 > v130)) {
											v166 = v160;
											break 'b25;
										} else {
											v166 = v130;
											break 'b25;
										}
									} else {
										v166 = v130;
										break 'b25;
									}
								}
								v169 = v131.wrapping_add(v137.wrapping_mul(v141.wrapping_shr(16u32 as u32)));
								if v119 {
									v171 = v127.wrapping_add(1u32);
									if v119 {
										if ((v171 < v124)) {
											(v127, v128, v129, v130, v131) = (v171, v142, v147, v166, v169);
											continue 'l15;
										} else {
											(v150, v151, v152, v153) = (v169, v142, v147, v166);
											break 'b14;
										}
									} else {
										(v150, v151, v152, v153) = (v169, v142, v147, v166);
										break 'b14;
									}
								} else {
									(v150, v151, v152, v153) = (v169, v142, v147, v166);
									break 'b14;
								}
							}
						} else {
							(v150, v151, v152, v153) = (0u32, 0u32, 0u32, 0u32);
							break 'b14;
						}
					} else {
						(v150, v151, v152, v153) = (0u32, 0u32, 0u32, 0u32);
						break 'b14;
					}
				}
				'b22: {
					if v119 {
						v211 = 2u32.wrapping_mul(v150.wrapping_add(v151));
						if ((16u32 < v211)) {
							v179 = 16u32;
							'l26: loop {
								v180 = v179.wrapping_mul(2u32);
								if v119 {
									if ((v180 < v211)) {
										v179 = v180;
										continue 'l26;
									} else {
										v182 = v180;
										break 'b22;
									}
								} else {
									v182 = v180;
									break 'b22;
								}
							}
						} else {
							v182 = 16u32;
							break 'b22;
						}
					} else {
						v182 = 16u32;
						break 'b22;
					}
				}
				v185 = 2560u32.wrapping_add(24u32.wrapping_mul(v124)).wrapping_add(7u32);
				v186 = (!7u32);
				v187 = (v185 & v186);
				v189 = (((v123.wrapping_add(588u64) as u64)) as *const u32).read_unaligned();
				v191 = v187.wrapping_add(184u32.wrapping_mul(v189));
				v193 = v191.wrapping_add(8u32.wrapping_mul(v182));
				v194 = 4u32.wrapping_mul(v151);
				v195 = v193.wrapping_add(v194);
				v198 = (v195.wrapping_add(v194).wrapping_add(7u32) & v186);
				v200 = v198.wrapping_add(4u32.wrapping_mul(v152));
				v202 = (v200.wrapping_add(7u32) & v186);
				v207 = i03eb0679bee478b4(cx, fp.wrapping_add(25600), v118[0], v118[1], v94, 11u32, ((v202.wrapping_add(2776u32.wrapping_mul(v124)).wrapping_add(128u32) as u64)));
				if ((!v207)) {
					return ;
				} else {
					if v119 {
						'b45: {
							if v119 {
								if ((0u32 < v124)) {
									(v226, v227, v228) = (0u32, 0u32, v198);
									'l46: loop {
										'b56: {
											v230 = 2560u32.wrapping_add(24u32.wrapping_mul(v226));
											v232 = v123.wrapping_add(((v230 as u64)));
											v233 = (((v232 as u64)) as *const u32).read_unaligned();
											v237 = (((v123.wrapping_add(((v230.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v232 as u64)) as *mut u32).write_unaligned(v227);
											if v119 {
												if ((0u32 < v237)) {
													(v246, v247, v248) = (v227, v228, 0u32);
													'l58: loop {
														(((v123.wrapping_add(((v193.wrapping_add(4u32.wrapping_mul(v246)) as u64))) as u64)) as *mut u32).write_unaligned(v247);
														v254 = v246.wrapping_add(1u32);
														v256 = v247.wrapping_add(4u32.wrapping_mul(v233));
														if v119 {
															v266 = v248.wrapping_add(1u32);
															if v119 {
																if ((v266 < v237)) {
																	(v246, v247, v248) = (v254, v256, v266);
																	continue 'l58;
																} else {
																	(v258, v259) = (v254, v256);
																	break 'b56;
																}
															} else {
																(v258, v259) = (v254, v256);
																break 'b56;
															}
														} else {
															(v258, v259) = (v254, v256);
															break 'b56;
														}
													}
												} else {
													(v258, v259) = (v227, v228);
													break 'b56;
												}
											} else {
												(v258, v259) = (v227, v228);
												break 'b56;
											}
										}
										if v119 {
											v274 = v226.wrapping_add(1u32);
											if v119 {
												if ((v274 < v124)) {
													(v226, v227, v228) = (v274, v258, v259);
													continue 'l46;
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
								} else {
									break 'b45;
								}
							} else {
								break 'b45;
							}
						}
						'b53: {
							if v119 {
								v306 = 2u32.wrapping_mul(v182);
								if ((0u32 < v306)) {
									v282 = 0u32;
									'l57: loop {
										(((v123.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v282)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v119 {
											v312 = v282.wrapping_add(1u32);
											if v119 {
												if ((v312 < v306)) {
													v282 = v312;
													continue 'l57;
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
								} else {
									break 'b53;
								}
							} else {
								break 'b53;
							}
						}
						(((v123.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(v124);
						(((v123.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v151);
						(((v123.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(v153);
						(((v123.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(v182);
						(((v123.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned(v191);
						(((v123.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(v193);
						(((v123.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(v195);
						(((v123.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned(v200);
						return ;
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

/// `phase_encwords`, called.
pub(super) unsafe extern "C" fn i0b264d78a5d1a54b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v89 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v90 = and_r(v29, v89);
				v91 = any(&v90);
				if v91 {
					v95 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v96 = lda_u64(v21, v90);
					v97 = lda_u32(v23, v90);
					v98 = add_r(v97, splat(64u32 as u32));
					v104 = lda_u32(add64(v96, cat_w(add_r(add_r(v98, mul_r(v95, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
					v106 = cle_r(v104, a2);
					v107 = and_r(v90, v106);
					v108 = bic_r(v90, v106);
					v109 = bsl_r(v107, v95, v31);
					v110 = bsl_r(v108, v95, v30);
					(v29, v30, v31) = (v90, v110, v109);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v74 = ceq_r(v51, splat(1u32 as u32));
			v75 = bic_r(v2, v74);
			v76 = bsl_r(v75, v56, splat(0u32 as u32));
			v78 = ceq_r(v51, splat(2u32 as u32));
			v79 = bic_r(v2, v78);
			v80 = bsl_r(v79, v61, splat(0u32 as u32));
			v81 = (l64(v21)[first(&v2) & 7] as u64);
			v83 = eq64(v21, splat64(v81 as u64));
			v84 = bic_r(v2, v83);
			v85 = any(&v84);
			if v85 {
				v113 = (fp as u64).wrapping_add(14592);
				v114 = (fp as u64).wrapping_add(23552);
				i11c5e336e6b2c2d1(cx, fp.wrapping_add(18432), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3], v76[0], v76[1], v80[0], v80[1], v66[0], v66[1], v113.wrapping_sub(v114));
				break 'b9;
			} else {
				v118 = (fp as u64).wrapping_add(14592);
				v119 = (fp as u64).wrapping_add(23552);
				if598e92bc152bf72(cx, fp.wrapping_add(18432), v2[0], v2[1], v81, v76[0], v76[1], v80[0], v80[1], v66[0], v66[1], v118.wrapping_sub(v119));
				break 'b9;
			}
		}
		'b14: {
			v123 = and_r(v2, v74);
			v124 = any(&v123);
			if v124 {
				v126 = (l64(v21)[first(&v123) & 7] as u64);
				v128 = eq64(v21, splat64(v126 as u64));
				v129 = bic_r(v123, v128);
				v130 = any(&v129);
				if v130 {
					v157 = (fp as u64).wrapping_add(14592);
					v158 = (fp as u64).wrapping_add(23552);
					ia9c04f011ec13de2(cx, fp.wrapping_add(18432), v123[0], v123[1], v21[0], v21[1], v21[2], v21[3], v56[0], v56[1], v61[0], v61[1], v157.wrapping_sub(v158));
					break 'b14;
				} else {
					v162 = (fp as u64).wrapping_add(14592);
					v163 = (fp as u64).wrapping_add(23552);
					i99822dae8e6b8bc9(cx, fp.wrapping_add(18432), v123[0], v123[1], v126, v56[0], v56[1], v61[0], v61[1], v162.wrapping_sub(v163));
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v134 = ceq_r(v46, splat(0u32 as u32));
		v135 = bic_r(v2, v134);
		v137 = add_r(v41, bsl_r(v135, splat(56u32 as u32), splat(48u32 as u32)));
		v140 = cat_w(and_r(v137, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v143 = lda_u32_o(add64(a1, cat_w(v137, R([vdupq_n_u32(0); 2]))), v2);
		v147 = lo::<2, 4>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
		v151 = add64(a1, cat_w(add_r(v147, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v152 = fla((fp as u64).wrapping_add(14592), 32);
		v154 = { let c0: R<2> = bsl_r(v79, splat(0u32 as u32), v61); i981c8a3b26f3e373(cx, fp.wrapping_add(18432), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v41[0], v41[1], v152[0], v152[1], v152[2], v152[3], v46[0], v46[1], c0[0], c0[1], v72[0], v72[1]) };
		sta_u64_o(v151, v2, v154);
		return ;
	}
}

/// `room_of_room_of_items`'s chunk of every lane.
pub(super) unsafe fn i0b437d28a67a9b54(cx: Cx) {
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
	id5f6a2f26ed55d91(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_xoutputs`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0bd3eb71dab5ab2d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v5: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v225: u64;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v160: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v200: bool;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	'b3: {
		v5 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v5, a3), 1);
		v37 = fla((fp as u64).wrapping_add(11520), 4);
		{ let p = ((fp as u64).wrapping_add(11520)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v39 = (a4 == 3u32);
		if v39 {
			v41 = ceq_r(v36, splat(10u32 as u32));
			v44 = v41;
			break 'b3;
		} else {
			v44 = splat(if v39 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = and_r(v5, v45);
		v47 = any(&v46);
		if v47 {
			v49 = i7eb1e88614a13e7d(cx, fp.wrapping_add(12800), v46[0], v46[1], a0, a1[0], a1[1], a3[0], a3[1], a5, a6[0], a6[1]);
			(v52, v53) = (v46, v49);
			break 'b6;
		} else {
			(v52, v53) = (v14, splat(v18 as u32));
			break 'b6;
		}
	}
	'b11: {
		v54 = bic_r(v5, v52);
		v55 = any(&v54);
		if v55 {
			'b12: {
				v57 = ceq_r(v36, splat(2u32 as u32));
				v58 = v57;
				v59 = and_r(v54, v58);
				v60 = bic_r(v54, v58);
				v61 = any(&v59);
				if v61 {
					v66 = fla((fp as u64).wrapping_add(11264), 4);
					v225 = (fp as u64).wrapping_add(11264);
					v67 = { let c0: R<4> = splat64(a0 as u64); if6fe2a0ffc64c8dd(cx, fp.wrapping_add(12800), v59[0], v59[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a3[0], a3[1], v225, v37[0], v37[1], v37[2], v37[3]) };
					v70 = v67;
					break 'b12;
				} else {
					v70 = splat(v18 as u32);
					break 'b12;
				}
			}
			'b15: {
				v71 = bsl_r(v60, splat(4294967295u32 as u32), v70);
				v73 = cne_r(v71, splat(4294967295u32 as u32));
				v74 = and_r(v54, v73);
				v75 = any(&v74);
				if v75 {
					v77 = ibab5b53d6081d999(cx, fp.wrapping_add(12800), v74[0], v74[1], a0, a1[0], a1[1], a3[0], a3[1], v71[0], v71[1], a5, a6[0], a6[1]);
					v78 = bsl_r(v74, v77, v53);
					v79 = orr_r(v52, v74);
					(v82, v83) = (v79, v78);
					break 'b15;
				} else {
					(v82, v83) = (v52, v53);
					break 'b15;
				}
			}
			v84 = bic_r(v54, v82);
			v85 = any(&v84);
			if v85 {
				'b20: {
					v89 = orr_r(ceq_r(v36, splat(1u32 as u32)), v57);
					v90 = and_r(v84, v89);
					v91 = any(&v90);
					if v91 {
						v94 = i76dcff5259f637ef(cx, fp.wrapping_add(12800), v90[0], v90[1], a0, a1[0], a1[1], a3[0], a3[1], false, a5, a6[0], a6[1]);
						v95 = bsl_r(v90, v94, v83);
						v96 = orr_r(v82, v90);
						(v99, v100) = (v96, v95);
						break 'b20;
					} else {
						(v99, v100) = (v82, v83);
						break 'b20;
					}
				}
				v101 = bic_r(v84, v99);
				v102 = any(&v101);
				if v102 {
					'b25: {
						v105 = ceq_r(v36, splat(7u32 as u32));
						v106 = and_r(v101, v105);
						v107 = bic_r(v101, v105);
						v108 = any(&v106);
						if v108 {
							v111 = fla((fp as u64).wrapping_add(11264), 4);
							v112 = i0df8508630037e62(cx, fp.wrapping_add(12800), v106[0], v106[1], a0, a1[0], a1[1], a2, a3[0], a3[1]);
							v113 = v112;
							v114 = bic_r(v106, v113);
							{ let v = bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					'b30: {
						v119 = any(&v107);
						if v119 {
							'b31: {
								v121 = ceq_r(v36, splat(4u32 as u32));
								v122 = v121;
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v136 = add_r(a3, splat(12u32 as u32));
									v139 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v123, v136), 1);
									v143 = bsl_r(v123, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v139.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32)), v121);
									v146 = v143;
									break 'b31;
								} else {
									v146 = v121;
									break 'b31;
								}
							}
							'b39: {
								v147 = v146;
								v148 = and_r(v107, v147);
								v149 = bic_r(v107, v147);
								v150 = any(&v148);
								if v150 {
									'b40: {
										v152 = fla((fp as u64).wrapping_add(11264), 4);
										v153 = i455e2faf85da656a(cx, fp.wrapping_add(12800), v148[0], v148[1], a0, a1[0], a1[1], a3[0], a3[1], 0u32);
										v154 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
										v155 = v154;
										v156 = and_r(v148, v155);
										v157 = any(&v156);
										if v157 {
											v162 = i455e2faf85da656a(cx, fp.wrapping_add(12800), v156[0], v156[1], a0, a1[0], a1[1], a3[0], a3[1], 1u32);
											v164 = bsl_r(v156, ceq_r(v162, R([vdupq_n_u32(0); 2])), v154);
											v167 = v164;
											break 'b40;
										} else {
											v167 = v154;
											break 'b40;
										}
									}
									v168 = v167;
									v169 = bic_r(v148, v168);
									{ let v = bsl_r(v169, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v148, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b39;
								} else {
									break 'b39;
								}
							}
							v160 = any(&v149);
							if v160 {
								'b45: {
									v175 = orr_r(ceq_r(v36, splat(3u32 as u32)), v121);
									v176 = and_r(v149, v175);
									v177 = bic_r(v149, v175);
									v178 = any(&v176);
									if v178 {
										v181 = fla((fp as u64).wrapping_add(11264), 4);
										v182 = ibbe048e2ee97f836(cx, fp.wrapping_add(12800), v176[0], v176[1], a0, a1[0], a1[1], a3[0], a3[1], true, 0u64, 0u32);
										v183 = cgt_r(v182, splat(0u32 as u32));
										v184 = add_r(a3, splat(12u32 as u32));
										v187 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v176, v184), 1);
										v191 = and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v187.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
										v194 = cne_r(and_r(v183, splat(1)), v191);
										v195 = bic_r(v176, v194);
										{ let v = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v176, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								v200 = any(&v177);
								if v200 {
									v202 = fla((fp as u64).wrapping_add(11264), 4);
									v203 = add_r(a3, splat(12u32 as u32));
									v206 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v177, v203), 1);
									v207 = and_r(v206, splat(255u32 as u32));
									v209 = { let c0: R<2> = add_r(a3, splat(32u32 as u32)); ieba1eaf9c32e3ef1(cx, fp.wrapping_add(12800), v177[0], v177[1], a0, a1[0], a1[1], c0[0], c0[1]) };
									v211 = { let c0: R<2> = add_r(a3, splat(48u32 as u32)); ieba1eaf9c32e3ef1(cx, fp.wrapping_add(12800), v177[0], v177[1], a0, a1[0], a1[1], c0[0], c0[1]) };
									v212 = i35bf713ca057f294(cx, fp.wrapping_add(12800), v177[0], v177[1], v207[0], v207[1], v209[0], v209[1], v209[2], v209[3], v211[0], v211[1], v211[2], v211[3]);
									v213 = v212;
									v214 = bic_r(v177, v213);
									{ let v = bsl_r(v214, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v177, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b30;
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						} else {
							break 'b30;
						}
					}
					'b36: {
						v127 = fla((fp as u64).wrapping_add(11264), 4);
						v128 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v129 = ceq_r(v128, splat(1u32 as u32));
						v132 = and_r(v129, splat(if ((a5 != 0u64)) { u32::MAX } else { 0 }));
						v133 = and_r(v101, v132);
						v134 = any(&v133);
						if v134 {
							{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(12800), v133[0], v133[1], v33, a1[0], a1[1], a5, a6[0], a6[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
							break 'b36;
						} else {
							break 'b36;
						}
					}
					v222 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = bsl_r(v101, v222, v100);
					v64 = v223;
					break 'b11;
				} else {
					v64 = v100;
					break 'b11;
				}
			} else {
				v64 = v83;
				break 'b11;
			}
		} else {
			v64 = v53;
			break 'b11;
		}
	}
	return v64;
}

/// `perm_span`, called.
pub(super) unsafe extern "C" fn i0be6f4408001c732(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v52: R<2>;
	let mut v48: R<4>;
	'b3: {
		v2 = k;
		v8 = add64(a0, splat64(8u64 as u64));
		v9 = add64(a0, splat64(72u64 as u64));
		v10 = ic7c9b3d2c7a2f196(cx, fp.wrapping_add(2048), v2[0], v2[1], v8[0], v8[1], v8[2], v8[3], a1[0], a1[1], a1[2], a1[3]);
		v11 = fla((fp as u64).wrapping_add(1280), 8);
		zrob((fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v14 = fla((fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v17 = lda_u32_o(add64(v8, splat64(8u64 as u64)), v2);
		v18 = clt_r(v10, v17);
		v19 = v18;
		v20 = and_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i90fb35fa7aeb0594(cx, fp.wrapping_add(2048), v20[0], v20[1], v8[0], v8[1], v8[2], v8[3], v10[0], v10[1]);
			v25 = bsl_r(v20, eq64(v23, a1), v18);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v18;
			break 'b3;
		}
	}
	'b8: {
		v29 = v28;
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i90fb35fa7aeb0594(cx, fp.wrapping_add(2048), v30[0], v30[1], v9[0], v9[1], v9[2], v9[3], v10[0], v10[1]);
			stj_u32(v30, (lo::<2, 4>(v33)), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v37 = { let c0: R<2> = add_r(v10, splat(1u32 as u32)); i90fb35fa7aeb0594(cx, fp.wrapping_add(2048), v30[0], v30[1], v9[0], v9[1], v9[2], v9[3], c0[0], c0[1]) };
			stj_u32(v30, (lo::<2, 4>(v37)), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			v40 = ld_u32(((fp as u64).wrapping_add(1284)) as *const u8, iota(0), 8);
			v41 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
			v43 = clt_r(v40, v41);
			v44 = and_r(v30, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
				stj_u32(v44, v52, |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				break 'b8;
			}
		} else {
			break 'b8;
		}
	}
	v48 = fla((fp as u64).wrapping_add(1536), 8);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `wv_xvalue`, called.
pub(super) unsafe extern "C" fn i0c05f951b619487b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v71: R<4>;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v22 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v27 = (v22 != 0u64);
		if v27 {
			v30 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v30 as u32), a1), splat(0u32 as u32))));
			v37 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v34), 1);
			v38 = i16adaf3d435adaf1(cx, fp.wrapping_add(12288), v2[0], v2[1], v24, v37[0], v37[1]);
			v39 = ceq_r(v38, splat(0u32 as u32));
			v41 = orr_r(v39, ceq_r(v38, splat(5u32 as u32)));
			v43 = orr_r(v41, ceq_r(v38, splat(6u32 as u32)));
			v45 = orr_r(v43, ceq_r(v38, splat(10u32 as u32)));
			v47 = orr_r(v45, ceq_r(v38, splat(11u32 as u32)));
			v50 = v47;
			break 'b3;
		} else {
			v50 = splat(if v27 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b6: {
		v55 = and_r(v50, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(254u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			v59 = i66e929c059e6b1c9(cx, fp.wrapping_add(10752), v56[0], v56[1], a0, a1[0], a1[1], a2[0], a2[1]);
			(v62, v63) = (v56, v59);
			break 'b6;
		} else {
			(v62, v63) = (v10, splat64(v20 as u64));
			break 'b6;
		}
	}
	'b9: {
		v64 = bic_r(v2, v62);
		v65 = any(&v64);
		if v65 {
			v67 = i42b3c1f3c8ac452a(cx, fp.wrapping_add(10752), v64[0], v64[1], a0, a1[0], a1[1], a2[0], a2[1]);
			v68 = bsl_w(v64, v67, v63);
			v71 = v68;
			break 'b9;
		} else {
			v71 = v63;
			break 'b9;
		}
	}
	return v71;
}

/// `phase_open`, called.
pub(super) unsafe extern "C" fn i0c24e25ac15bf2dd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v13: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v321: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v319: u64;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v275: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v321 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v321 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = icb6f5b9fe7553410(cx, fp.wrapping_add(23552), v13[0], v13[1], a2, a5, 1u32, v319, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = i516e68ba364d2478(cx, fp.wrapping_add(23552), v13[0], v13[1], a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = i516e68ba364d2478(cx, fp.wrapping_add(23552), v13[0], v13[1], a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							v146 = (fp as u64).wrapping_add(20480);
							v147 = (fp as u64).wrapping_add(32256);
							ie6602ad39e268666(cx, fp.wrapping_add(23552), v126[0], v126[1], a0[0], a0[1], a0[2], a0[3], v130[0], v130[1], v146.wrapping_sub(v147));
							break 'b16;
						} else {
							v151 = (fp as u64).wrapping_add(20480);
							v152 = (fp as u64).wrapping_add(32256);
							ifb83bfaadca1cf06(cx, fp.wrapping_add(23552), v126[0], v126[1], v132, v130[0], v130[1], v151.wrapping_sub(v152));
							break 'b16;
						}
					}
					v157 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v158 = lda_u32(v122, v126);
					v159 = lda_u32(v122, v126);
					v160 = iac68457e1027d9d1(cx, fp.wrapping_add(23552), v126[0], v126[1], a0[0], a0[1], a0[2], a0[3], v159[0], v159[1]);
					v162 = lda_u64_o(add64(v160, splat64(336u64 as u64)), v126);
					v163 = lo::<2, 4>(v162);
					v164 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v126, v157);
					v168 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v126, v158);
					v172 = add_r(v81, splat(144u32 as u32));
					v174 = add64(splat64(a2 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v126, cat_w(v163, R([vdupq_n_u32(0); 2])));
					v177 = add_r(v81, splat(4u32 as u32));
					v179 = add64(splat64(a2 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
					v180 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v177), 1);
					{ let i = words2(v177); stj_u32(v126, orr_r(v180, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 20);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					v184 = (fp as u64).wrapping_add(17920);
					v185 = (fp as u64).wrapping_add(33280);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(23552), v93[0], v93[1], a0[0], a0[1], a0[2], a0[3], v184.wrapping_sub(v185));
					break 'b19;
				} else {
					v189 = (fp as u64).wrapping_add(17920);
					v190 = (fp as u64).wrapping_add(33280);
					ie13c54272c833206(cx, fp.wrapping_add(23552), v93[0], v93[1], v140, v189.wrapping_sub(v190));
					break 'b19;
				}
			}
			'b22: {
				v194 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 20);
				v195 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 20)) as *const u32).read_unaligned();
				v196 = i2cf8075ea05b9672(cx, fp.wrapping_add(23552), v93[0], v93[1], a2, a5, 1u32, v81[0], v81[1], v195, true);
				v197 = ceq_r(v196, R([vdupq_n_u32(0); 2]));
				v198 = v197;
				v199 = bic_r(v93, v198);
				v200 = any(&v199);
				if v200 {
					v202 = i2cf8075ea05b9672(cx, fp.wrapping_add(23552), v199[0], v199[1], a2, a5, 1u32, v83[0], v83[1], 0u32, false);
					v204 = bsl_r(v199, ceq_r(v202, R([vdupq_n_u32(0); 2])), v197);
					v207 = v204;
					break 'b22;
				} else {
					v207 = v197;
					break 'b22;
				}
			}
			'b25: {
				v208 = v207;
				v209 = bic_r(v93, v208);
				v210 = any(&v209);
				if v210 {
					v212 = i2cf8075ea05b9672(cx, fp.wrapping_add(23552), v209[0], v209[1], a2, a5, 1u32, v85[0], v85[1], 0u32, false);
					v214 = bsl_r(v209, ceq_r(v212, R([vdupq_n_u32(0); 2])), v207);
					v217 = v214;
					break 'b25;
				} else {
					v217 = v207;
					break 'b25;
				}
			}
			v218 = v217;
			v219 = and_r(v93, v218);
			v220 = orr_r(v92, v219);
			v221 = bic_r(v93, v220);
			v222 = any(&v221);
			if v222 {
				'b30: {
					v224 = lda_u64(v39, v221);
					v226 = lda_u32_o(add64(v224, splat64(12u64 as u64)), v221);
					v227 = cne_r(v226, splat(0u32 as u32));
					v228 = ceq_r(v227, R([vdupq_n_u32(0); 2]));
					v229 = v228;
					v230 = and_r(v221, v229);
					v231 = any(&v230);
					if v231 {
						v234 = (words2(v48)[first(&v230) & 7] as u32);
						v235 = i55f59ecd8f6fafe3(cx, fp.wrapping_add(23552), v230[0], v230[1], a2, a5, 1u32, v81[0], v81[1], v234);
						v237 = bsl_r(v230, ceq_r(v235, R([vdupq_n_u32(0); 2])), v228);
						v240 = v237;
						break 'b30;
					} else {
						v240 = v228;
						break 'b30;
					}
				}
				'b33: {
					v241 = v240;
					v242 = bic_r(v221, v241);
					v243 = any(&v242);
					if v243 {
						v245 = (words2(v49)[first(&v242) & 7] as u32);
						v246 = i55f59ecd8f6fafe3(cx, fp.wrapping_add(23552), v242[0], v242[1], a2, a5, 1u32, v85[0], v85[1], v245);
						v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
						v251 = v248;
						break 'b33;
					} else {
						v251 = v240;
						break 'b33;
					}
				}
				v252 = v251;
				v253 = and_r(v221, v252);
				v254 = orr_r(v220, v253);
				v255 = bic_r(v221, v254);
				v256 = any(&v255);
				if v256 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v264 = a2.wrapping_add(336u64);
						(((v264 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v267 = a2.wrapping_add(344u64);
						(((v267 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v270 = a2.wrapping_add(352u64);
						(((v270 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						if v256 {
							v275 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v275 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v256 {
									v286 = v275.wrapping_add(4u32);
									if v256 {
										if ((v286 < 432u32)) {
											v275 = v286;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v280 = v227;
						v281 = and_r(v255, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words2(v48)[first(&v281) & 7] as u32);
							v295 = i6fdcd8b642208f5a(cx, fp.wrapping_add(23552), v281[0], v281[1], a0[0], a0[1], a0[2], a0[3], a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v254, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 2])))[last(&v300)] as u64));
								v304 = v299;
								break 'b48;
							} else {
								v304 = v299;
								break 'b48;
							}
						} else {
							v304 = v254;
							break 'b48;
						}
					}
					v305 = bic_r(v255, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v305);
						v316 = { let c0: R<4> = cat_w(v314, R([vdupq_n_u32(0); 2])); idd8b07a493d32587(cx, fp.wrapping_add(23552), v305[0], v305[1], a5, a4, c0[0], c0[1], c0[2], c0[3]) };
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
	}
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe extern "C" fn i0c2e997a3c256d19(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i714a28c407b99ab6(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, 3u32);
		v15 = i9a43700f62befa2c(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i0c4256abed1623cf(cx: Cx) {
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
	ib3ec1cdb03617157(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_has_var`, called.
pub(super) unsafe extern "C" fn i0c47f1e0128660e3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v71: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add64(a0, splat64(180u64 as u64));
			v28 = lda_u32(v27, v2);
			v29 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(17408), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v28[0], v28[1], a4[0], a4[1], c0[0], c0[1]) };
			v30 = lda_u32(v27, v2);
			v31 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(17408), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v30[0], v30[1], a4[0], a4[1], c0[0], c0[1]) };
			v32 = i17feb19dd151e172(cx, fp.wrapping_add(9728), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v29[0], v29[1], v29[2], v29[3], v31[0], v31[1], v31[2], v31[3]);
			(v38, v39, v40, v41) = (v2, 0u32, splat(if v15 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v55 = fla((fp as u64).wrapping_add(8704), 8);
							v56 = { let c0: R<2> = splat(v39 as u32); ief193da2587506fd(cx, fp.wrapping_add(9728), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1], v55[0], v55[1], v55[2], v55[3]) };
							v57 = ceq_r(v56, splat(1u32 as u32));
							v58 = v57;
							v59 = and_r(v51, v58);
							v60 = ld64n((fp as u64).wrapping_add(8704) as u64);
							v63 = and_r(v57, eq64(v60, a5));
							v64 = and_r(v51, v63);
							v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v51, v66);
							v68 = any(&v67);
							if v68 {
								v71 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v67, v71, v65, v66);
								continue 'l3;
							} else {
								(v44, v45) = (v66, v65);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v2, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i3cf827938b1bc2d3(cx, fp.wrapping_add(0), v2[0], v2[1], v16, v20, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3]);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `text_len`, called.
pub(super) unsafe extern "C" fn i0c65f1b434f04555(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (fp as u64).wrapping_add(1024);
		v10 = i4d2488cde55c8f23(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i4d2488cde55c8f23(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `text_utf8`, called.
pub(super) unsafe extern "C" fn i0c6a238095ae1bc6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v71 = orr_r(v66, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v92 = orr_r(v87, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v97 = orr_r(v92, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `ch_reads_from`, called.
pub(super) unsafe extern "C" fn i0c6f143c30c4dfdc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `wave_head_window_items_inner`, called.
pub(super) unsafe extern "C" fn i0c7101bcd5c51a9a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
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
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn i0cc5ff8748b5e66a(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i33e456a2ed8d56b3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_kderived`, called.
pub(super) unsafe extern "C" fn i0cc67c00886797a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8_o(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 2]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = i14d488981604bc4a(cx, fp.wrapping_add(8704), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3]);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 2]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = icdf36bcde226934e(cx, fp.wrapping_add(0), v0[0], v0[1], v10, v14, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i0cedd9f1e8f53512(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v39: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v34: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: u32;
	let mut v48: u32;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v49: R<2>;
	let mut v57: u32;
	let mut v60: bool;
	let mut v64: bool;
	let mut v67: bool;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = (a1 != 4294967295u32);
		if v14 {
			v39 = true;
			break 'b3;
		} else {
			v39 = v14;
			break 'b3;
		}
	}
	'b7: {
		if v39 {
			(v16, v17, v18, v19) = (a1, v6, 0u32, v13);
			'l6: loop {
				'b12: {
					v20 = (fp as u64).wrapping_add(9216);
					v21 = (fp as u64).wrapping_add(20992);
					ide13e63d023e53ae(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v16, v20.wrapping_sub(v21));
					v25 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v25)) {
						'b13: {
							if ((a2 < v27)) {
								v48 = v16;
								break 'b13;
							} else {
								v48 = 4294967295u32;
								break 'b13;
							}
						}
						v49 = orr_r(v17, v1);
						(v51, v52, v53) = (v49, v16, v48);
						break 'b12;
					} else {
						(v51, v52, v53) = (v17, v29, v19);
						break 'b12;
					}
				}
				v54 = bic_r(v1, v51);
				v55 = any(&v54);
				if v55 {
					v57 = v18.wrapping_add(1u32);
					if v55 {
						'b20: {
							v60 = (v52 != 4294967295u32);
							if v60 {
								v64 = if any(&v54) { ((v57 < 65u32)) } else { v60 };
								v67 = v64;
								break 'b20;
							} else {
								v67 = v60;
								break 'b20;
							}
						}
						if v67 {
							(v16, v17, v18, v19) = (v52, v51, v57, v53);
							continue 'l6;
						} else {
							(v32, v33) = (v51, v53);
							break 'b7;
						}
					} else {
						(v32, v33) = (v51, v53);
						break 'b7;
					}
				} else {
					(v32, v33) = (v51, v53);
					break 'b7;
				}
			}
		} else {
			(v32, v33) = (v6, v13);
			break 'b7;
		}
	}
	v34 = bic_r(v1, v32);
	return (if any(&v34) { 4294967295u32 } else { v33 });
}

/// `wn_relayout`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0cfd997f9708a376(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: bool;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v71: u64;
	let mut v72: R<2>;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v146: bool;
	let mut v141: u32;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v183: u32;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v194: bool;
	let mut v486: R<2>;
	let mut v201: bool;
	let mut v198: bool;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v337: u32;
	let mut v207: bool;
	let mut v348: u32;
	let mut v340: u32;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v241: R<4>;
	let mut v243: u64;
	let mut v493: u64;
	let mut v244: R<4>;
	let mut v209: u32;
	let mut v210: R<2>;
	let mut v214: u32;
	let mut v215: R<4>;
	let mut v491: u64;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v224: u32;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v462: bool;
	let mut v248: u32;
	let mut v253: i64;
	let mut v256: i64;
	let mut v262: u32;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v269: u32;
	let mut v275: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v282: u32;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: u32;
	let mut v449: u32;
	let mut v374: bool;
	let mut v472: u32;
	let mut v475: u64;
	let mut v479: u64;
	let mut v259: u32;
	let mut v292: u32;
	let mut v452: u32;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v483: u32;
	let mut v300: u32;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v320: u32;
	let mut v417: R<4>;
	let mut v419: u64;
	let mut v496: u64;
	let mut v420: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v381: u32;
	let mut v382: R<4>;
	let mut v494: u64;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<4>;
	let mut v407: u32;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v310: i64;
	let mut v424: u32;
	let mut v429: i64;
	let mut v443: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v440: i64;
	let mut v441: R<4>;
	let mut v329: u32;
	let mut v446: u32;
	'b3: {
		v8 = k;
		v32 = a0.wrapping_add(352u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v34 = (v33 != 0u64);
		v35 = (((v32 as u64)) as *const u64).read_unaligned();
		if ((v35 != 0u64)) {
			v38 = (((v32 as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(7u32);
			v42 = (v40 & ((!7u32)));
			v45 = v42;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	v46 = 384u32.wrapping_add(v45);
	v47 = lda_u32(a1, v8);
	v50 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), v47)), splat(48u32 as u32));
	v51 = lda_u32(a1, v8);
	v55 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), add_r(v51, splat(1u32 as u32)))), splat(8u32 as u32));
	v56 = add64(a1, splat64(4u64 as u64));
	v57 = lda_u32(v56, v8);
	v59 = add_r(splat(64u32 as u32), mul_r(v57, v50));
	v60 = add64(a1, splat64(8u64 as u64));
	v61 = lda_u32(v60, v8);
	v63 = add_r(v59, mul_r(v61, v55));
	v66 = a0.wrapping_add(((v46.wrapping_add(0u32) as u64)));
	v67 = lda_u32(a1, v8);
	(((v66 as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v8)] as u32));
	v71 = a0.wrapping_add(((v46.wrapping_add(4u32) as u64)));
	v72 = lda_u32(v56, v8);
	(((v71 as u64)) as *mut u32).write_unaligned((words2(v72)[last(&v8)] as u32));
	v76 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
	(((v76 as u64)) as *mut u32).write_unaligned(0u32);
	v80 = a0.wrapping_add(((v46.wrapping_add(12u32) as u64)));
	(((v80 as u64)) as *mut u32).write_unaligned(0u32);
	v84 = a0.wrapping_add(((v46.wrapping_add(16u32) as u64)));
	v85 = lda_u32(v60, v8);
	(((v84 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v8)] as u32));
	v89 = a0.wrapping_add(((v46.wrapping_add(20u32) as u64)));
	(((v89 as u64)) as *mut u32).write_unaligned(0u32);
	v93 = a0.wrapping_add(((v46.wrapping_add(24u32) as u64)));
	(((v93 as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(((v46.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(64u32);
	(((a0.wrapping_add(((v46.wrapping_add(32u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v59)[last(&v8)] as u32));
	(((a0.wrapping_add(((v46.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v8)] as u32));
	v109 = a0.wrapping_add(((v46.wrapping_add(40u32) as u64)));
	v111 = lda_u32(add64(a1, splat64(12u64 as u64)), v8);
	(((v109 as u64)) as *mut u32).write_unaligned((words2(v111)[last(&v8)] as u32));
	v115 = a0.wrapping_add(((v46.wrapping_add(44u32) as u64)));
	(((v115 as u64)) as *mut u32).write_unaligned(0u32);
	v119 = a0.wrapping_add(((v46.wrapping_add(48u32) as u64)));
	(((v119 as u64)) as *mut u32).write_unaligned(0u32);
	(v122, v123) = (v8, 0u32);
	'l4: loop {
		'b9: {
			v124 = any(&v122);
			if v124 {
				v126 = lda_u32(v56, v122);
				v128 = clt_r(splat(v123 as u32), v126);
				v129 = and_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					v133 = v46.wrapping_add(64u32);
					v135 = add_r(splat(v133 as u32), mul_r(splat(v123 as u32), v50));
					{ let i = words2(v135); stj_u32(v129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v130 {
						v141 = v123.wrapping_add(1u32);
						(v122, v123) = (v129, v141);
						continue 'l4;
					} else {
						(v144, v145) = (v8, 0u32);
						break 'b9;
					}
				} else {
					(v144, v145) = (v8, 0u32);
					break 'b9;
				}
			} else {
				(v144, v145) = (v8, 0u32);
				break 'b9;
			}
		}
		'l9: loop {
			'b16: {
				v146 = any(&v144);
				if v146 {
					v149 = lda_u32(v60, v144);
					v151 = clt_r(splat(v145 as u32), v149);
					v152 = and_r(v144, v151);
					v153 = any(&v152);
					if v153 {
						v156 = add_r(splat(v46 as u32), v59);
						v158 = add_r(v156, mul_r(splat(v145 as u32), v55));
						{ let i = words2(v158); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v153 {
							v164 = v145.wrapping_add(1u32);
							(v144, v145) = (v152, v164);
							continue 'l9;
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
			'b23: {
				if v34 {
					'b25: {
						v168 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
						v169 = 8u32.wrapping_mul(v168);
						v171 = 8u32.wrapping_add(v169).wrapping_add(48u32);
						v173 = 8u32.wrapping_mul(v168.wrapping_add(1u32));
						v175 = 8u32.wrapping_add(v173).wrapping_add(8u32);
						v176 = a0.wrapping_add(388u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						if ((0u32 < v177)) {
							v183 = 0u32;
							'l24: loop {
								'b32: {
									v185 = (((a0.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
									v186 = 384u32.wrapping_add(v185);
									v188 = v186.wrapping_add(v183.wrapping_mul(v171));
									v191 = (((a0.wrapping_add(((v188 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v191 != 1u32)) {
										break 'b32;
									} else {
										v201 = any(&v8);
										if v201 {
											(v205, v206) = (v8, 0u32);
											'l39: loop {
												'b54: {
													v207 = any(&v205);
													if v207 {
														v234 = lda_u32(a1, v205);
														v236 = clt_r(splat(v206 as u32), v234);
														v237 = and_r(v205, v236);
														v238 = any(&v237);
														if v238 {
															'b67: {
																v241 = fla((fp as u64).wrapping_add(3328), 4);
																v243 = ((v206 as u64)).wrapping_mul(8u64);
																v493 = v243.wrapping_shl(5u64 as u32);
																v244 = add64(v241, splat64(v493 as u64));
																if ((v206 < v168)) {
																	v248 = v188.wrapping_add(8u32);
																	v253 = (((a0.wrapping_add(((v248.wrapping_add(8u32.wrapping_mul(v206)) as u64))) as u64)) as *const i64).read_unaligned();
																	v256 = v253;
																	break 'b67;
																} else {
																	v256 = (0i64 as i64);
																	break 'b67;
																}
															}
															{ let v: R<4> = splat64(v256 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v237, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v237, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
															if v238 {
																v259 = v206.wrapping_add(1u32);
																(v205, v206) = (v237, v259);
																continue 'l39;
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
												'b69: {
													v209 = v46.wrapping_add(64u32);
													v210 = lda_u32(v56, v8);
													v214 = (((a0.wrapping_add(((v188.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v215 = fla((fp as u64).wrapping_add(3328), 4);
													v491 = (fp as u64).wrapping_add(3328);
													v216 = lda_u32(a1, v8);
													v217 = (words2(v210)[first(&v8) & 7] as u32);
													v218 = (words2(v50)[first(&v8) & 7] as u32);
													v219 = (words2(v216)[first(&v8) & 7] as u32);
													v220 = i98c612fa83cc6483(cx, fp.wrapping_add(10752), v8[0], v8[1], a0, v209, v217, v218, v214, v491, v219);
													v221 = (((v76 as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v221.wrapping_add(1u32));
													v224 = (((v80 as u64)) as *const u32).read_unaligned();
													(((v80 as u64)) as *mut u32).write_unaligned(v224.wrapping_add(1u32));
													v228 = v188.wrapping_add(8u32).wrapping_add(v169);
													v229 = add_r(v220, splat(8u32 as u32));
													v230 = lda_u32(a1, v8);
													v232 = add_r(v229, mul_r(splat(8u32 as u32), v230));
													if v201 {
														v262 = 0u32;
														'l68: loop {
															v263 = add_r(v232, splat(v262 as u32));
															v265 = add64(splat64(a0 as u64), cat_w(v263, R([vdupq_n_u32(0); 2])));
															v269 = (((a0.wrapping_add(((v228.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words2(v263); stj_u32(v8, splat(v269 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v201 {
																v292 = v262.wrapping_add(4u32);
																if v201 {
																	if ((v292 < 48u32)) {
																		v262 = v292;
																		continue 'l68;
																	} else {
																		break 'b69;
																	}
																} else {
																	break 'b69;
																}
															} else {
																break 'b69;
															}
														}
													} else {
														break 'b69;
													}
												}
												'b91: {
													v275 = (((a0.wrapping_add(((v228.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
													v279 = (((a0.wrapping_add(((v228.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
													v281 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
													v282 = 384u32.wrapping_add(v281);
													v286 = (((a0.wrapping_add(((v228.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v287 = v282.wrapping_add(v286);
													v288 = (((v115 as u64)) as *const u32).read_unaligned();
													if v201 {
														if ((0u32 < v279)) {
															v300 = 0u32;
															'l99: loop {
																v302 = add_r(add_r(splat(v46 as u32), v63), splat(v288 as u32));
																v303 = 8u32.wrapping_mul(v300);
																v304 = add_r(v302, splat(v303 as u32));
																v306 = add64(splat64(a0 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
																v310 = (((a0.wrapping_add(((v287.wrapping_add(v303) as u64))) as u64)) as *const i64).read_unaligned();
																{ let i = words2(v304); stj_u64(v8, splat64(v310 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v201 {
																	v329 = v300.wrapping_add(1u32);
																	if v201 {
																		if ((v329 < v279)) {
																			v300 = v329;
																			continue 'l99;
																		} else {
																			break 'b91;
																		}
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															}
														} else {
															break 'b91;
														}
													} else {
														break 'b91;
													}
												}
												v313 = add_r(v232, splat(12u32 as u32));
												{ let i = words2(v313); stj_u32(v8, splat(v288 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v317 = 8u32.wrapping_mul(v275);
												(((v115 as u64)) as *mut u32).write_unaligned(v288.wrapping_add(v317));
												v320 = (((v119 as u64)) as *const u32).read_unaligned();
												(((v119 as u64)) as *mut u32).write_unaligned(v320.wrapping_add(v317));
												break 'b32;
											}
										} else {
											break 'b32;
										}
									}
								}
								v198 = any(&v8);
								if v198 {
									v337 = v183.wrapping_add(1u32);
									if v198 {
										v340 = (((v176 as u64)) as *const u32).read_unaligned();
										if ((v337 < v340)) {
											v183 = v337;
											continue 'l24;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
						} else {
							break 'b25;
						}
					}
					v194 = any(&v8);
					if v194 {
						'b42: {
							if v194 {
								v360 = a0.wrapping_add(400u64);
								v361 = (((v360 as u64)) as *const u32).read_unaligned();
								if ((0u32 < v361)) {
									v348 = 0u32;
									'l47: loop {
										'b62: {
											v350 = (((a0.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
											v351 = 384u32.wrapping_add(v350);
											v353 = v351.wrapping_add(v348.wrapping_mul(v175));
											v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
											if ((v356 != 1u32)) {
												break 'b62;
											} else {
												if v194 {
													(v372, v373) = (v8, 0u32);
													'l72: loop {
														'b96: {
															v374 = any(&v372);
															if v374 {
																v410 = lda_u32(a1, v372);
																v412 = cle_r(splat(v373 as u32), v410);
																v413 = and_r(v372, v412);
																v414 = any(&v413);
																if v414 {
																	'b104: {
																		v417 = fla((fp as u64).wrapping_add(3328), 4);
																		v419 = ((v373 as u64)).wrapping_mul(8u64);
																		v496 = v419.wrapping_shl(5u64 as u32);
																		v420 = add64(v417, splat64(v496 as u64));
																		if ((v373 < v168)) {
																			v424 = v353.wrapping_add(8u32);
																			v429 = (((a0.wrapping_add(((v424.wrapping_add(8u32.wrapping_mul(v373)) as u64))) as u64)) as *const i64).read_unaligned();
																			v443 = splat64(v429 as u64);
																			break 'b104;
																		} else {
																			v431 = lda_u32(a1, v413);
																			v433 = ceq_r(splat(v373 as u32), v431);
																			v434 = and_r(v413, v433);
																			v435 = bic_r(v413, v433);
																			v440 = (((base_on(&v434, (a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v169) as u64))) as u64)) as u64)) as *const i64).read_unaligned();
																			v441 = bsl_w(v435, splat64((0i64 as i64) as u64), splat64(v440 as u64));
																			v443 = v441;
																			break 'b104;
																		}
																	}
																	{ let v: R<4> = v443; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v413, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v413, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																	if v414 {
																		v446 = v373.wrapping_add(1u32);
																		(v372, v373) = (v413, v446);
																		continue 'l72;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
														v376 = add_r(splat(v46 as u32), v59);
														v377 = lda_u32(v60, v8);
														v381 = (((a0.wrapping_add(((v353.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v382 = fla((fp as u64).wrapping_add(3328), 4);
														v494 = (fp as u64).wrapping_add(3328);
														v383 = lda_u32(a1, v8);
														v384 = add_r(v383, splat(1u32 as u32));
														v385 = (words2(v376)[first(&v8) & 7] as u32);
														v386 = (words2(v377)[first(&v8) & 7] as u32);
														v387 = (words2(v55)[first(&v8) & 7] as u32);
														v388 = (words2(v384)[first(&v8) & 7] as u32);
														v389 = i98c612fa83cc6483(cx, fp.wrapping_add(10752), v8[0], v8[1], a0, v385, v386, v387, v381, v494, v388);
														v390 = (((v89 as u64)) as *const u32).read_unaligned();
														(((v89 as u64)) as *mut u32).write_unaligned(v390.wrapping_add(1u32));
														v393 = (((v93 as u64)) as *const u32).read_unaligned();
														(((v93 as u64)) as *mut u32).write_unaligned(v393.wrapping_add(1u32));
														v396 = add_r(v389, splat(8u32 as u32));
														v397 = lda_u32(a1, v8);
														v400 = add_r(v396, mul_r(splat(8u32 as u32), add_r(v397, splat(1u32 as u32))));
														v402 = add64(splat64(a0 as u64), cat_w(v400, R([vdupq_n_u32(0); 2])));
														v407 = (((a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v173) as u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(v400); stj_u32(v8, splat(v407 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b62;
													}
												} else {
													break 'b62;
												}
											}
										}
										if v194 {
											v449 = v348.wrapping_add(1u32);
											if v194 {
												v452 = (((v360 as u64)) as *const u32).read_unaligned();
												if ((v449 < v452)) {
													v348 = v449;
													continue 'l47;
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									}
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						}
						if v194 {
							(v460, v461) = (v8, 0u32);
							'l57: loop {
								v462 = any(&v460);
								if v462 {
									v464 = i01aa2c7f45c00bb0(cx, fp.wrapping_add(10752), v460[0], v460[1], a1[0], a1[1], a1[2], a1[3]);
									v467 = clt_r(splat(v461 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v464.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }));
									v468 = and_r(v460, v467);
									v469 = any(&v468);
									if v469 {
										v472 = 8u32.wrapping_mul(v461);
										v475 = a0.wrapping_add(((384u32.wrapping_add(v472) as u64)));
										v479 = (((a0.wrapping_add(((v46.wrapping_add(v472) as u64))) as u64)) as *const u64).read_unaligned();
										(((v475 as u64)) as *mut u64).write_unaligned(v479);
										if v469 {
											v483 = v461.wrapping_add(1u32);
											(v460, v461) = (v468, v483);
											continue 'l57;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			v181 = any(&v8);
			if v181 {
				v486 = i01aa2c7f45c00bb0(cx, fp.wrapping_add(10752), v8[0], v8[1], a1[0], a1[1], a1[2], a1[3]);
				(((v32 as u64)) as *mut u64).write_unaligned((l64(cat_w(v486, R([vdupq_n_u32(0); 2])))[last(&v8)] as u64));
				return ;
			} else {
				return ;
			}
		}
	}
}

