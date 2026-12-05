//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i946a3d3226d15dc3(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: bool;
	let mut v111: bool;
	let mut v44: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v60: bool;
	let mut v114: bool;
	let mut v117: bool;
	let mut v103: u32;
	let mut v61: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v63: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v94: u32;
	let mut v96: bool;
	let mut v64: bool;
	let mut v65: u64;
	let mut v66: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v100: u32;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v167: u32;
	let mut v159: u32;
	let mut v172: u32;
	let mut v215: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v227: u32;
	let mut v207: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v261: u32;
	let mut v238: u32;
	let mut v239: bool;
	let mut v242: bool;
	let mut v264: u64;
	let mut v246: u32;
	let mut v247: u32;
	let mut v251: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						v47 = any(&v4);
						if v47 {
							v49 = v21.wrapping_add(56u64);
							v50 = (((v21 as u64)) as *const u32).read_unaligned();
							v54 = ic4215d0645da25cd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v29, v49.wrapping_add((((v50 as u64)).wrapping_mul(32u64))));
							v55 = (v54 == v24);
							(v58, v59, v60) = (v4, 0u32, v55);
							'l16: loop {
								'b28: {
									v61 = any(&v58);
									if v61 {
										v82 = splat(if ((((v59 < v54)) & v60)) { u32::MAX } else { 0 });
										v83 = and_r(v58, v82);
										v84 = any(&v83);
										if v84 {
											v87 = (((v21 as u64)) as *const u32).read_unaligned();
											v90 = v49.wrapping_add((((v87 as u64)).wrapping_mul(32u64)));
											v94 = (((v90.wrapping_add((((v59 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v96 = if any(&v83) { ((v94 == v59)) } else { v60 };
											if v84 {
												v100 = if any(&v83) { v59.wrapping_add(1u32) } else { v59 };
												(v58, v59, v60) = (v83, v100, v96);
												continue 'l16;
											} else {
												v63 = v96;
												break 'b28;
											}
										} else {
											v63 = v60;
											break 'b28;
										}
									} else {
										v63 = v60;
										break 'b28;
									}
								}
								v64 = (v30 | v63);
								v65 = v21.wrapping_add(36u64);
								v66 = (((v21 as u64)) as *const u32).read_unaligned();
								(((v65.wrapping_add((((v66 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
								v71 = v21.wrapping_add(16u64);
								v72 = (((v21 as u64)) as *const u32).read_unaligned();
								(((v21 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1u32));
								(((v71.wrapping_add((((v72 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v54);
								v43 = v64;
								break 'b9;
							}
						} else {
							v43 = v30;
							break 'b9;
						}
					}
				}
				v44 = any(&v4);
				if v44 {
					v103 = v29.wrapping_add(1u32);
					if v44 {
						if ((v103 < v26)) {
							(v29, v30) = (v103, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b17: {
			v111 = (v24 <= 8u32);
			if v111 {
				v114 = (!v38);
				v117 = v114;
				break 'b17;
			} else {
				v117 = v111;
				break 'b17;
			}
		}
		'b31: {
			v118 = splat(if v117 { u32::MAX } else { 0 });
			v119 = and_r(v4, v118);
			v120 = any(&v119);
			if v120 {
				'b36: {
					if v120 {
						if ((0u32 < v24)) {
							v128 = 0u32;
							'l39: loop {
								v129 = v21.wrapping_add(56u64);
								v130 = (((v21 as u64)) as *const u32).read_unaligned();
								v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
								(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
								if v120 {
									v159 = v128.wrapping_add(1u32);
									if v120 {
										if ((v159 < v24)) {
											v128 = v159;
											continue 'l39;
										} else {
											break 'b36;
										}
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							}
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				v139 = v21.wrapping_add(36u64);
				v140 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
				v145 = v21.wrapping_add(16u64);
				v146 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v21 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
				(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
				break 'b31;
			} else {
				break 'b31;
			}
		}
		'b42: {
			v124 = (cx.fp as u64).wrapping_add(6916);
			v125 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v39 {
				if v27 {
					v167 = 0u32;
					'l45: loop {
						'b56: {
							v172 = (((v20.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v172 & 1u32)) == 0u32)) {
								break 'b56;
							} else {
								if v39 {
									v184 = v21.wrapping_add(36u64);
									v185 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v184.wrapping_add((((v185 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v172);
									v190 = v21.wrapping_add(16u64);
									v191 = (((v21 as u64)) as *const u32).read_unaligned();
									v194 = v190.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
									v195 = v21.wrapping_add(56u64);
									v196 = (((v21 as u64)) as *const u32).read_unaligned();
									v200 = ic4215d0645da25cd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v167, v195.wrapping_add((((v196 as u64)).wrapping_mul(32u64))));
									(((v194 as u64)) as *mut u32).write_unaligned(v200);
									v202 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v202.wrapping_add(1u32));
									break 'b56;
								} else {
									break 'b56;
								}
							}
						}
						if v39 {
							v207 = v167.wrapping_add(1u32);
							if v39 {
								if ((v207 < v26)) {
									v167 = v207;
									continue 'l45;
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
		if v39 {
			'b61: {
				v215 = (cx.fp as u64).wrapping_add(6924);
				(((v215 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v219 = 0u32;
						'l64: loop {
							'b74: {
								v221 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v222 = (v221 != 0u32);
								if v222 {
									v238 = (((v20.wrapping_add(((64u32.wrapping_add(v219.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v239 = (v238 == 32u32);
									v242 = v239;
									break 'b74;
								} else {
									v242 = v222;
									break 'b74;
								}
							}
							'b77: {
								if v242 {
									v246 = 1u32;
									break 'b77;
								} else {
									v246 = 0u32;
									break 'b77;
								}
							}
							v247 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v215 as u64)) as *mut u32).write_unaligned(v247.wrapping_add(v246));
							if v39 {
								v251 = v219.wrapping_add(1u32);
								if v39 {
									if ((v251 < v26)) {
										v219 = v251;
										continue 'l64;
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						}
					} else {
						break 'b61;
					}
				} else {
					break 'b61;
				}
			}
			'b71: {
				v224 = (cx.fp as u64).wrapping_add(6920);
				v225 = (((v215 as u64)) as *const u32).read_unaligned();
				v227 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v227 == 3u32)) {
					v261 = v24;
					break 'b71;
				} else {
					v261 = 0u32;
					break 'b71;
				}
			}
			(((v224 as u64)) as *mut u32).write_unaligned(v225.wrapping_add(v261));
			v264 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v264 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i946e4b38f561b40a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v22); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v24 = ic4fa310eb524cb90(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v2, a0, a2, v20);
	v25 = ic4fa310eb524cb90(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v2, a0, a2, v20);
	v29 = lda_u32(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 2]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 2]))), v64);
						v87 = lo::<2, 4>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v51 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v33);
			v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 2]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94ac3d0476f28de2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i1db9f79a118c6d7e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i1db9f79a118c6d7e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, splat(a1 as u32));
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94c3ca1085d5491e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = iee53156ff1379430(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 2])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<2, 4>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 2]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = ia90e9d7c5d8911ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94e5abe4db27c5c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v197: u32;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v208: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v193: R<2>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u32;
	let mut v219: u64;
	let mut v220: bool;
	let mut v229: u64;
	let mut v230: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v295: u32;
	let mut v299: R<2>;
	let mut v301: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v310: bool;
	let mut v327: R<2>;
	let mut v312: u32;
	let mut v316: R<2>;
	let mut v318: R<4>;
	let mut v323: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = clt_r(v144, splat(v136 as u32));
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b23: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v144), splat(3u32 as u32))));
									v166 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v154, v163), 1);
									v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = i4372547738138374(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										v177 = v176;
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v177);
										v180 = and_r(v166, splat(268435455u32 as u32));
										v182 = bsl_r(v178, add_r(v145, v180), v145);
										v184 = bsl_r(v179, add_r(v146, v180), v146);
										(v187, v188) = (v182, v184);
										break 'b23;
									} else {
										(v187, v188) = (v145, v146);
										break 'b23;
									}
								}
								v189 = bic_r(v154, v124);
								v190 = any(&v189);
								if v190 {
									v193 = bsl_r(v189, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146) = (v189, v193, v187, v188);
									continue 'l13;
								} else {
									(v149, v150) = (v188, v187);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v197 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v197 != 0u32)) {
								v208 = 0u32;
								break 'b28;
							} else {
								v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v204 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v203);
								v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v208 = v206;
								break 'b28;
							}
						}
						v209 = v76.wrapping_add(28u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v210);
						v213 = (((v211.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v214 = 4u32.wrapping_mul(v139);
						v219 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v208 as u32), v149))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v220 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v219);
						if ((!v220)) {
							return ;
						} else {
							if v126 {
								v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v230 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v229);
								if ((!v230)) {
									return ;
								} else {
									if v126 {
										v237 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v238 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v237);
										i910e77ebffe1692a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v238, v136, v140, 5u32);
										v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v242 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										v243 = (((v209 as u64)) as *const u32).read_unaligned();
										v244 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v243);
										v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v247 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										(v250, v251, v252, v253) = (v125, splat(0u32 as u32), splat(v213 as u32), splat(v208 as u32));
										'l37: loop {
											'b42: {
												v254 = any(&v250);
												if v254 {
													v260 = clt_r(v251, splat(v136 as u32));
													v261 = and_r(v250, v260);
													v262 = any(&v261);
													if v262 {
														'b49: {
															v265 = v134.wrapping_add(324u64);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v251), splat(3u32 as u32))));
															v273 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v261, v270), 1);
															v276 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
															v277 = and_r(v261, v276);
															v278 = bic_r(v261, v277);
															v279 = bic_r(v278, v124);
															v280 = any(&v279);
															if v280 {
																'b50: {
																	v283 = i4372547738138374(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v279, v131, v134, v251, v140);
																	v284 = v283;
																	v285 = and_r(v279, v284);
																	v286 = bic_r(v279, v284);
																	v287 = any(&v285);
																	if v287 {
																		v295 = (((v265 as u64)) as *const u32).read_unaligned();
																		v299 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v295 as u32), v251), splat(3u32 as u32))));
																		v301 = add64(splat64(v134 as u64), cat_w(v299, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v299); stj_u32(v285, orr_r(splat(1342177280u32 as u32), v252), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v306 = bsl_r(v285, add_r(v252, and_r(v273, splat(268435455u32 as u32))), v252);
																		v309 = v306;
																		break 'b50;
																	} else {
																		v309 = v252;
																		break 'b50;
																	}
																}
																v310 = any(&v286);
																if v310 {
																	v312 = (((v265 as u64)) as *const u32).read_unaligned();
																	v316 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v312 as u32), v251), splat(3u32 as u32))));
																	v318 = add64(splat64(v134 as u64), cat_w(v316, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v316); stj_u32(v286, orr_r(splat(1342177280u32 as u32), v253), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v323 = bsl_r(v286, add_r(v253, and_r(v273, splat(268435455u32 as u32))), v253);
																	(v290, v291) = (v309, v323);
																	break 'b49;
																} else {
																	(v290, v291) = (v309, v253);
																	break 'b49;
																}
															} else {
																(v290, v291) = (v252, v253);
																break 'b49;
															}
														}
														v292 = bic_r(v261, v124);
														v293 = any(&v292);
														if v293 {
															v327 = bsl_r(v292, add_r(v251, splat(1u32 as u32)), v251);
															(v250, v251, v252, v253) = (v292, v327, v290, v291);
															continue 'l37;
														} else {
															(v256, v257) = (v291, v290);
															break 'b42;
														}
													} else {
														(v256, v257) = (v253, v252);
														break 'b42;
													}
												} else {
													(v256, v257) = (v253, v252);
													break 'b42;
												}
											}
											if v126 {
												(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v125)] as u32));
												(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v257)[last(&v125)] as u32));
												(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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
	}
}

/// `enc_sampled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94eaaac636b2cc13(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `probe_of2`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i95059990c2acfd4a(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	'b3: {
		v1 = k;
		v9 = fla((cx.fp as u64).wrapping_add(6912), 368);
		v10 = fla((cx.fp as u64).wrapping_add(18688), 368);
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat(a1 as u32));
			v18 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v1, 368);
			break 'b3;
		} else {
			if4feecd3ad48b354(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, v11, a1);
			v22 = (cx.fp as u64).wrapping_add(60416);
			cpy(at((cx.fp as u64).wrapping_add(18688), iota(0), 368), [(v22 as u64); 8], &v1, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v1, 368);
	v26 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(7192), 368);
	v29 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(7176), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(7184), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `probe_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i951e916a019b7f22(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `xt_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i952a199107a74bbb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = fla((cx.fp as u64).wrapping_add(8448), 288);
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0) & 7] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0) & 7] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			iea63e1b9cec109b5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		} else {
			idd3b71953ca87462(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		}
	}
	v44 = fla((cx.fp as u64).wrapping_add(17920), 288);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(8448), &v0, 288);
	return ;
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i953714dba7e58224(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v16: R<4>;
	let mut v35: R<4>;
	let mut v40: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v44: R<2>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(v12, a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = cat_w(v12, R([vdupq_n_u32(0); 2]));
					v40 = bsl_w(v31, orr_r(v13, shlv64(v35, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
					if v32 {
						v44 = bsl_r(v31, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v31, v44, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 368);
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 7] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i53a76067d80ae54b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v48 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			} else {
				ic26bc9ce70e386ee(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v52 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			}
		}
		v55 = fla((cx.fp as u64).wrapping_add(18944), 368);
		cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
		return ;
	}
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i95b071e991d80091(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i9b3283cdaa768da2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `rel_create`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i95d3bb28e4b6c833(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v50: R<4>;
	let mut v51: bool;
	let mut v64: u32;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v88: R<2>;
	let mut v92: R<2>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (cx.fp as u64).wrapping_add(2304);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			'l3: loop {
				'b9: {
					if v31 {
						v53 = (((v33 as u64)) as *const u32).read_unaligned();
						if ((v53 < v25)) {
							v57 = (((v33 as u64)) as *const u32).read_unaligned();
							v58 = add_r(v26, splat(v57 as u32));
							{ let i = words2(v58); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								continue 'l3;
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
				'b14: {
					v40 = add_r(v26, splat(0u32 as u32));
					{ let i = words2(v40); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v44 = add_r(v26, splat(208u32 as u32));
					{ let i = words2(v44); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v50 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
					v51 = (a5 == 4294967295u32);
					if v51 {
						v71 = 0u32;
						break 'b14;
					} else {
						v71 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words2(v26); stj_u16(v30, splat(((v71 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v74 = add_r(v26, splat(32u32 as u32));
					v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
					if v51 {
						v80 = 0u32;
						break 'b17;
					} else {
						v80 = 1u32;
						break 'b17;
					}
				}
				{ let i = words2(v74); stj_u32(v30, splat(v80 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v82 = add_r(v26, splat(40u32 as u32));
				v83 = add_r(v26, splat(256u32 as u32));
				v84 = i8e1b34ae76dd5331(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i12fd8080b015acc9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v82, v83, a3, a4, v84);
				core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
				(((v33 as u64)) as *mut u32).write_unaligned(4u32);
				v88 = add_r(v26, splat(72u32 as u32));
				i12fd8080b015acc9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v92 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v92;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `wv_fits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9610e2e2877a6974(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v39: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = add_r(a5, splat(12u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
		v25 = and_r(v24, splat(255u32 as u32));
		v26 = add_r(a5, splat(8u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v26), 1);
		v30 = i6a24fd94cfdaaee9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v25, a6);
		v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44) = (v34, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v33);
			'l3: loop {
				'b9: {
					v45 = any(&v41);
					if v45 {
						v53 = clt_r(v42, v29);
						v54 = and_r(v41, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42))));
								v63 = add64(splat64(a0 as u64), cat_w(v61, R([vdupq_n_u32(0); 2])));
								v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v54, v61), 1);
								v66 = ceq_r(v64, splat(3u32 as u32));
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v71 = ibb6c685cae6970eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, v25, a6, v42);
									v72 = add_r(v61, splat(4u32 as u32));
									v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
									v78 = ibb6c685cae6970eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, v25, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v75.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v80 = ne64(v71, v78);
									v81 = and_r(v67, v80);
									v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v43);
									v83 = orr_r(v44, v81);
									v84 = bic_r(v67, v83);
									(v87, v88, v89) = (v84, v83, v82);
									break 'b12;
								} else {
									(v87, v88, v89) = (v10, v44, v43);
									break 'b12;
								}
							}
							'b17: {
								v90 = bic_r(v54, v87);
								v91 = bic_r(v90, v88);
								v92 = any(&v91);
								if v92 {
									'b18: {
										v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v91, v61), 1);
										v95 = ceq_r(v94, splat(2u32 as u32));
										v97 = orr_r(v95, ceq_r(v94, splat(4u32 as u32)));
										v99 = orr_r(v97, ceq_r(v94, splat(5u32 as u32)));
										v100 = v99;
										v101 = and_r(v91, v100);
										v102 = any(&v101);
										if v102 {
											v110 = ibb6c685cae6970eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v101, a0, a1, a2, v25, a6, v42);
											v111 = i39501e95d467e2cd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v101, a0, a1, a2, a3, a4, v61);
											v113 = bsl_r(v101, ne64(v110, v111), v99);
											v116 = v113;
											break 'b18;
										} else {
											v116 = v99;
											break 'b18;
										}
									}
									v117 = v116;
									v118 = and_r(v91, v117);
									v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v89);
									v120 = orr_r(v88, v118);
									(v105, v106) = (v120, v119);
									break 'b17;
								} else {
									(v105, v106) = (v88, v89);
									break 'b17;
								}
							}
							v107 = bic_r(v54, v105);
							v108 = any(&v107);
							if v108 {
								v123 = bsl_r(v107, add_r(v42, splat(1u32 as u32)), v42);
								(v41, v42, v43, v44) = (v107, v123, v106, v105);
								continue 'l3;
							} else {
								(v47, v48) = (v105, v106);
								break 'b9;
							}
						} else {
							(v47, v48) = (v44, v43);
							break 'b9;
						}
					} else {
						(v47, v48) = (v44, v43);
						break 'b9;
					}
				}
				v49 = bic_r(v34, v47);
				v50 = bsl_r(v49, splat(if true { u32::MAX } else { 0 }), v48);
				v39 = v50;
				break 'b4;
			}
		} else {
			v39 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v39;
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i961a727e8d3c3c24(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (cx.fp as u64).wrapping_add(19968);
				v116 = (cx.fp as u64).wrapping_add(26880);
				i443323066e469969(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v62, v65, false);
				v118 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
				core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
				v121 = (cx.fp as u64).wrapping_add(33792);
				v122 = v62.wrapping_add(4u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v123);
				v125 = (cx.fp as u64).wrapping_add(20180);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = (cx.fp as u64).wrapping_add(35840);
				i6f2528b792f47472(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v124, v126);
				v129 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
				core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
				v132 = (((v122 as u64)) as *const u32).read_unaligned();
				v133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v132);
				v134 = (cx.fp as u64).wrapping_add(38144);
				v136 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v136);
				v138 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v121 as u64) as *const u8, (v138 as u64) as *mut u8, 64);
				v140 = (((v138 as u64)) as *const u64).read_unaligned();
				v142 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = (cx.fp as u64).wrapping_add(41472);
				i6776d19da9d8fab1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v137, v115, v142);
				v145 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 104);
				core::ptr::copy((v143 as u64) as *const u8, (v134 as u64) as *mut u8, 104);
				v148 = (cx.fp as u64).wrapping_add(44800);
				i107bc18193a33f7e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v115, v121, v133, v134);
				v150 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 360);
				i9d5ba971e64dfaf8(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v148, v133, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96205ce99e86d084(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v114 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i631c46d01b5fcbed(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla((cx.fp as u64).wrapping_add(49152), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(49152), &v101, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla((cx.fp as u64).wrapping_add(20100), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
			v124 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = id06cf60fa616db22(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 2])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 2]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					i709494c71b68b5eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla((cx.fp as u64).wrapping_add(29440), 144);
					i631c46d01b5fcbed(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(49152), &v136, 144);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(29440), &v136, 144);
					v145 = fla((cx.fp as u64).wrapping_add(20084), 144);
					v146 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
					v149 = fla((cx.fp as u64).wrapping_add(20072), 144);
					v150 = ld_u32(((cx.fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
					{ let i = words2(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
					v156 = fla((cx.fp as u64).wrapping_add(20064), 144);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
					{ let i = words2(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words2(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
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
				v177 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 2])));
				v181 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				{ let i = words2(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
				v187 = fla((cx.fp as u64).wrapping_add(20080), 144);
				v188 = ld_u32(((cx.fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
				{ let i = words2(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla((cx.fp as u64).wrapping_add(20096), 144);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
				{ let i = words2(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words2(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i967422af76448f41(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i114b6d2db3fa89f9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i98d1419ae23831b8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i621736c8b4ff6a2b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 2u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(536870912u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9683be92c86561d9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: i64;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v164: u32;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = if71a53dbef49da36(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i628166e584030161(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v147 = v136.wrapping_add((((((((((((((((v137 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v149 = { let a = [(v147 as u64); 8]; let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v149)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<2, 4>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<2, 4>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<2, 4>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words2(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words2(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words2(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words2(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words2(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<2, 4>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9698d8e1aa834c93(cx: Cx) {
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
	ib1ead3dbd92ff3cf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96f23cd4db2f8843(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: u64;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<4>;
	let mut v73: u32;
	let mut v74: R<4>;
	let mut v75: u32;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v95: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	v6 = k;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), l64(a0), &v6, 176);
	v20 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v22 as u32));
	{ let i = words2(iota(0)); stj_u64(v6, add64(v23, splat64(432u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v27 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v30 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v29 as u32));
		{ let i = words2(iota(0)); stj_u64(v6, v30, |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v33 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v33, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v37 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v37 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v40 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v42 = lda_u32(add64(v40, splat64(336u64 as u64)), v6);
		v44 = lda_u32(add64(v40, splat64(332u64 as u64)), v6);
		v46 = clt_r(v42, v44);
		v47 = bic_r(v6, v46);
		{ let i = words2(iota(0)); stj_u32(v6, bsl_r(v47, v44, v42), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v50 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v54 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		v57 = (cx.fp as u64).wrapping_add(13312);
		core::ptr::copy((a2 as u64) as *const u8, (v57 as u64) as *mut u8, 20);
		v59 = fla((cx.fp as u64).wrapping_add(6576), 216);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v61 = fla((cx.fp as u64).wrapping_add(6600), 216);
		v62 = (((v57 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6604), 216);
		v65 = (cx.fp as u64).wrapping_add(13316);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v66 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v68 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v69 = (cx.fp as u64).wrapping_add(13320);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v73 = (((v57 as u64)) as *const u32).read_unaligned();
		v74 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v73 as u32));
		v75 = (((v57 as u64)) as *const u32).read_unaligned();
		v76 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v75 as u32));
		v78 = lda_u32(add64(v76, splat64(328u64 as u64)), v6);
		v80 = ceq_r(v78, splat(810440018u32 as u32));
		v81 = bic_r(v6, v80);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v74, cat_w(bsl_r(v81, splat(432u32 as u32), splat(344u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v86 = fla((cx.fp as u64).wrapping_add(6612), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v88 = (((v57 as u64)) as *const u32).read_unaligned();
		(v90, v91, v92) = (v6, 0u32, splat(v88 as u32));
		'l3: loop {
			'b8: {
				v93 = any(&v90);
				if v93 {
					v98 = (((v65 as u64)) as *const u32).read_unaligned();
					v100 = splat(if ((v91 < v98)) { u32::MAX } else { 0 });
					v101 = and_r(v90, v100);
					v102 = any(&v101);
					if v102 {
						'b11: {
							v105 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v106 = fla((cx.fp as u64).wrapping_add(17152), 80);
							v107 = (l64(a0)[first(&v101) & 7] as u64);
							v109 = eq64(a0, splat64(v107 as u64));
							v110 = bic_r(v101, v109);
							v111 = any(&v110);
							if v111 {
								idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, a0, v92);
								v115 = fla((cx.fp as u64).wrapping_add(35840), 80);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
								break 'b11;
							} else {
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v107, v92);
								v119 = fla((cx.fp as u64).wrapping_add(35840), 80);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v101, 80);
						v123 = fla((cx.fp as u64).wrapping_add(14640), 80);
						v124 = ld_u32(((cx.fp as u64).wrapping_add(14640)) as *const u8, iota(0), 80);
						v125 = fla((cx.fp as u64).wrapping_add(14636), 80);
						v126 = ld_u32(((cx.fp as u64).wrapping_add(14636)) as *const u8, iota(0), 80);
						v127 = sub_r(v124, v126);
						v128 = i73dc42a164bd9452(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v105);
						v129 = add_r(v127, v128);
						v130 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
						{ let i = words2(iota(0)); stj_u32(v101, add_r(v130, v129), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
						v133 = fla((cx.fp as u64).wrapping_add(14644), 80);
						v134 = ld_u32(((cx.fp as u64).wrapping_add(14644)) as *const u8, iota(0), 80);
						v135 = bsl_r(v101, v134, v92);
						if v102 {
							v138 = if any(&v101) { v91.wrapping_add(1u32) } else { v91 };
							(v90, v91, v92) = (v101, v138, v135);
							continue 'l3;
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
			v95 = fla((cx.fp as u64).wrapping_add(19968), 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
			return ;
		}
	}
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i972842a6d67f6978(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		ibd7d01755ca5c360(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i6417874b18d58fa8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i5b9bac7945e80f80(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9780f4890636c491(cx: Cx) {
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
	i961a727e8d3c3c24(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

