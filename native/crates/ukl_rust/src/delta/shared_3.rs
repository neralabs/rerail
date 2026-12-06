//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_row`, called.
pub(super) unsafe extern "C" fn i0acb8a087a435412(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v10 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
	v12 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
	v14 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
	v15 = add_r(v14, a1);
	v16 = add64(a0, splat64(304u64 as u64));
	v17 = lda_u32(v16, v0);
	v24 = lda_u32_o(add64(v10, cat_w(add_r(v12, mul_r(splat(4u32 as u32), add_r(mul_r(v15, v17), a2))), R([vdupq_n_u32(0); 2]))), v0);
	v25 = lda_u32(v16, v0);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(v25); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `replace_rows_replace_items`'s chunk of every lane.
pub(super) unsafe fn i0b18806a5bf92ad3(cx: Cx) {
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
	ia7f9b89707208e4f(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64[0], v64[1]);
	return;
}

/// `pcol_whole`, called.
pub(super) unsafe extern "C" fn i0b8e3ca7a0c31755(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = if0d2b15ff25703d7(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(8u64), a1[0], a1[1]);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = if0d2b15ff25703d7(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(72u64), a1[0], a1[1]);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `rel_claim_rows`, called.
pub(super) unsafe extern "C" fn i0b8f217ad3dd1fff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v20: u64;
	let mut v26: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v69: bool;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v80: u32;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v92: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: bool;
	let mut v199: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v111: u32;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v159: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v117: u32;
	let mut v121: u64;
	let mut v122: i64;
	let mut v167: u32;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v170: u32;
	let mut v174: u64;
	let mut v176: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v132: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v20 = 0u64;
		v26 = false;
		v27 = a3.wrapping_add(40u32);
		v31 = (((a0.wrapping_add(((v27.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(((v27.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v27.wrapping_add(24u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((a0.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v49 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		v51 = v50.checked_div(4u32).unwrap_or(0);
		v54 = 1u64.wrapping_shl(((v51 as u64)) as u32).wrapping_sub(1u64);
		v55 = (v31 as u64);
		v56 = v54.wrapping_shl(v55 as u32);
		v58 = (v50.checked_rem(4u32).unwrap_or(0) as u64);
		v64 = v56.wrapping_add(v58.wrapping_mul(1u64.wrapping_shl(((v31.wrapping_add(v51).wrapping_sub(2u32) as u64)) as u32)));
		v65 = (a4 as u64);
		if ((v64 < v65)) {
			(v68, v69, v70, v71, v72, v73, v74) = (v50, v26, v14, v20, v20, v20, v20);
			'l3: loop {
				'b10: {
					v80 = (1u64.wrapping_shl(((v31.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					if ((0u32 < v35)) {
						(v90, v91, v92) = (0u32, v69, v70);
						'l9: loop {
							'b16: {
								v94 = v46.wrapping_add(v90.wrapping_mul(776u32));
								v98 = (((a0.wrapping_add(((v94.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
								v99 = v80.wrapping_mul(v98);
								if ((v99 >= 16384u32)) {
									v111 = 16384u32;
									break 'b16;
								} else {
									v111 = 64u32;
									break 'b16;
								}
							}
							'b22: {
								v112 = ieb6316e0a984d3aa(cx, fp.wrapping_add(4608), v4[0], v4[1], a1, a2, v99, v111);
								if ((v112 == 4294967295u32)) {
									v115 = orr_r(v92, v4);
									(v127, v128) = (v115, false);
									break 'b22;
								} else {
									v117 = v94.wrapping_add(8u32);
									v121 = a0.wrapping_add(((v117.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
									v122 = (v112 as i64);
									(((v121 as u64)) as *mut i64).write_unaligned(v122.wrapping_sub(((v94 as i64))));
									(v127, v128) = (v92, v91);
									break 'b22;
								}
							}
							v129 = bic_r(v4, v127);
							v130 = any(&v129);
							if v130 {
								v132 = v90.wrapping_add(1u32);
								if v130 {
									if ((v132 < v35)) {
										(v90, v91, v92) = (v132, v128, v127);
										continue 'l9;
									} else {
										(v102, v103) = (v127, v128);
										break 'b10;
									}
								} else {
									(v102, v103) = (v127, v128);
									break 'b10;
								}
							} else {
								(v102, v103) = (v127, v128);
								break 'b10;
							}
						}
					} else {
						(v102, v103) = (v70, v69);
						break 'b10;
					}
				}
				'b17: {
					v104 = bic_r(v4, v102);
					v105 = any(&v104);
					if v105 {
						v140 = v68.wrapping_add(1u32);
						(((v49 as u64)) as *mut u32).write_unaligned(v140);
						v144 = a0.wrapping_add(((v27.wrapping_add(4u32) as u64)));
						v145 = v140.checked_div(4u32).unwrap_or(0);
						v149 = 1u64.wrapping_shl(((v145 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v55 as u32);
						v151 = (v140.checked_rem(4u32).unwrap_or(0) as u64);
						v156 = if any(&v104) { 1u64.wrapping_shl(((v31.wrapping_add(v145).wrapping_sub(2u32) as u64)) as u32) } else { v71 };
						v159 = if any(&v104) { v149.wrapping_add(v151.wrapping_mul(v156)) } else { v72 };
						(((v144 as u64)) as *mut u32).write_unaligned(((v159 as u32)));
						(v164, v165) = (v156, v159);
						break 'b17;
					} else {
						(v164, v165) = (v71, v72);
						break 'b17;
					}
				}
				if v105 {
					v167 = v68.wrapping_add(1u32);
					if v105 {
						v170 = v167.checked_div(4u32).unwrap_or(0);
						v174 = 1u64.wrapping_shl(((v170 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v55 as u32);
						v176 = (v167.checked_rem(4u32).unwrap_or(0) as u64);
						v181 = if any(&v104) { 1u64.wrapping_shl(((v31.wrapping_add(v170).wrapping_sub(2u32) as u64)) as u32) } else { v73 };
						v184 = if any(&v104) { v174.wrapping_add(v176.wrapping_mul(v181)) } else { v74 };
						if ((v184 < v65)) {
							(v68, v69, v70, v71, v72, v73, v74) = (v167, v103, v102, v164, v165, v181, v184);
							continue 'l3;
						} else {
							(v83, v84) = (v102, v103);
							break 'b4;
						}
					} else {
						(v83, v84) = (v102, v103);
						break 'b4;
					}
				} else {
					(v83, v84) = (v102, v103);
					break 'b4;
				}
			}
		} else {
			(v83, v84) = (v14, v26);
			break 'b4;
		}
	}
	'b11: {
		v85 = bic_r(v4, v83);
		v86 = any(&v85);
		if v86 {
			v192 = a0.wrapping_add(((v27.wrapping_add(0u32) as u64)));
			v193 = (((v192 as u64)) as *const u32).read_unaligned();
			(((v192 as u64)) as *mut u32).write_unaligned(v193.wrapping_add(a4));
			v196 = if any(&v85) { true } else { v84 };
			v199 = v196;
			break 'b11;
		} else {
			v199 = v84;
			break 'b11;
		}
	}
	return v199;
}

/// `src_written`, called.
pub(super) unsafe extern "C" fn i0c192bd7e650c5f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `k0_pass_header`'s chunk of every lane.
pub(super) unsafe fn i0c1a346b0eb2af77(cx: Cx) {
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
	i9ce2526df4905add(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65[0], v65[1]);
	return;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe extern "C" fn i0c75d8706e5f56ca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v53[0], v53[1], v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v53[0], v53[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear_items_n`, called.
pub(super) unsafe extern "C" fn i0cb76fd5fef79ae1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = ie1a04c412fb097b9(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `k0_args`, called.
pub(super) unsafe extern "C" fn i0cd8d578ebcfd3ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(32u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i06783a6f0f91bf0d(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a4[0], a4[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i9aa205c20cb72195(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(168u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); ica5f122ce2b7dae4(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], v54, v57[0], v57[1], v57[2], v57[3], c0[0], c0[1], c0[2], c0[3]) };
							v60 = ib8872596e4031e97(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a5[0], a5[1], a5[2], a5[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i6e934fc52e72ebd7(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `wave_head_write_items_inner`, called.
pub(super) unsafe extern "C" fn i0d1e210957d08c38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v7[0], v7[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(28672), v108[0], v108[1], v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v58[0], v58[1], v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v58[0], v58[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe extern "C" fn i0d47ba807814f210(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i6390f1c0d35dd861(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v61[0], v61[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sample_wraps`, called.
pub(super) unsafe extern "C" fn i0d6ef37d4669fc47(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(240u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `cache_open_open_items_inner`, called.
pub(super) unsafe extern "C" fn i0dd963aee6f9cc46(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v53[0], v53[1], v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v53[0], v53[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe extern "C" fn i0e0f051e0156059d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(14080);
		ic55cce682c4e3bad(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, a1, a2, true);
		v17 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		v21 = (((v15.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v22 = (fp as u64).wrapping_add(20736);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v24);
		v26 = (fp as u64).wrapping_add(22784);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32256), v3[0], v3[1], v25, v21);
		v28 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v34);
		v36 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (fp as u64).wrapping_add(28416);
		if646ffe564e7d69c(cx, fp.wrapping_add(32256), v3[0], v3[1], v35, v14, v40);
		v43 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn i0e21bc29d8f3073b(cx: Cx) {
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
	i569c883488eb6521(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `k0_pass_docs_inner`, called.
pub(super) unsafe extern "C" fn i0e308ad07d924dd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let mut v11: R<2>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<2>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: bool;
	let mut v126: R<2>;
	let mut v151: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v160: R<4>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v169: u32;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: u32;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v189: R<4>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v230: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v231: u32;
	let mut v249: R<2>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (fp as u64).wrapping_add(8704);
	v61 = (fp as u64).wrapping_add(14336);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(34304), v11[0], v11[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i386f64506821c5ba(cx, fp.wrapping_add(34304), v11[0], v11[1], a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(34304), v11[0], v11[1], a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words2(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 7] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(34304), v11[0], v11[1], v60, v130);
			v132 = (fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = ie1a04c412fb097b9(cx, fp.wrapping_add(40960), v11[0], v11[1], v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = ie1a04c412fb097b9(cx, fp.wrapping_add(34304), v11[0], v11[1], v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = id7eb99bc5f9c8526(cx, fp.wrapping_add(34304), v11[0], v11[1], v85, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v147)) {
				return ;
			} else {
				'b18: {
					v151 = (v86 == 0u32);
					if v151 {
						v155 = v87;
						break 'b18;
					} else {
						v155 = splat(if v151 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v156 = v155;
					v157 = and_r(v11, v156);
					v158 = any(&v157);
					if v158 {
						v160 = fla((fp as u64).wrapping_add(22016), 16);
						v162 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v163 = ie1a04c412fb097b9(cx, fp.wrapping_add(34304), v157[0], v157[1], v60, v162);
						v164 = fla((fp as u64).wrapping_add(34560), 16);
						zrob((fp as u64).wrapping_add(34560), &v157, 16);
						stj_u64(v157, splat64(v163 as u64), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
						v167 = fla((fp as u64).wrapping_add(34568), 16);
						v169 = (((v163.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v157, splat(v169 as u32), |j| (((fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
						v171 = fla((fp as u64).wrapping_add(35328), 16);
						cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(34560), &v157, 16);
						v173 = fla((fp as u64).wrapping_add(22528), 16);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35328), &v157, 16);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(22528), &v157, 16);
						if v158 {
							(v186, v187, v188) = (splat(v43 as u32), 0u32, splat(v43 as u32));
							'l24: loop {
								v189 = fla((fp as u64).wrapping_add(23296), 24);
								v191 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v192 = bsl_r(v157, splat(v191 as u32), v186);
								v194 = add_r(sub_r(v192, splat(3u32 as u32)), splat(v187 as u32));
								v195 = fla((fp as u64).wrapping_add(24064), 24);
								i4ea2f77887995d0e(cx, fp.wrapping_add(34304), v157[0], v157[1], v139, v194[0], v194[1]);
								v197 = fla((fp as u64).wrapping_add(36864), 24);
								cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(36864), &v157, 24);
								cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(24064), &v157, 24);
								v200 = ic7369d3db24e2874(cx, fp.wrapping_add(34304), v157[0], v157[1], v189[0], v189[1], v189[2], v189[3]);
								v201 = ic61fc56b76b0f788(cx, fp.wrapping_add(34304), v157[0], v157[1], v160[0], v160[1], v160[2], v160[3], v189[0], v189[1], v189[2], v189[3], v200[0], v200[1], v200[2], v200[3]);
								v205 = v131.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v187)) as u64)));
								v207 = ceq_r(v201, splat(4294967295u32 as u32));
								v208 = and_r(v157, v207);
								v209 = bic_r(v157, v207);
								v211 = bsl_r(v209, v201, bsl_r(v208, splat(0u32 as u32), v188));
								(((v205 as u64)) as *mut u32).write_unaligned((words2(v211)[last(&v157)] as u32));
								if v158 {
									v216 = v187.wrapping_add(1u32);
									if v158 {
										if ((v216 < 3u32)) {
											(v186, v187, v188) = (v192, v216, v211);
											continue 'l24;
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
				}
				v178 = fla((fp as u64).wrapping_add(22016), 168);
				v179 = fla((fp as u64).wrapping_add(27392), 168);
				ie8ee588566c19a22(cx, fp.wrapping_add(34304), v11[0], v11[1], v60, v136, v139, v86);
				v181 = fla((fp as u64).wrapping_add(46080), 168);
				cpyb((fp as u64).wrapping_add(27392), (fp as u64).wrapping_add(46080), &v11, 168);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27392), &v11, 168);
				v184 = ie5d30222e810f952(cx, fp.wrapping_add(34304), v11[0], v11[1], v60, v136, v86);
				(v224, v225, v226, v227) = (v11, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v228 = any(&v224);
						if v228 {
							v234 = clt_r(v225, splat(v184 as u32));
							v235 = and_r(v224, v234);
							v236 = any(&v235);
							if v236 {
								v239 = ibb3ad7952dee4f19(cx, fp.wrapping_add(34304), v235[0], v235[1], v178[0], v178[1], v178[2], v178[3], v225[0], v225[1]);
								v240 = v239;
								v241 = and_r(v235, v240);
								v242 = bic_r(v235, v240);
								v244 = bsl_r(v242, splat(0u32 as u32), bsl_r(v241, splat(1u32 as u32), v226));
								v246 = bsl_r(v235, add_r(v227, v244), v227);
								if v236 {
									v249 = add_r(v225, splat(a31 as u32));
									(v224, v225, v226, v227) = (v235, v249, v244, v246);
									continue 'l25;
								} else {
									v230 = v246;
									break 'b34;
								}
							} else {
								v230 = v227;
								break 'b34;
							}
						} else {
							v230 = v227;
							break 'b34;
						}
					}
					v231 = iff6d1abd5b5387bc(cx, fp.wrapping_add(34304), v11[0], v11[1], v230[0], v230[1], a30[0], a30[1], a31, a27);
					if v90 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `sk_label_add`, called.
pub(super) unsafe extern "C" fn i0ec3a8dc59ec6395(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v19: bool;
	let mut v22: bool;
	let mut v25: bool;
	let mut v33: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: i64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: i64;
	let mut v60: u64;
	let mut v65: i64;
	let mut v68: u64;
	let mut v69: i64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: i64;
	let mut v80: i64;
	let mut v84: u64;
	let mut v85: u64;
	'b3: {
		v6 = k;
		v19 = (a1 >= (0i64 as i64));
		if v19 {
			v22 = (((a1 as u64)) < 4294967296u64);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v19;
			break 'b3;
		}
	}
	'b6: {
		if ((!v25)) {
			v33 = false;
			break 'b6;
		} else {
			'b11: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				if ((v30 >= 1024u64)) {
					v35 = a0.wrapping_add(18768u64);
					v36 = i981e926d5dbd5f7d(cx, fp.wrapping_add(2048), v6[0], v6[1], a0, a1);
					v41 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
					if ((v41 == (-1i64 as i64))) {
						v33 = false;
						break 'b6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			'b14: {
				idc9c8c7917124dfa(cx, fp.wrapping_add(2048), v6[0], v6[1], a0);
				v48 = i981e926d5dbd5f7d(cx, fp.wrapping_add(2048), v6[0], v6[1], a0, a1);
				v49 = a0.wrapping_add(18768u64);
				v52 = v49.wrapping_add((((v48 as u64)).wrapping_mul(16u64)));
				v53 = v52.wrapping_add(0u64);
				v54 = (((v53 as u64)) as *const i64).read_unaligned();
				if ((v54 == (-1i64 as i64))) {
					(((v53 as u64)) as *mut i64).write_unaligned(a1);
					(((v52.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
					v60 = (((v29 as u64)) as *const u64).read_unaligned();
					(((v29 as u64)) as *mut u64).write_unaligned(v60.wrapping_add(1u64));
					break 'b14;
				} else {
					v65 = (((v52.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					if ((v65 == (0i64 as i64))) {
						v84 = a0.wrapping_add(72u64);
						v85 = (((v84 as u64)) as *const u64).read_unaligned();
						(((v84 as u64)) as *mut u64).write_unaligned(v85.wrapping_sub(1u64));
						break 'b14;
					} else {
						break 'b14;
					}
				}
			}
			v68 = v52.wrapping_add(8u64);
			v69 = (((v68 as u64)) as *const i64).read_unaligned();
			v70 = (v69 as u64);
			v71 = a0.wrapping_add(64u64);
			v73 = 2u64.wrapping_mul(v70).wrapping_mul(a2);
			v75 = v73.wrapping_add(a2.wrapping_mul(a2));
			v76 = (((v71 as u64)) as *const u64).read_unaligned();
			(((v71 as u64)) as *mut u64).write_unaligned(v76.wrapping_add(v75));
			v79 = (a2 as i64);
			v80 = (((v68 as u64)) as *const i64).read_unaligned();
			(((v68 as u64)) as *mut i64).write_unaligned(v80.wrapping_add(v79));
			v33 = true;
			break 'b6;
		}
	}
	return v33;
}

/// `ord_rank`, called.
pub(super) unsafe extern "C" fn i0f01fca8bacf1f00(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = { let c0: R<2> = add_r(v41, a2); i8fbf8f01c428422f(cx, fp.wrapping_add(10240), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1], c0[0], c0[1]) };
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v56 = add_r(v19, splat(1u32 as u32));
						(v18, v19, v20, v21) = (v28, v56, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `house_probe_items_inner`, called.
pub(super) unsafe extern "C" fn i0f27e0e7a51a00f9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v53[0], v53[1], v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v53[0], v53[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rows_init`, called.
pub(super) unsafe extern "C" fn i0f2acf12f02c88cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v0, splat(a5 as u32));
	v43 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v0, splat(a4 as u32));
	{ let c0: R<2> = add_r(a1, splat(24u32 as u32)); if67aab689df0d722(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, c0[0], c0[1], a2[0], a2[1], a4, 8u32) };
	return ;
}

/// `fx_wants`, called.
pub(super) unsafe extern "C" fn i0f5543924a97ca7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `wv_parent`, called.
pub(super) unsafe extern "C" fn i0f55b5aeadbac8ca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = i5f8da1bf6dffd184(cx, fp.wrapping_add(1536), v0[0], v0[1], v7[0], v7[1], v7[2], v7[3], v8[0], v8[1], v8[2], v8[3], v9[0], v9[1], v9[2], v9[3], a1[0], a1[1]);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe extern "C" fn i0f57d304b7256172(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let mut v14: R<2>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<2>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v138: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<2>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v181: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v425: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: i64;
	let mut v435: i64;
	let mut v433: i64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: R<4>;
	let mut v454: u64;
	let mut v213: u64;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v437: u64;
	let mut v439: R<2>;
	let mut v442: u64;
	let mut v445: u64;
	let mut v241: u32;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v452: u64;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v453: u64;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: R<4>;
	let mut v457: u64;
	let mut v320: u32;
	let mut v260: u32;
	let mut v268: u32;
	let mut v321: bool;
	let mut v270: u64;
	let mut v456: u64;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<4>;
	let mut v460: u64;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v287: u32;
	let mut v295: u32;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: u32;
	let mut v297: u64;
	let mut v459: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: R<4>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v310: u32;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v417: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(8704);
	v74 = (fp as u64).wrapping_add(14336);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(27648), v14[0], v14[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = i386f64506821c5ba(cx, fp.wrapping_add(27648), v14[0], v14[1], a5, a3, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(27648), v14[0], v14[1], a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words2(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 7] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(27648), v14[0], v14[1], v73, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(27648), v14[0], v14[1], v73, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, splat(v46 as u32), 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v173 = add_r(splat(v163 as u32), a30);
							v174 = clt_r(v173, splat(v160 as u32));
							v175 = v174;
							v176 = and_r(v14, v175);
							v177 = any(&v176);
							if v177 {
								v192 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v193 = mul_r(splat(4u32 as u32), v173);
								v198 = ld_u32((0u64.wrapping_add((v192 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v176, v193), 1);
								v199 = bsl_r(v176, v198, v164);
								v201 = bsl_r(v176, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v199.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
								(v204, v205) = (v201, v199);
								break 'b25;
							} else {
								(v204, v205) = (v174, v164);
								break 'b25;
							}
						}
						'b33: {
							v206 = v204;
							v207 = and_r(v14, v206);
							v208 = any(&v207);
							if v208 {
								'b35: {
									v210 = (fp as u64).wrapping_add(21004);
									v211 = (((v210 as u64)) as *const u32).read_unaligned();
									v212 = fla((fp as u64).wrapping_add(24064), 4);
									v454 = (fp as u64).wrapping_add(24064);
									v213 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v241 = 0u32;
										'l34: loop {
											v242 = fla((fp as u64).wrapping_add(34560), 4);
											v244 = ((v241 as u64)).wrapping_mul(8u64);
											v452 = v244.wrapping_shl(5u64 as u32);
											v245 = add64(v242, splat64(v452 as u64));
											v247 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v207[0], v207[1], v146, v173[0], v173[1], v211.wrapping_add(v241));
											{ let v: R<4> = v247; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v452 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v452 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v452 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v452 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v208 {
												v260 = v241.wrapping_add(1u32);
												if v208 {
													if ((v260 < 4u32)) {
														v241 = v260;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v250 = fla((fp as u64).wrapping_add(34560), 4);
									v453 = (fp as u64).wrapping_add(34560);
									v251 = { let c0: R<2> = splat(v151 as u32); iacacebc720c7d4fc(cx, fp.wrapping_add(36352), v207[0], v207[1], v213, c0[0], c0[1], v453, v454) };
									v252 = bsl_r(v207, v251, splat(if false { u32::MAX } else { 0 }));
									v253 = (fp as u64).wrapping_add(21008);
									v254 = (((v253 as u64)) as *const u32).read_unaligned();
									v255 = fla((fp as u64).wrapping_add(24576), 4);
									v457 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v268 = 0u32;
										'l45: loop {
											v270 = ((v268 as u64)).wrapping_mul(8u64);
											v456 = v270.wrapping_shl(5u64 as u32);
											v271 = add64(v250, splat64(v456 as u64));
											v273 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v207[0], v207[1], v146, v173[0], v173[1], v254.wrapping_add(v268));
											{ let v: R<4> = v273; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v456 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v456 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v456 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v456 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v208 {
												v287 = v268.wrapping_add(1u32);
												if v208 {
													if ((v287 < 4u32)) {
														v268 = v287;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v276 = { let c0: R<2> = splat(v151 as u32); iacacebc720c7d4fc(cx, fp.wrapping_add(36352), v207[0], v207[1], v213, c0[0], c0[1], v453, v457) };
									v277 = bsl_r(v207, v276, v165);
									v279 = bsl_r(v207, and_r(v277, v252), splat(if false { u32::MAX } else { 0 }));
									v280 = (fp as u64).wrapping_add(21012);
									v281 = (((v280 as u64)) as *const u32).read_unaligned();
									v282 = fla((fp as u64).wrapping_add(25088), 4);
									v460 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v295 = 0u32;
										'l58: loop {
											v297 = ((v295 as u64)).wrapping_mul(8u64);
											v459 = v297.wrapping_shl(5u64 as u32);
											v298 = add64(v250, splat64(v459 as u64));
											v300 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v207[0], v207[1], v146, v173[0], v173[1], v281.wrapping_add(v295));
											{ let v: R<4> = v300; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v459 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v459 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v459 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v207, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v459 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v208 {
												v310 = v295.wrapping_add(1u32);
												if v208 {
													if ((v310 < 4u32)) {
														v295 = v310;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v303 = { let c0: R<2> = splat(v151 as u32); iacacebc720c7d4fc(cx, fp.wrapping_add(36352), v207[0], v207[1], v213, c0[0], c0[1], v453, v460) };
								v304 = bsl_r(v207, v303, v166);
								v306 = bsl_r(v207, and_r(v304, v279), splat(if false { u32::MAX } else { 0 }));
								(v217, v218, v219) = (v306, v277, v304);
								break 'b33;
							} else {
								(v217, v218, v219) = (splat(if false { u32::MAX } else { 0 }), v165, v166);
								break 'b33;
							}
						}
						'b42: {
							v220 = fla((fp as u64).wrapping_add(26112), 8);
							v221 = v217;
							v222 = and_r(v14, v221);
							v223 = bic_r(v14, v221);
							v225 = bsl_r(v223, splat(0u32 as u32), bsl_r(v222, splat(1u32 as u32), v167));
							v226 = fla((fp as u64).wrapping_add(26368), 8);
							i2b9c99b53d268848(cx, fp.wrapping_add(27648), v14[0], v14[1], v225[0], v225[1], a30[0], a30[1], a31, a27);
							v228 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v233 = and_r(v204, ceq_r(v217, R([vdupq_n_u32(0); 2])));
							v234 = and_r(v14, v233);
							v235 = bic_r(v14, v233);
							v237 = bsl_r(v235, splat(4294967295u32 as u32), bsl_r(v234, v173, v168));
							v238 = iec737b80efd6f1af(cx, fp.wrapping_add(27648), v14[0], v14[1], v237[0], v237[1], a30[0], a30[1], a31, a27);
							if ((v238 < v169)) {
								v320 = v238;
								break 'b42;
							} else {
								v320 = v169;
								break 'b42;
							}
						}
						'b55: {
							v321 = any(&v222);
							if v321 {
								v323 = fla((fp as u64).wrapping_add(25344), 4);
								v324 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(4 * r))));
								v326 = bsl_r(v222, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32(-3)))), v170);
								v329 = v326;
								break 'b55;
							} else {
								v329 = v170;
								break 'b55;
							}
						}
						'b66: {
							v330 = bsl_r(v223, splat(0u32 as u32), v329);
							v331 = iff6d1abd5b5387bc(cx, fp.wrapping_add(27648), v14[0], v14[1], v330[0], v330[1], a30[0], a30[1], a31, a27);
							v332 = v171.wrapping_add(v331);
							if v321 {
								v334 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v336 = mul_r(splat(8u32 as u32), add_r(v172, v334));
								v339 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(0u32 as u32))));
								v341 = add64(splat64(v149 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
								v342 = (fp as u64).wrapping_add(21000);
								v343 = (((v342 as u64)) as *const u32).read_unaligned();
								v344 = ie1691c7da75cbff1(cx, fp.wrapping_add(27648), v222[0], v222[1], v146, v173[0], v173[1], v343);
								{ let i = words2(v339); stj_u64(v222, v344, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(1u32 as u32))));
								v351 = add64(splat64(v149 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(24064), 4);
								v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v349); stj_u64(v222, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(2u32 as u32))));
								v360 = add64(splat64(v149 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24576), 4);
								v362 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v358); stj_u64(v222, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(3u32 as u32))));
								v369 = add64(splat64(v149 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(25088), 4);
								v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v367); stj_u64(v222, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(4u32 as u32))));
								v378 = add64(splat64(v149 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24192), 4);
								v380 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v376); stj_u64(v222, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(5u32 as u32))));
								v387 = add64(splat64(v149 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24320), 4);
								v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v385); stj_u64(v222, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v394 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(6u32 as u32))));
								v396 = add64(splat64(v149 as u64), cat_w(v394, R([vdupq_n_u32(0); 2])));
								v397 = fla((fp as u64).wrapping_add(24704), 4);
								v398 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v394); stj_u64(v222, cat_w(v398, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v403 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(7u32 as u32))));
								v405 = add64(splat64(v149 as u64), cat_w(v403, R([vdupq_n_u32(0); 2])));
								v406 = fla((fp as u64).wrapping_add(24832), 4);
								v407 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v403); stj_u64(v222, cat_w(v407, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v412 = fla((fp as u64).wrapping_add(26116), 8);
						v413 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v414 = add_r(v172, v413);
						v415 = any(&v14);
						if v415 {
							v417 = v163.wrapping_add(a31);
							if v415 {
								if ((v417 < v160)) {
									(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (v417, v205, v218, v219, v225, v237, v320, v330, v332, v414);
									continue 'l19;
								} else {
									(v179, v180, v181) = (v320, v414, v332);
									break 'b20;
								}
							} else {
								(v179, v180, v181) = (v320, v414, v332);
								break 'b20;
							}
						} else {
							(v179, v180, v181) = (v320, v414, v332);
							break 'b20;
						}
					}
				} else {
					(v179, v180, v181) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v184 = cne_r(a30, splat(0u32 as u32));
			v185 = and_r(v14, v184);
			v186 = bic_r(v14, v185);
			v187 = any(&v186);
			if v187 {
				'b30: {
					v425 = v149.wrapping_add(336u64);
					if ((v179 != 4294967295u32)) {
						v429 = (fp as u64).wrapping_add(21000);
						v430 = (((v429 as u64)) as *const u32).read_unaligned();
						v431 = i02046eb0ff24ad87(cx, fp.wrapping_add(27648), v186[0], v186[1], v146, v179, v430);
						v435 = v431;
						break 'b30;
					} else {
						v433 = (9223372036854775808u64 as i64);
						v435 = v433;
						break 'b30;
					}
				}
				(((v425 as u64)) as *mut i64).write_unaligned(v435);
				v437 = v149.wrapping_add(320u64);
				v439 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v180));
				(((v437 as u64)) as *mut u64).write_unaligned((l64(cat_w(v439, R([vdupq_n_u32(0); 2])))[last(&v186)] as u64));
				v442 = v149.wrapping_add(328u64);
				(((v442 as u64)) as *mut u64).write_unaligned((l64(cat_w(v180, R([vdupq_n_u32(0); 2])))[last(&v186)] as u64));
				v445 = v149.wrapping_add(344u64);
				(((v445 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v439)[last(&v186)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

