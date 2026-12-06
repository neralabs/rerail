//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i810b7efbb00caf59(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 2]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `sk_byte`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i815f24177b7fec2a(cx: Cx, k: R<2>, a0: u64) -> u8 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8160bd73ae402145(cx: Cx, k: R<2>, a0: u32, a1: R<4>, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v41: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v66: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(7));
	v15 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-3))));
	v16 = a3.checked_div(8u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<2, 4>(v18);
			v21 = (v19 & 7u32);
			v22 = { let v = words2(v20); let l = words2(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v25 = { let v = words2((lo::<2, 4>(shr64(v18, (32u64 as u32) % 64)))); let l = words2(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 8u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v68); stj_u32(v63, (lo::<2, 4>(v41)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v74); stj_u32(v63, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8173d0030edb44bd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = icc675475d89395b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81a209ee110aa96a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81ced67ee9776f7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8201f3a8107350d9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i827cc3404ce041d4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v2 = k;
		v18 = add64(a0, splat64(224u64 as u64));
		v19 = lda_u64(v18, v2);
		v20 = eq64(v19, splat64((0i64 as i64) as u64));
		v21 = v20;
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			v26 = lda_u64(add64(a0, splat64(24u64 as u64)), v22);
			v27 = add64(a0, splat64(8u64 as u64));
			v28 = lda_u64(v27, v22);
			v29 = add64(a0, splat64(40u64 as u64));
			v30 = lda_u64(v27, v22);
			v31 = ie98e962600592e09(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v22, v28, v29, v30, a1);
			v36 = lda_u32(add64(v26, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v22);
			v39 = bsl_r(v22, cne_r(and_r(v36, splat(65535u32 as u32)), splat(18u32 as u32)), v20);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v20;
			break 'b3;
		}
	}
	'b8: {
		v43 = v42;
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v48 = i3ef55d552a5d345f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, 2u32);
				v49 = cne_r(v48, splat(4294967295u32 as u32));
				v50 = v49;
				v51 = and_r(v45, v50);
				v52 = any(&v51);
				if v52 {
					v58 = lda_u64(add64(a0, splat64(16u64 as u64)), v51);
					v63 = lda_u32(add64(v58, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 2]))), v51);
					v64 = cat_w(v63, R([vdupq_n_u32(0); 2]));
					v65 = lda_u64(v18, v51);
					v67 = bsl_r(v51, eq64(v64, v65), v49);
					v70 = v67;
					break 'b9;
				} else {
					v70 = v49;
					break 'b9;
				}
			}
			v71 = bsl_r(v45, v70, splat(if false { u32::MAX } else { 0 }));
			v55 = v71;
			break 'b8;
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v55;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82801e6c6c998413(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i11263d6dc3e0539a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82956a2cc830246d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: u32;
	let mut v36: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v40: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v55: u32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v78: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v193: u32;
	let mut v110: u32;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v117: bool;
	let mut v185: u32;
	let mut v135: bool;
	let mut v119: u32;
	let mut v129: bool;
	let mut v123: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: u32;
	let mut v146: u32;
	let mut v147: bool;
	let mut v150: bool;
	let mut v181: bool;
	let mut v182: R<2>;
	let mut v155: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: u32;
	let mut v170: bool;
	let mut v174: bool;
	let mut v177: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(48u32);
		v22 = (0u32 < v20);
		if v22 {
			(v24, v25) = (v21, 0u32);
			'l3: loop {
				v29 = (((a0.wrapping_add(((v24.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v33 = v24.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))));
				v34 = any(&v3);
				if v34 {
					v44 = v25.wrapping_add(1u32);
					if v34 {
						if ((v44 < v20)) {
							(v24, v25) = (v33, v44);
							continue 'l3;
						} else {
							v36 = v33;
							break 'b4;
						}
					} else {
						v36 = v33;
						break 'b4;
					}
				} else {
					v36 = v33;
					break 'b4;
				}
			}
		} else {
			v36 = v21;
			break 'b4;
		}
	}
	'b12: {
		v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v22 {
			(v52, v53, v54, v55) = (v21, v10, v16, 0u32);
			'l11: loop {
				'b18: {
					v58 = (((a0.wrapping_add(((v52 as u64))) as u64)) as *const u32).read_unaligned();
					v62 = (((a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v62)) {
						(v72, v73, v74) = (0u32, v53, v54);
						'l17: loop {
							'b35: {
								'b25: {
									v78 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v72))));
									v80 = a0.wrapping_add(((v78 as u64)));
									v81 = (((v80 as u64)) as *const u32).read_unaligned();
									if ((v81 == 6u32)) {
										'b28: {
											if ((v58 == 1u32)) {
												break 'b28;
											} else {
												if ((v58 == 2u32)) {
													break 'b28;
												} else {
													break 'b25;
												}
											}
										}
										v100 = orr_r(v73, v3);
										(v95, v96) = (v100, true);
										break 'b35;
									} else {
										break 'b25;
									}
								}
								v110 = (((v80 as u64)) as *const u32).read_unaligned();
								if ((v110 != 1u32)) {
									(v95, v96) = (v73, v74);
									break 'b35;
								} else {
									if ((v58 == 9u32)) {
										(v95, v96) = (v73, v74);
										break 'b35;
									} else {
										'b44: {
											v117 = (0u32 < v40);
											if v117 {
												v135 = true;
												break 'b44;
											} else {
												v135 = v117;
												break 'b44;
											}
										}
										'b50: {
											if v135 {
												v119 = 0u32;
												'l49: loop {
													'b55: {
														v123 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))));
														v126 = (((a0.wrapping_add(((v123 as u64))) as u64)) as *const u32).read_unaligned();
														v127 = (v126 == 2u32);
														if v127 {
															v142 = (((a0.wrapping_add(((v123.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v146 = (((a0.wrapping_add(((v78.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v147 = (v142 == v146);
															v150 = v147;
															break 'b55;
														} else {
															v150 = v127;
															break 'b55;
														}
													}
													'b58: {
														if v150 {
															v155 = (((a0.wrapping_add(((v123.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v159 = (((a0.wrapping_add(((v78.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v160 = (v155 == v159);
															v163 = v160;
															break 'b58;
														} else {
															v163 = v150;
															break 'b58;
														}
													}
													v164 = bic_r(v3, v73);
													v165 = any(&v164);
													if v165 {
														v167 = v119.wrapping_add(1u32);
														if v165 {
															'b65: {
																v170 = (v167 < v40);
																if v170 {
																	v174 = if any(&v164) { ((!v163)) } else { v170 };
																	v177 = v174;
																	break 'b65;
																} else {
																	v177 = v170;
																	break 'b65;
																}
															}
															if v177 {
																v119 = v167;
																continue 'l49;
															} else {
																v129 = v163;
																break 'b50;
															}
														} else {
															v129 = v163;
															break 'b50;
														}
													} else {
														v129 = v163;
														break 'b50;
													}
												}
											} else {
												v129 = false;
												break 'b50;
											}
										}
										v130 = bic_r(v3, v73);
										if ((!v129)) {
											v181 = if any(&v130) { true } else { v74 };
											v182 = orr_r(v73, v130);
											(v95, v96) = (v182, v181);
											break 'b35;
										} else {
											(v95, v96) = (v73, v74);
											break 'b35;
										}
									}
								}
							}
							v97 = bic_r(v3, v95);
							v98 = any(&v97);
							if v98 {
								v185 = v72.wrapping_add(1u32);
								if v98 {
									if ((v185 < v62)) {
										(v72, v73, v74) = (v185, v95, v96);
										continue 'l17;
									} else {
										(v84, v85) = (v95, v96);
										break 'b18;
									}
								} else {
									(v84, v85) = (v95, v96);
									break 'b18;
								}
							} else {
								(v84, v85) = (v95, v96);
								break 'b18;
							}
						}
					} else {
						(v84, v85) = (v53, v54);
						break 'b18;
					}
				}
				v89 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62))));
				v90 = bic_r(v3, v84);
				v91 = any(&v90);
				if v91 {
					v193 = v55.wrapping_add(1u32);
					if v91 {
						if ((v193 < v20)) {
							(v52, v53, v54, v55) = (v89, v84, v85, v193);
							continue 'l11;
						} else {
							(v65, v66) = (v84, v85);
							break 'b12;
						}
					} else {
						(v65, v66) = (v84, v85);
						break 'b12;
					}
				} else {
					(v65, v66) = (v84, v85);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v16);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82f6b4923017ed0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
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
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83458cc417ae8456(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i4c7506acf17ed8a3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i3658289e038a678f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					v43 = 0u32;
					'l9: loop {
						v44 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v46 = ((v43 as u64)).wrapping_mul(8u64);
						v47 = add64(v44, splat64(v46 as u64));
						v48 = 11u32.wrapping_add(v43);
						v49 = i3658289e038a678f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v50 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v49);
						v52 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v54 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v50, splat(a4 as u32), splat(v48 as u32));
						{ let i = words2(iota(0)); stj_u64(v36, v54, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v77 = v43.wrapping_add(1u32);
							if v37 {
								if ((v77 < 4u32)) {
									v43 = v77;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v60 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v60), 1);
			v64 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v65 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v66 = i6cb08620cb216291(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v63, v64, v65);
			v68 = ceq_r(v66, R([vdupq_n_u32(0); 2]));
			v69 = and_r(v36, v68);
			v70 = bsl_w(v69, splat64((0i64 as i64) as u64), v35);
			v71 = orr_r(v34, v69);
			v72 = bic_r(v36, v71);
			v73 = any(&v72);
			if v73 {
				v85 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v86 = iad08665a72842e74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a0, v85);
				v87 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v88 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v92 = lda_u32(add64(v86, cat_w(add_r(v88, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
				v94 = bsl_w(v72, cat_w(v92, R([vdupq_n_u32(0); 2])), v70);
				v41 = v94;
				break 'b8;
			} else {
				v41 = v70;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `probe_built`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i837e99070dba3551(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i9d9b7c2a51bb7645(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(7168), 80);
								v51 = fla((cx.fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v35);
									v60 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v52, v35);
									v64 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = ie44ad5eb2e8af989(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i839fe111697bf98a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83bb791a6b244748(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6d7f91bd425486b5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = lo::<2, 4>(v16);
			v19 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
			v24 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, splat(a5 as u32));
			ic041f2d46667f501(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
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

/// `probe_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84282f58cd20c0fb(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v60: i32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: i64;
	let mut v93: bool;
	let mut v96: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v127: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: bool;
	let mut v146: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v106: u64;
	let mut v110: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: u32;
	let mut v175: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v114: R<2>;
	let mut v120: R<2>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v219: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v215: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v223: bool;
	let mut v301: u32;
	let mut v302: u32;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: i32;
	let mut v251: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v247: u64;
	let mut v257: u32;
	let mut v258: i64;
	let mut v260: i64;
	let mut v262: bool;
	let mut v265: bool;
	let mut v270: R<2>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v298: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v25 = 0u32;
	(v33, v34) = (v4, v25);
	'l1: loop {
		'b4: {
			v35 = a0.wrapping_add(320u64);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 3u32);
			if v37 {
				v69 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
				v70 = (v69 != 0u32);
				v73 = v70;
				break 'b4;
			} else {
				v73 = v37;
				break 'b4;
			}
		}
		'b8: {
			if v73 {
				(v39, v40) = (v33, v34);
				'l7: loop {
					'b13: {
						v41 = a0.wrapping_add(328u64);
						v42 = (((v41 as u64)) as *const u32).read_unaligned();
						v43 = v42.wrapping_sub(1u32);
						v44 = a0.wrapping_add(184u64);
						v46 = (((v44.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v47 = v46.wrapping_add(v43);
						v48 = (((v44 as u64)) as *const u64).read_unaligned();
						v50 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v56 = (((v48.wrapping_add(((v50.wrapping_add(((4u32.wrapping_mul(v43) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v41 as u64)) as *mut u32).write_unaligned(v56);
						v59 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v60 = id1e68ead916645fb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (cx.fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v83, v47, v89);
									v92 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
									v93 = (v90 >= v92);
									v96 = v93;
									break 'b21;
								} else {
									v96 = v87;
									break 'b21;
								}
							}
							if v96 {
								(v77, v78) = (v39, v40);
								break 'b13;
							} else {
								v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
								v103 = i48c28389fdf267c8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v117 = orr_r(v39, v2);
									(v77, v78) = (v117, v47);
									break 'b13;
								} else {
									v110 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v110 != 0u64)) {
										{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v77, v78) = (v39, v40);
										break 'b13;
									} else {
										(v77, v78) = (v39, v40);
										break 'b13;
									}
								}
							}
						}
					}
					v79 = bic_r(v2, v77);
					v80 = any(&v79);
					if v80 {
						'b34: {
							v123 = (((v35 as u64)) as *const u32).read_unaligned();
							v124 = (v123 == 3u32);
							if v124 {
								v127 = (((v41 as u64)) as *const u32).read_unaligned();
								v129 = if any(&v79) { ((v127 != 0u32)) } else { v124 };
								v132 = v129;
								break 'b34;
							} else {
								v132 = v124;
								break 'b34;
							}
						}
						if v132 {
							(v39, v40) = (v77, v78);
							continue 'l7;
						} else {
							(v63, v64) = (v77, v78);
							break 'b8;
						}
					} else {
						(v63, v64) = (v77, v78);
						break 'b8;
					}
				}
			} else {
				(v63, v64) = (v33, v34);
				break 'b8;
			}
		}
		'b18: {
			v65 = bic_r(v2, v63);
			v66 = any(&v65);
			if v66 {
				'b24: {
					if v66 {
						v154 = a0.wrapping_add(328u64);
						v155 = (((v154 as u64)) as *const u32).read_unaligned();
						v156 = a0.wrapping_add(332u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						if ((v155 < v157)) {
							(v143, v144, v145) = (v65, v64, v63);
							'l31: loop {
								'b47: {
									v146 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
									if ((v146 == 1u32)) {
										v169 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
										v171 = (((base_on(&v143, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v172 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
										v173 = i15e823d6cb53f30d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v169, 0u32, v171, v172);
										v178 = v173;
										break 'b47;
									} else {
										v175 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v175 == 4u32)) {
											v187 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
											v189 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v191 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v196 = (((base_on(&v143, (v189.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v178 = v196;
											break 'b47;
										} else {
											v198 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v198 == 5u32)) {
												v201 = a0.wrapping_add(184u64);
												v203 = (((base_on(&v143, (v201.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
												v205 = (((base_on(&v143, (v201.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
												v207 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = v205.wrapping_add(((v207 as u64)));
												v210 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v211 = ib16e67b0c3fc5fb8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v209, v210);
												v213 = v203.wrapping_add(((v211 as u32)));
												v178 = v213;
												break 'b47;
											} else {
												v215 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v178 = v215;
												break 'b47;
											}
										}
									}
								}
								'b57: {
									v179 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
									if any(&v143) { (((v154 as u64)) as *mut u32).write_unaligned(v179.wrapping_add(1u32)); }
									v182 = a0.wrapping_add(184u64);
									v184 = (((base_on(&v143, (v182.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v178 < v184)) {
										(v163, v164) = (v145, v144);
										break 'b57;
									} else {
										v219 = (((base_on(&v143, (v182.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v178 >= v219)) {
											(v163, v164) = (v145, v144);
											break 'b57;
										} else {
											v223 = any(&v143);
											if v223 {
												'b70: {
													v225 = (((v35 as u64)) as *const u32).read_unaligned();
													if ((v225 == 0u32)) {
														v230 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v231 = id1e68ead916645fb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v182, v178, v230);
														if ((v231 != (0i64 as i32))) {
															v235 = (((v156 as u64)) as *const u32).read_unaligned();
															(((v154 as u64)) as *mut u32).write_unaligned(v235);
															(v163, v164) = (v145, v144);
															break 'b57;
														} else {
															break 'b70;
														}
													} else {
														break 'b70;
													}
												}
												if v223 {
													'b75: {
														v241 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
														v242 = id1e68ead916645fb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (cx.fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v143, v251, v178, v257);
																	v260 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																	v262 = if any(&v143) { ((v258 >= v260)) } else { v255 };
																	v265 = v262;
																	break 'b80;
																} else {
																	v265 = v255;
																	break 'b80;
																}
															}
															if v265 {
																break 'b75;
															} else {
																if v223 {
																	v274 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
																	v276 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
																	v277 = i48c28389fdf267c8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				break 'b91;
																			} else {
																				break 'b91;
																			}
																		}
																		v289 = if any(&v143) { v178 } else { v144 };
																		v290 = orr_r(v145, v143);
																		(v163, v164) = (v290, v289);
																		break 'b57;
																	} else {
																		if v223 {
																			v293 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v293 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			} else {
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			}
																		} else {
																			(v163, v164) = (v145, v144);
																			break 'b57;
																		}
																	}
																} else {
																	(v163, v164) = (v145, v144);
																	break 'b57;
																}
															}
														}
													}
													v247 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
													if ((v247 != 0u64)) {
														{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														(v163, v164) = (v145, v144);
														break 'b57;
													} else {
														(v163, v164) = (v145, v144);
														break 'b57;
													}
												} else {
													(v163, v164) = (v145, v144);
													break 'b57;
												}
											} else {
												(v163, v164) = (v145, v144);
												break 'b57;
											}
										}
									}
								}
								v165 = bic_r(v143, v163);
								v166 = any(&v165);
								if v166 {
									v301 = (((v154 as u64)) as *const u32).read_unaligned();
									v302 = (((v156 as u64)) as *const u32).read_unaligned();
									if ((v301 < v302)) {
										(v143, v144, v145) = (v165, v164, v163);
										continue 'l31;
									} else {
										(v149, v150) = (v163, v164);
										break 'b24;
									}
								} else {
									(v149, v150) = (v163, v164);
									break 'b24;
								}
							}
						} else {
							(v149, v150) = (v63, v64);
							break 'b24;
						}
					} else {
						(v149, v150) = (v63, v64);
						break 'b24;
					}
				}
				v151 = bic_r(v65, v149);
				v152 = any(&v151);
				if v152 {
					v308 = a0.wrapping_add(316u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					if ((v309 == 4294967295u32)) {
						v313 = if any(&v151) { 4294967295u32 } else { v150 };
						v314 = orr_r(v149, v151);
						(v138, v139) = (v314, v313);
						break 'b18;
					} else {
						if v152 {
							v317 = (((v308 as u64)) as *const u32).read_unaligned();
							i7a0ad4542259aa0f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v151, a0, v317);
							(v138, v139) = (v149, v150);
							break 'b18;
						} else {
							(v138, v139) = (v149, v150);
							break 'b18;
						}
					}
				} else {
					(v138, v139) = (v149, v150);
					break 'b18;
				}
			} else {
				(v138, v139) = (v63, v64);
				break 'b18;
			}
		}
		v140 = bic_r(v2, v138);
		v141 = any(&v140);
		if v141 {
			(v33, v34) = (v138, v139);
			continue 'l1;
		} else {
			return v139;
		}
	}
}

/// `wv_map_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i842cbfbadc4959c0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v31: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i4cae9a92fc3d9e9c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 2]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = ib46585b17c93ed6f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i847e4762c18d3620(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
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
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = ia360491dff90ebd2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v0, v18);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(220u64 as u64)), v28);
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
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
							v67 = i079925ed8735cb69(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v52, v66, splat(v22 as u32));
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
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

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i848474b259040ce7(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let p = ((cx.fp as u64).wrapping_add(2048)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v1.0[r], v.0[r], o)); } }
		v17 = i4924b5dc8dfb5a88(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let p = ((cx.fp as u64).wrapping_add(2048)) as *mut u32; let v: R<2> = v18; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v1.0[r], v.0[r], o)); } }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words2(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		{ let i = words2(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i4924b5dc8dfb5a88(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let p = ((cx.fp as u64).wrapping_add(2048)) as *mut u32; let v: R<2> = v30; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v1.0[r], v.0[r], o)); } }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i4924b5dc8dfb5a88(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				{ let i = words2(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84be6b88e3cd7fe1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i42fa17ad88287303(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84d4cbb8a2eff899(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i2b11162b33ac0135(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `ch_fn_state`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85034cc849364225(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<4>, a9: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v126: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	v3 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = false;
	sta_u32(a8, v3, splat(0u32 as u32));
	sta_u32(a9, v3, splat(0u32 as u32));
	(v25, v26, v27, v28) = (v3, 0u32, splat(if v21 { u32::MAX } else { 0 }), v15);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = clt_r(splat(v26 as u32), a7);
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = i0b7c15609f2d5901(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v38, a0, a1, a4, a5, a6, splat(v26 as u32));
						v43 = fla((cx.fp as u64).wrapping_add(9728), 8);
						{ let o = ld64n((cx.fp as u64).wrapping_add(9728) as u64); st64n((cx.fp as u64).wrapping_add(9728) as u64, bsl_w(v38, splat64((0i64 as i64) as u64), o)); }
						v46 = ceq_r(v42, splat(4294967295u32 as u32));
						v47 = bic_r(v38, v46);
						v48 = any(&v47);
						if v48 {
							v52 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a0, a4, cat_w(v42, R([vdupq_n_u32(0); 2])), v43);
							v53 = bsl_r(v47, v52, splat(0u32 as u32));
							v56 = v53;
							break 'b9;
						} else {
							v56 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b12: {
						v57 = ceq_r(v56, splat(4u32 as u32));
						v60 = orr_r(v57, ceq_r(v56, splat(5u32 as u32)));
						v61 = and_r(v38, v60);
						v62 = bic_r(v38, v60);
						v63 = any(&v61);
						if v63 {
							v65 = 1u32.wrapping_shl(v26 as u32);
							v66 = lda_u32(a8, v61);
							sta_u32(a8, v61, orr_r(v66, splat(v65 as u32)));
							break 'b12;
						} else {
							break 'b12;
						}
					}
					'b17: {
						v71 = any(&v62);
						if v71 {
							'b18: {
								v73 = ceq_r(v56, splat(1u32 as u32));
								v74 = v73;
								v75 = and_r(v62, v74);
								v76 = any(&v75);
								if v76 {
									v84 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v85 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v75, a1, a2, a3, v84);
									v87 = bsl_r(v75, cne_r(v85, splat(4294967295u32 as u32)), v73);
									v90 = v87;
									break 'b18;
								} else {
									v90 = v73;
									break 'b18;
								}
							}
							'b23: {
								v91 = v90;
								v92 = and_r(v62, v91);
								v93 = bic_r(v62, v91);
								v94 = any(&v92);
								if v94 {
									v96 = 1u32.wrapping_shl(v26 as u32);
									v97 = lda_u32(a8, v92);
									sta_u32(a8, v92, orr_r(v97, splat(v96 as u32)));
									break 'b23;
								} else {
									break 'b23;
								}
							}
							v102 = any(&v93);
							if v102 {
								'b28: {
									v105 = ceq_r(v56, splat(6u32 as u32));
									v106 = and_r(v93, v105);
									v107 = bic_r(v93, v105);
									v108 = any(&v106);
									if v108 {
										v111 = 1u32.wrapping_shl(v26 as u32);
										v112 = lda_u32(a9, v106);
										sta_u32(a9, v106, orr_r(v112, splat(v111 as u32)));
										break 'b28;
									} else {
										break 'b28;
									}
								}
								v117 = ceq_r(v56, splat(0u32 as u32));
								v121 = and_r(v117, clt_r(splat(v26.wrapping_add(1u32) as u32), a7));
								v122 = and_r(v107, v121);
								v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v27);
								v124 = orr_r(v28, v122);
								(v79, v80) = (v124, v123);
								break 'b17;
							} else {
								(v79, v80) = (v28, v27);
								break 'b17;
							}
						} else {
							(v79, v80) = (v28, v27);
							break 'b17;
						}
					}
					v81 = bic_r(v38, v79);
					v82 = any(&v81);
					if v82 {
						v126 = v26.wrapping_add(1u32);
						(v25, v26, v27, v28) = (v81, v126, v80, v79);
						continue 'l1;
					} else {
						(v31, v32) = (v79, v80);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v3, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i851870aae5ce4888(cx: Cx, k: R<2>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i851b12dfa1ada08d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words2(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8538913838f658a6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = ia52da55ffcf2a34c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = ic46b4e682af55ff1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = ibd063fb3f3260998(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i854cb7a3e95cb47d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v249: R<2>;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: u32;
	let mut v278: u64;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v294: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v309: u32;
	let mut v310: u64;
	let mut v311: u64;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v321: R<2>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v14, v111);
		v113 = bic_r(v14, v112);
		v114 = any(&v113);
		if v114 {
			v126 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v127 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v126);
			v129 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v129);
			v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v94), splat(3u32 as u32))));
			v139 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v113, v136), 1);
			v140 = (((v83 as u64)) as *const u32).read_unaligned();
			v143 = cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v144 = and_r(v113, v143);
			v145 = orr_r(v112, v144);
			v146 = bic_r(v113, v145);
			v147 = any(&v146);
			if v147 {
				v150 = v80.wrapping_add(20u64);
				v151 = (((v150 as u64)) as *const u32).read_unaligned();
				v152 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v66, v151);
				v153 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v127, v152, v130, v94, v140, 2u32);
				v155 = ceq_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v146, v155);
				v157 = orr_r(v145, v156);
				v158 = bic_r(v146, v157);
				v159 = any(&v158);
				if v159 {
					'b17: {
						v162 = (cx.fp as u64).wrapping_add(21248);
						v163 = v80.wrapping_add(24u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v164);
						v167 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v167);
						v170 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v172 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v174 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v175 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v174);
						v176 = (cx.fp as u64).wrapping_add(23040);
						i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v80, v165, v168, 8u32, v170, v172, v175);
						v178 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v178 as u64) as *const u8, (v176 as u64) as *mut u8, 56);
						core::ptr::copy((v176 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
						v181 = if9575a5c5830a4eb(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v127, v130, v94, v140);
						v182 = v181;
						v183 = and_r(v158, v182);
						v184 = bic_r(v158, v182);
						v185 = any(&v183);
						if v185 {
							v189 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v190 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v183, v66, v189);
							v193 = v190;
							break 'b17;
						} else {
							v193 = v59;
							break 'b17;
						}
					}
					'b20: {
						v194 = any(&v184);
						if v194 {
							v197 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v198 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v66, v197);
							v199 = bsl_w(v184, splat64(v198 as u64), splat64(v193 as u64));
							v202 = v199;
							break 'b20;
						} else {
							v202 = splat64(v193 as u64);
							break 'b20;
						}
					}
					v203 = and_r(v139, splat(268435455u32 as u32));
					v204 = v80.wrapping_add(8u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v205);
					v207 = v80.wrapping_add(12u64);
					v208 = (((v207 as u64)) as *const u32).read_unaligned();
					v209 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v208);
					v210 = (((v150 as u64)) as *const u32).read_unaligned();
					v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v210);
					v212 = (((v163 as u64)) as *const u32).read_unaligned();
					v213 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v212);
					v214 = ie5ad5090065fb2fc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v127, v206, v209, v211, v213, v162, v130, v94, v153, 2u32);
					v215 = (((v204 as u64)) as *const u32).read_unaligned();
					v216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v215);
					v217 = (((v207 as u64)) as *const u32).read_unaligned();
					v218 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v217);
					v219 = (((v150 as u64)) as *const u32).read_unaligned();
					v220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v219);
					v221 = (((v163 as u64)) as *const u32).read_unaligned();
					v222 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v221);
					v223 = i0e6d0f3bc580bf31(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, splat64(v66 as u64), splat64(v127 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v220 as u64), splat64(v222 as u64), splat64(v162 as u64), splat64(v130 as u64), v94, v153, 2u32, v202, v203);
					v224 = add_r(v203, v223);
					(v226, v227) = (v158, v224);
					'l21: loop {
						'b26: {
							v228 = any(&v226);
							if v228 {
								v239 = clt_r(v227, add_r(v203, v214));
								v240 = and_r(v226, v239);
								v241 = any(&v240);
								if v241 {
									ic5025efb400a39d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v240, v202, v227);
									v245 = bic_r(v240, v157);
									v246 = any(&v245);
									if v246 {
										v249 = add_r(v227, splat(1u32 as u32));
										(v226, v227) = (v245, v249);
										continue 'l21;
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
						'b33: {
							v230 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
							v232 = and_r(v230, cne_r(v223, splat(0u32 as u32)));
							v233 = v232;
							v234 = and_r(v158, v233);
							v235 = any(&v234);
							if v235 {
								v252 = (((v163 as u64)) as *const u32).read_unaligned();
								v253 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v66, v252);
								v254 = v253.wrapping_add(328u64);
								v255 = { let a = [(v254 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v234); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v258 = clt_r(add_r(v255, v223), v255);
								v259 = and_r(v234, v258);
								v260 = any(&v259);
								if v260 {
									{ let b = bits(&v259); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v235 {
								v268 = ic1c006dbcc412acc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v127, v153);
								v269 = bsl_r(v234, v268, v232);
								v272 = v269;
								break 'b36;
							} else {
								v272 = v232;
								break 'b36;
							}
						}
						'b41: {
							v273 = v272;
							v274 = and_r(v158, v273);
							v275 = any(&v274);
							if v275 {
								v277 = (((v163 as u64)) as *const u32).read_unaligned();
								v278 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v274, v66, v277);
								v279 = v278.wrapping_add(376u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v274); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v283 = clt_r(add_r(v280, v223), v280);
								v284 = and_r(v274, v283);
								v285 = any(&v284);
								if v285 {
									{ let b = bits(&v284); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v288 = v230;
							v289 = and_r(v158, v288);
							v290 = bic_r(v158, v288);
							v291 = any(&v289);
							if v291 {
								v297 = (((v150 as u64)) as *const u32).read_unaligned();
								v298 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v289, v66, v297);
								v299 = i469dc06da9fecf44(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v289, v66, v127, v298, v162, v130, v94, v153);
								v302 = v299;
								break 'b44;
							} else {
								v302 = splat(v56 as u32);
								break 'b44;
							}
						}
						v303 = bsl_r(v290, splat(0u32 as u32), v302);
						v305 = cne_r(v303, splat(0u32 as u32));
						v306 = and_r(v158, v305);
						v307 = any(&v306);
						if v307 {
							v309 = (((v163 as u64)) as *const u32).read_unaligned();
							v310 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v306, v66, v309);
							v311 = v310.wrapping_add(336u64);
							v312 = { let a = [(v311 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v306); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v315 = clt_r(add_r(v312, v303), v312);
							v316 = and_r(v306, v315);
							v317 = any(&v316);
							if v317 {
								{ let b = bits(&v316); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v311.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
	}
}

/// `wv_holds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i857d8b4c270ba316(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v2 = k;
		v17 = i99fb127ceec86447(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i99fb127ceec86447(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8588b37053030a5a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, splat(a2 as u32));
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, splat(a2 as u32));
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

