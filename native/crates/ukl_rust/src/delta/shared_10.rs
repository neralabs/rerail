//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_own_set_chain`, called.
pub(super) unsafe extern "C" fn i1b73302785496f87(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(488u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v54 = ia34608639fe1a06c(cx, fp.wrapping_add(10752), v3[0], v3[1], v40[0], v40[1], v40[2], v40[3], v38[0], v38[1], v53[0], v53[1]);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 2]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
					v91 = id283bf94ed8b0df3(cx, fp.wrapping_add(10752), v81[0], v81[1], v85[0], v85[1], v85[2], v85[3], v90[0], v90[1]);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = { let c0: R<4> = add64(a0, splat64(200u64 as u64)); iffb9066a4485eb9e(cx, fp.wrapping_add(10752), v94[0], v94[1], v98[0], v98[1], v98[2], v98[3], c0[0], c0[1], c0[2], c0[3], v91[0], v91[1]) };
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = i12276e595a755158(cx, fp.wrapping_add(0), v3[0], v3[1], v21, a1[0], a1[1]);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `consolidate_rowsout_items_n`, called.
pub(super) unsafe extern "C" fn i1ba2994b08f7b598(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(47616);
		i0cabbe0a0052c585(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, a1, a2, true, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(30720);
		i155a4e818b410361(cx, fp.wrapping_add(27648), v2[0], v2[1], v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v31);
		v33 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(37376);
				ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(26368);
				ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i6f31f8844f536495(cx, fp.wrapping_add(27648), v2[0], v2[1], v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `wv_seeds`, called.
pub(super) unsafe extern "C" fn i1bac33b4702c96c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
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
								v63 = i6e79e3c2ef9106a0(cx, fp.wrapping_add(2048), v10[0], v10[1], a0, a2);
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
					v70 = i6e79e3c2ef9106a0(cx, fp.wrapping_add(2048), v10[0], v10[1], a0, a2);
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

/// `house_header_items`'s chunk of every lane.
pub(super) unsafe fn i1be3298c111691e8(cx: Cx) {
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
	i6c3fa566d7ab6398(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_tab`, called.
pub(super) unsafe extern "C" fn i1be46cffea65c20f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a22: u64) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	v0 = k;
	v26 = (fp as u64).wrapping_add(5632);
	v27 = v26.wrapping_add(8u64);
	v28 = (fp as u64).wrapping_add(11264);
	v29 = (fp as u64).wrapping_add(33280);
	iad4aa516bbb20d99(cx, fp.wrapping_add(22528), v0[0], v0[1], v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	v33 = (fp as u64).wrapping_add(16896);
	v34 = a22.wrapping_add(v33);
	v35 = v34.wrapping_add(8u64);
	core::ptr::copy((v28 as u64) as *const u8, (v35 as u64) as *mut u8, 168);
	(((v34.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `replace_rows_clear_inner`, called.
pub(super) unsafe extern "C" fn i1bf8d9bf9c3e907a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v8[0], v8[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v8[0], v8[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `house_adds`, called.
pub(super) unsafe extern "C" fn i1c3c07c176cb528e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v210: bool;
	let mut v162: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v232: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v267: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i02046eb0ff24ad87(cx, fp.wrapping_add(31744), v130[0], v130[1], a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = (fp as u64).wrapping_add(38144);
								v188 = (fp as u64).wrapping_add(91648);
								i8635b5492e585e0f(cx, fp.wrapping_add(73728), v106[0], v106[1], a0, a4, v187.wrapping_sub(v188));
								v191 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v193 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38144), 368);
								v198 = fla((fp as u64).wrapping_add(61952), 4);
								v200 = fla((fp as u64).wrapping_add(18688), 4);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(38144), &v106, 368);
								v203 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(31744), v106[0], v106[1], v179[0], v179[1], v179[2], v179[3]);
								(v206, v207, v208, v209) = (v106, v203, v104, v105);
								'l46: loop {
									'b55: {
										v210 = any(&v206);
										if v210 {
											v218 = cne_r(v207, splat(4294967295u32 as u32));
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b61: {
													if v220 {
														(v225, v226, v227) = (v219, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v228 = v226;
																v229 = and_r(v225, v228);
																v230 = any(&v229);
																if v230 {
																	v243 = i56aa21fd85eda3c0(cx, fp.wrapping_add(31744), v229[0], v229[1], a0, a4, v207[0], v207[1], v227);
																	v244 = 8u32.wrapping_mul(v227);
																	v245 = add_r(v181, splat(v244 as u32));
																	v248 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v229, v245), 1);
																	v251 = bsl_r(v229, eq64(v243, v248), v226);
																	v254 = v251;
																	break 'b66;
																} else {
																	v254 = v226;
																	break 'b66;
																}
															}
															v255 = bsl_r(v225, v254, v226);
															v256 = bic_r(v225, v208);
															v257 = any(&v256);
															if v257 {
																v259 = v227.wrapping_add(1u32);
																if v257 {
																	if ((v259 < 4u32)) {
																		(v225, v226, v227) = (v256, v255, v259);
																		continue 'l60;
																	} else {
																		v232 = v255;
																		break 'b61;
																	}
																} else {
																	v232 = v255;
																	break 'b61;
																}
															} else {
																v232 = v255;
																break 'b61;
															}
														}
													} else {
														v232 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v233 = bic_r(v219, v208);
												v234 = v232;
												v235 = and_r(v233, v234);
												v236 = bsl_r(v235, splat(if false { u32::MAX } else { 0 }), v209);
												v237 = orr_r(v208, v235);
												v238 = bic_r(v219, v237);
												v239 = any(&v238);
												if v239 {
													v267 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(31744), v238[0], v238[1], v179[0], v179[1], v179[2], v179[3]);
													(v206, v207, v208, v209) = (v238, v267, v237, v236);
													continue 'l46;
												} else {
													(v212, v213) = (v237, v236);
													break 'b55;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b55;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b55;
										}
									}
									v214 = bic_r(v106, v212);
									v215 = bsl_r(v214, splat(if true { u32::MAX } else { 0 }), v213);
									v96 = v215;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `packed_perm`, called.
pub(super) unsafe extern "C" fn i1cee01c26f5b80c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn i1cf9a4d8e360a582(cx: Cx) {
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
	i9886c336cc918fc8(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe extern "C" fn i1d01fee2f5f380f1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i0cabbe0a0052c585(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i155a4e818b410361(cx, fp.wrapping_add(27648), v2[0], v2[1], v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn i1d0714fab337a6b5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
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
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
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
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<2, 4>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = { let c0: R<2> = sub_r(v66, splat(v24 as u32)); i64b892ef5afb497f(cx, fp.wrapping_add(4096), v77[0], v77[1], a0, c0[0], c0[1], a1) };
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v98 = and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32));
			if v84 {
				(v49, v50, v51, v52) = (v83, v98, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `ranged_get`, called.
pub(super) unsafe extern "C" fn i1d2d5a094af672f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = { let c0: R<4> = add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i9d95321c1ed2d317(cx, fp.wrapping_add(3072), v52[0], v52[1], c0[0], c0[1], c0[2], c0[3], v47[0], v47[1]) };
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = { let c0: R<4> = add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i9d95321c1ed2d317(cx, fp.wrapping_add(3072), v63[0], v63[1], c0[0], c0[1], c0[2], c0[3], v47[0], v47[1]) };
			v75 = { let c0: R<4> = add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i9d95321c1ed2d317(cx, fp.wrapping_add(3072), v63[0], v63[1], c0[0], c0[1], c0[2], c0[3], v47[0], v47[1]) };
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `consolidate_encruns`'s chunk of every lane.
pub(super) unsafe fn i1d9c5f88bd31cd9a(cx: Cx) {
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
	if3ee67d6e17332a6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `k0_put`, called.
pub(super) unsafe extern "C" fn i1db6571f4fddd4ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v127: u64;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v122: R<2>;
	v1 = k;
	v24 = (l64(a0)[first(&v1) & 7] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(36u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla((fp as u64).wrapping_add(3328), 4);
					zrow((fp as u64).wrapping_add(3328), &v42, 36);
					{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v50 = fla((fp as u64).wrapping_add(3456), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v52 = fla((fp as u64).wrapping_add(3584), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v54 = fla((fp as u64).wrapping_add(3712), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v56 = fla((fp as u64).wrapping_add(3840), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = fla((fp as u64).wrapping_add(3968), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v60 = fla((fp as u64).wrapping_add(4096), 4);
					{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v62 = fla((fp as u64).wrapping_add(4224), 4);
					{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(4352), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v127 = v36.wrapping_shl(5u64 as u32);
					v67 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v68 = add64(a0, splat64(72u64 as u64));
					v70 = add64(v68, splat64(v35.wrapping_mul(8u64) as u64));
					v71 = lda_u64(v70, v42);
					v72 = lda_u32(v37, v42);
					{ let c0: R<2> = splat(0u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v42[0], v42[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
					v74 = lda_u64(v70, v42);
					v75 = lda_u32(v37, v42);
					{ let c0: R<2> = splat(1u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v42[0], v42[1], v74[0], v74[1], v74[2], v74[3], v75[0], v75[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3]) };
					v78 = cgt_r(v67, splat(2u32 as u32));
					v79 = and_r(v42, v78);
					v80 = any(&v79);
					if v80 {
						v88 = lda_u64(v70, v79);
						v89 = lda_u32(v37, v79);
						{ let c0: R<2> = splat(2u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v79[0], v79[1], v88[0], v88[1], v88[2], v88[3], v89[0], v89[1], c0[0], c0[1], a4[0], a4[1], a4[2], a4[3]) };
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v94 = cgt_r(v67, splat(3u32 as u32));
					v95 = and_r(v42, v94);
					v96 = any(&v95);
					if v96 {
						v98 = lda_u64(v70, v95);
						v99 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(3u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v98[0], v98[1], v98[2], v98[3], v99[0], v99[1], c0[0], c0[1], a5[0], a5[1], a5[2], a5[3]) };
						v101 = lda_u64(v70, v95);
						v102 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(4u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v101[0], v101[1], v101[2], v101[3], v102[0], v102[1], c0[0], c0[1], a6[0], a6[1], a6[2], a6[3]) };
						v104 = lda_u64(v70, v95);
						v105 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(5u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v104[0], v104[1], v104[2], v104[3], v105[0], v105[1], c0[0], c0[1], a7[0], a7[1], a7[2], a7[3]) };
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v109 = lda_u64(v70, v42);
				v110 = lda_u32(v37, v42);
				v112 = lda_u32(add64(a0, splat64(148u64 as u64)), v42);
				v114 = lda_u64_o(add64(v109, splat64(600u64 as u64)), v42);
				sta_u32_o(add64(v109, add64(v114, cat_w(mul_r(splat(4u32 as u32), v110), R([vdupq_n_u32(0); 2])))), v42, v112);
				i547a68874960ae16(cx, fp.wrapping_add(4608), v42[0], v42[1], v109[0], v109[1], v109[2], v109[3], v110[0], v110[1], v112[0], v112[1]);
				v122 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v122, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v83 = add64(a0, splat64(v36 as u64));
		v84 = lda_u32(v83, v1);
		sta_u32(v83, v1, add_r(v84, splat(1u32 as u32)));
		return ;
	} else {
		i1944658f8d8a4119(cx, fp.wrapping_add(0), v1[0], v1[1], v24, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a7[2], a7[3]);
		return ;
	}
}

/// `wv_proposed`, called.
pub(super) unsafe extern "C" fn i1dd9964ade22a885(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v182: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v184: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v185: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v271: u64;
	let mut v272: u64;
	let mut v281: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a4)[first(&v2) & 7] as u64);
		v30 = eq64(a4, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v2);
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v2);
				v42 = lda_u32_o(add64(v38, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v43 = id283bf94ed8b0df3(cx, fp.wrapping_add(63488), v2[0], v2[1], v36[0], v36[1], v36[2], v36[3], v42[0], v42[1]);
				v44 = lda_u64(v37, v2);
				v48 = lda_u32_o(add64(v44, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v50 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v48.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
				v51 = lda_u64(v37, v2);
				v52 = lda_u64(v35, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u64(v37, v2);
				v58 = cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(v56, v58), v2);
				v61 = (l64(v51)[first(&v2) & 7] as u64);
				v63 = eq64(v51, splat64(v61 as u64));
				v64 = bic_r(v2, v63);
				v65 = orr_r(v27, v64);
				v66 = (l64(v52)[first(&v2) & 7] as u64);
				v68 = eq64(v52, splat64(v66 as u64));
				v69 = bic_r(v2, v68);
				v70 = orr_r(v65, v69);
				v71 = (l64(v54)[first(&v2) & 7] as u64);
				v73 = eq64(v54, splat64(v71 as u64));
				v74 = bic_r(v2, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v2) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v2, v78);
				v80 = orr_r(v75, v79);
				v81 = any(&v80);
				if v81 {
					v87 = (fp as u64).wrapping_add(11008);
					v88 = (fp as u64).wrapping_add(82432);
					{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(63488), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v54[0], v54[1], v54[2], v54[3], v55[0], v55[1], v55[2], v55[3], v60[0], v60[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], v87.wrapping_sub(v88)) };
					break 'b6;
				} else {
					v92 = (fp as u64).wrapping_add(11008);
					v93 = (fp as u64).wrapping_add(82432);
					i4e4f93f1cc6cfe81(cx, fp.wrapping_add(63488), v2[0], v2[1], v24, v61, v66, v71, v76, v60[0], v60[1], 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v92.wrapping_sub(v93));
					break 'b6;
				}
			}
			v97 = fla((fp as u64).wrapping_add(11008), 280);
			v98 = lda_u64(v53, v2);
			v99 = lda_u64(v53, v2);
			v101 = lda_u32_o(add64(v99, splat64(324u64 as u64)), v2);
			v108 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v101, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v110 = i135cd9dedcf65d97(cx, fp.wrapping_add(63488), v2[0], v2[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], v43[0], v43[1], v50[0], v50[1], v108[0], v108[1]);
			v112 = ceq_r(v110, splat(4294967295u32 as u32));
			v113 = and_r(v2, v112);
			v114 = bic_r(v2, v113);
			v115 = any(&v114);
			if v115 {
				v117 = ceq_r(v50, splat(4u32 as u32));
				v118 = lda_u64(v35, v114);
				v125 = lda_u32_o(add64(v118, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v114);
				v126 = ceq_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v117, v126);
				v129 = and_r(v114, v128);
				v130 = orr_r(v113, v129);
				v131 = bic_r(v114, v130);
				v132 = any(&v131);
				if v132 {
					'b15: {
						v135 = v117;
						v136 = and_r(v131, v135);
						v137 = bic_r(v131, v135);
						v138 = any(&v136);
						if v138 {
							v141 = v126;
							v142 = bic_r(v136, v141);
							v143 = any(&v142);
							if v143 {
								'b19: {
									v157 = fla((fp as u64).wrapping_add(69376), 80);
									v158 = (l64(a0)[first(&v142) & 7] as u64);
									v160 = eq64(a0, splat64(v158 as u64));
									v161 = bic_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = (fp as u64).wrapping_add(69376);
										v166 = (fp as u64).wrapping_add(81408);
										i6098d306b71ec322(cx, fp.wrapping_add(72704), v142[0], v142[1], a0[0], a0[1], a0[2], a0[3], v125[0], v125[1], v165.wrapping_sub(v166));
										break 'b19;
									} else {
										v170 = (fp as u64).wrapping_add(69376);
										v171 = (fp as u64).wrapping_add(81408);
										i0cbfdec812daf0ed(cx, fp.wrapping_add(72704), v142[0], v142[1], v158, v125[0], v125[1], v170.wrapping_sub(v171));
										break 'b19;
									}
								}
								v176 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v177 = bsl_r(v142, v176, splat(0u32 as u32));
								v146 = v177;
								break 'b15;
							} else {
								v146 = splat(0u32 as u32);
								break 'b15;
							}
						} else {
							v146 = splat(v22 as u32);
							break 'b15;
						}
					}
					v147 = bsl_r(v137, splat(0u32 as u32), v146);
					v148 = fla((fp as u64).wrapping_add(29952), 368);
					v149 = fla((fp as u64).wrapping_add(41728), 368);
					v150 = (fp as u64).wrapping_add(41728);
					v151 = (fp as u64).wrapping_add(98304);
					i9f6eba39ae8f3926(cx, fp.wrapping_add(63488), v131[0], v131[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v150.wrapping_sub(v151));
					cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41728), &v131, 368);
					v155 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(63488), v131[0], v131[1], v148[0], v148[1], v148[2], v148[3]);
					(v179, v180, v181) = (v131, v155, splat(0u32 as u32));
					'l18: loop {
						'b24: {
							v182 = any(&v179);
							if v182 {
								v188 = cne_r(v180, splat(4294967295u32 as u32));
								v189 = and_r(v179, v188);
								v190 = any(&v189);
								if v190 {
									'b29: {
										v193 = and_r(v189, v135);
										v194 = any(&v193);
										if v194 {
											'b30: {
												v197 = cge_r(v180, v147);
												v198 = v197;
												v199 = bic_r(v193, v198);
												v200 = any(&v199);
												if v200 {
													v210 = i941aa7cf90b2bc34(cx, fp.wrapping_add(63488), v199[0], v199[1], a0[0], a0[1], a0[2], a0[3], v125[0], v125[1], v180[0], v180[1]);
													v212 = bsl_r(v199, ceq_r(v210, R([vdupq_n_u32(0); 2])), v197);
													v215 = v212;
													break 'b30;
												} else {
													v215 = v197;
													break 'b30;
												}
											}
											v216 = bsl_r(v193, v215, v117);
											v203 = v216;
											break 'b29;
										} else {
											v203 = v117;
											break 'b29;
										}
									}
									'b35: {
										v204 = v203;
										v205 = and_r(v189, v204);
										v206 = bic_r(v189, v205);
										v207 = bic_r(v206, v130);
										v208 = any(&v207);
										if v208 {
											v218 = i3b9f2007c8f3832c(cx, fp.wrapping_add(63488), v207[0], v207[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1]);
											v220 = ceq_r(v218, R([vdupq_n_u32(0); 2]));
											v221 = and_r(v207, v220);
											v222 = orr_r(v205, v221);
											v223 = bic_r(v207, v222);
											v224 = bic_r(v223, v130);
											v225 = any(&v224);
											if v225 {
												'b40: {
													v232 = lda_u64(v37, v224);
													v233 = lda_u64(v35, v224);
													v234 = lda_u64(v53, v224);
													v235 = lda_u64(v37, v224);
													v237 = lda_u32(add64(v235, v58), v224);
													v238 = fla((fp as u64).wrapping_add(53760), 280);
													v239 = (l64(a0)[first(&v224) & 7] as u64);
													v241 = eq64(a0, splat64(v239 as u64));
													v242 = bic_r(v224, v241);
													v243 = (l64(v232)[first(&v224) & 7] as u64);
													v245 = eq64(v232, splat64(v243 as u64));
													v246 = bic_r(v224, v245);
													v247 = orr_r(v242, v246);
													v248 = (l64(v233)[first(&v224) & 7] as u64);
													v250 = eq64(v233, splat64(v248 as u64));
													v251 = bic_r(v224, v250);
													v252 = orr_r(v247, v251);
													v253 = (l64(v234)[first(&v224) & 7] as u64);
													v255 = eq64(v234, splat64(v253 as u64));
													v256 = bic_r(v224, v255);
													v257 = orr_r(v252, v256);
													v258 = (l64(v55)[first(&v224) & 7] as u64);
													v260 = eq64(v55, splat64(v258 as u64));
													v261 = bic_r(v224, v260);
													v262 = orr_r(v257, v261);
													v263 = any(&v262);
													if v263 {
														v266 = (fp as u64).wrapping_add(53760);
														v267 = (fp as u64).wrapping_add(82432);
														{ let c0: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(63488), v224[0], v224[1], a0[0], a0[1], a0[2], a0[3], v232[0], v232[1], v232[2], v232[3], v233[0], v233[1], v233[2], v233[3], v234[0], v234[1], v234[2], v234[3], v55[0], v55[1], v55[2], v55[3], c0[0], c0[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1], v237[0], v237[1], v266.wrapping_sub(v267)) };
														break 'b40;
													} else {
														v271 = (fp as u64).wrapping_add(53760);
														v272 = (fp as u64).wrapping_add(82432);
														{ let c0: R<2> = splat(4294967295u32 as u32); i316f1022f8ddad75(cx, fp.wrapping_add(63488), v224[0], v224[1], v239, v243, v248, v253, v258, c0[0], c0[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1], v237[0], v237[1], v271.wrapping_sub(v272)) };
														break 'b40;
													}
												}
												v277 = { let c0: R<2> = add_r(a5, v181); i3342f26e96069ab5(cx, fp.wrapping_add(63488), v224[0], v224[1], v238[0], v238[1], v238[2], v238[3], a1[0], a1[1], a2[0], a2[1], false, a4[0], a4[1], a4[2], a4[3], c0[0], c0[1]) };
												v279 = bsl_r(v224, add_r(v181, v277), v181);
												v228 = v279;
												break 'b35;
											} else {
												v228 = v181;
												break 'b35;
											}
										} else {
											v228 = v181;
											break 'b35;
										}
									}
									v229 = bic_r(v189, v130);
									v230 = any(&v229);
									if v230 {
										v281 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(63488), v229[0], v229[1], v148[0], v148[1], v148[2], v148[3]);
										(v179, v180, v181) = (v229, v281, v228);
										continue 'l18;
									} else {
										v184 = v228;
										break 'b24;
									}
								} else {
									v184 = v181;
									break 'b24;
								}
							} else {
								v184 = v181;
								break 'b24;
							}
						}
						v185 = bsl_r(v131, v184, splat(0u32 as u32));
						v85 = v185;
						break 'b5;
					}
				} else {
					v85 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v85 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v83 = i7703c24ed5015788(cx, fp.wrapping_add(0), v2[0], v2[1], v24, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v28, a5[0], a5[1]);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn i1e355c3b1ef0b95b(cx: Cx) {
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
	idfb29a7a8a76d703(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `po_colset`, called.
pub(super) unsafe extern "C" fn i1e3e3ceafd9b5f29(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v48: u32;
	v1 = k;
	v51 = fla((fp as u64).wrapping_add(0), 4);
	v52 = (fp as u64).wrapping_add(0);
	v53 = a2.wrapping_sub(v52);
	v54 = add64(v51, splat64(v53 as u64));
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(splat(v12 as u32), a0);
				v21 = and_r(v18, splat(if ((v12 < 16u32)) { u32::MAX } else { 0 }));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((v12 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = (v12 as u64);
							v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v40 = bsl_w(v30, orr_r(v13, shlv64(splat64(v34 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
							v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							{ let v = add_r(v41, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v30, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v48 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v22, v48, v46);
						continue 'l1;
					} else {
						v16 = v46;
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
		return v16;
	}
}

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn i1e88da277d5705ad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v18 = idb86b833c9d4c261(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v17[0], v17[1], a3[0], a3[1], 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v26 = clt_r(v19, v24);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, v24);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v28);
			v38 = add_r(v24, mul_r(v31, v36));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (l64(a0)[first(&v52) & 7] as u64);
					v54 = (l64(a1)[first(&v52) & 7] as u64);
					v55 = (l64(a2)[first(&v52) & 7] as u64);
					v56 = (words2(a3)[first(&v52) & 7] as u32);
					v57 = ibdfec9902d14ba94(cx, fp.wrapping_add(2048), v52[0], v52[1], v53, v54, v55, 0u32, v56);
					v58 = bsl_r(v52, splat(v57 as u32), v45);
					v59 = bic_r(v43, v52);
					(v43, v44, v45) = (v59, v52, v58);
					continue 'l3;
				} else {
					v62 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v62;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i1eacfd0997931176(cx: Cx) {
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
	icd98e229fd62dbfb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn i1ec2a3d68c9f643c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(8192), 368);
					v34 = lda_u32(v21, v26);
					v35 = fla((fp as u64).wrapping_add(19968), 368);
					v36 = (l64(a0)[first(&v26) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words2(v34)[first(&v26) & 7] as u32);
						v44 = (fp as u64).wrapping_add(19968);
						v45 = (fp as u64).wrapping_add(63488);
						i98fcb3840992d750(cx, fp.wrapping_add(32768), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], v43, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v44.wrapping_sub(v45));
						break 'b8;
					} else {
						v49 = (words2(v34)[first(&v26) & 7] as u32);
						v50 = (fp as u64).wrapping_add(19968);
						v51 = (fp as u64).wrapping_add(63488);
						ife57c07d947a6150(cx, fp.wrapping_add(32768), v26[0], v26[1], v36, v49, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v50.wrapping_sub(v51));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v26, 368);
				v56 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(32768), v26[0], v26[1], v33[0], v33[1], v33[2], v33[3]);
				(v58, v59, v60, v61) = (v26, v56, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v62 = any(&v58);
						if v62 {
							v70 = cne_r(v59, splat(4294967295u32 as u32));
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b17: {
									v75 = lda_u32(v21, v71);
									v76 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(32768), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v59[0], v59[1], c0[0], c0[1]) };
									v77 = eq64(v76, a3);
									v78 = v77;
									v79 = and_r(v71, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lda_u32(v21, v79);
										v84 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(32768), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v83[0], v83[1], v59[0], v59[1], c0[0], c0[1]) };
										v86 = bsl_r(v79, eq64(v84, a4), v77);
										v89 = v86;
										break 'b17;
									} else {
										v89 = v77;
										break 'b17;
									}
								}
								'b20: {
									v90 = v89;
									v91 = and_r(v71, v90);
									v92 = any(&v91);
									if v92 {
										v94 = lda_u32(v21, v91);
										v95 = { let c0: R<2> = splat(4u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(32768), v91[0], v91[1], a0[0], a0[1], a0[2], a0[3], v94[0], v94[1], v59[0], v59[1], c0[0], c0[1]) };
										v97 = bsl_r(v91, eq64(v95, a5), v89);
										v100 = v97;
										break 'b20;
									} else {
										v100 = v89;
										break 'b20;
									}
								}
								'b23: {
									v101 = v100;
									v102 = and_r(v71, v101);
									v103 = any(&v102);
									if v103 {
										v105 = lda_u32(v21, v102);
										v106 = { let c0: R<2> = splat(5u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(32768), v102[0], v102[1], a0[0], a0[1], a0[2], a0[3], v105[0], v105[1], v59[0], v59[1], c0[0], c0[1]) };
										v108 = bsl_r(v102, (lo::<2, 4>(v106)), v60);
										v109 = orr_r(v61, v102);
										(v112, v113) = (v109, v108);
										break 'b23;
									} else {
										(v112, v113) = (v61, v60);
										break 'b23;
									}
								}
								v114 = bic_r(v71, v112);
								v115 = any(&v114);
								if v115 {
									v117 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(32768), v114[0], v114[1], v33[0], v33[1], v33[2], v33[3]);
									(v58, v59, v60, v61) = (v114, v117, v113, v112);
									continue 'l9;
								} else {
									(v64, v65) = (v112, v113);
									break 'b14;
								}
							} else {
								(v64, v65) = (v61, v60);
								break 'b14;
							}
						} else {
							(v64, v65) = (v61, v60);
							break 'b14;
						}
					}
					v66 = bic_r(v26, v64);
					v67 = bsl_r(v66, splat(4294967295u32 as u32), v65);
					v31 = v67;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i589ba6386a44d88f(cx, fp.wrapping_add(0), v0[0], v0[1], v15, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `sk_end_few`, called.
pub(super) unsafe extern "C" fn i1ec3d20750621410(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v214: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v215: u64;
	let mut v167: u32;
	let mut v224: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: i64;
	let mut v240: i64;
	let mut v258: u32;
	let mut v250: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: u8;
	let mut v271: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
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
			v131 = i44a4bba6207acdb5(cx, fp.wrapping_add(2560), v65[0], v65[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i87aa60ef1b81029b(cx, fp.wrapping_add(2560), v176[0], v176[1], a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								if8f66ef7334bead1(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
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
				v198 = i7f1246e62f0ff73a(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				if v184 {
					v214 = 0u32;
					'l56: loop {
						v215 = a0.wrapping_add(51536u64);
						(((v215.wrapping_add((((v214 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v224 = v214.wrapping_add(1u32);
							if v184 {
								if ((v224 < 8192u32)) {
									v214 = v224;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v232 = 0u32;
						'l79: loop {
							v233 = a0.wrapping_add(1360u64);
							v236 = v233.wrapping_add((((v232 as u64)).wrapping_mul(16u64)));
							v238 = (((v236.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v240 = (((v236.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							if6de7a2e82308373(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, v238, ((v240 as u64)));
							if v184 {
								v250 = v232.wrapping_add(1u32);
								if v184 {
									if ((v250 < v32)) {
										v232 = v250;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i570c02e3a35ada10(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				if v184 {
					v258 = 0u32;
					'l84: loop {
						v259 = a0.wrapping_add(80u64);
						v261 = v259.wrapping_add(((v258 as u64)));
						v262 = i5f81e13174595c68(cx, fp.wrapping_add(3584), v177[0], v177[1], a0, v258);
						(((v261 as u64)) as *mut u8).write_unaligned(v262);
						if v184 {
							v271 = v258.wrapping_add(1u32);
							if v184 {
								if ((v271 < 256u32)) {
									v258 = v271;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

