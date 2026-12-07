//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2fe5fbd5f16881d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 2]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(a2 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `ch_derived`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i304a005a8774c77c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(176u64 as u64));
			v18 = lda_u32(v17, v2);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = and_r(v2, v20);
			v22 = bic_r(v2, v21);
			v23 = any(&v22);
			if v23 {
				'b10: {
					v29 = lda_u32(v17, v22);
					v31 = ceq_r(v29, splat(4294967295u32 as u32));
					v32 = bic_r(v22, v31);
					v33 = any(&v32);
					if v33 {
						'b11: {
							v36 = fla((fp as u64).wrapping_add(14080), 80);
							v37 = (l64(a0)[first(&v32) & 7] as u64);
							v39 = eq64(a0, splat64(v37 as u64));
							v40 = bic_r(v32, v39);
							v41 = any(&v40);
							if v41 {
								v46 = (fp as u64).wrapping_add(14080);
								v47 = (fp as u64).wrapping_add(26112);
								ibf84db66cec597e9(cx, fp.wrapping_add(17408), v32, a0, v29, v46.wrapping_sub(v47));
								break 'b11;
							} else {
								v51 = (fp as u64).wrapping_add(14080);
								v52 = (fp as u64).wrapping_add(26112);
								i65c45821d81e97ad(cx, fp.wrapping_add(17408), v32, v37, v29, v51.wrapping_sub(v52));
								break 'b11;
							}
						}
						v57 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v58 = bsl_r(v32, v57, splat(0u32 as u32));
						v44 = v58;
						break 'b10;
					} else {
						v44 = splat(0u32 as u32);
						break 'b10;
					}
				}
				(v60, v61, v62, v63) = (v22, 0u32, splat(if false { u32::MAX } else { 0 }), v21);
				'l12: loop {
					'b17: {
						v64 = any(&v60);
						if v64 {
							v72 = clt_r(splat(v61 as u32), v44);
							v73 = and_r(v60, v72);
							v74 = any(&v73);
							if v74 {
								'b20: {
									v77 = lda_u32(v17, v73);
									v78 = i78e5f4b3866cce9e(cx, fp.wrapping_add(8192), v73, a0, v77, splat(v61 as u32));
									v79 = v78;
									v80 = and_r(v73, v79);
									v81 = any(&v80);
									if v81 {
										v84 = lda_u32(v17, v80);
										v85 = i92a77de643c91a0a(cx, fp.wrapping_add(8192), v80, a0, v84, splat(v61 as u32), splat(2u32 as u32));
										v87 = bsl_r(v80, eq64(v85, a1), v78);
										v90 = v87;
										break 'b20;
									} else {
										v90 = v78;
										break 'b20;
									}
								}
								v91 = v90;
								v92 = and_r(v73, v91);
								v93 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v62);
								v94 = orr_r(v63, v92);
								v95 = bic_r(v73, v94);
								v96 = any(&v95);
								if v96 {
									v98 = v61.wrapping_add(1u32);
									(v60, v61, v62, v63) = (v95, v98, v93, v94);
									continue 'l12;
								} else {
									(v66, v67) = (v94, v93);
									break 'b17;
								}
							} else {
								(v66, v67) = (v63, v62);
								break 'b17;
							}
						} else {
							(v66, v67) = (v63, v62);
							break 'b17;
						}
					}
					v68 = bic_r(v22, v66);
					v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v67);
					v27 = v69;
					break 'b5;
				}
			} else {
				v27 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i3c9053c5bfdfed73(cx, fp.wrapping_add(0), v2, v11, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `rel_create`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30600b7034ae6eba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v38: R<2>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = ia288e0eaed13e103(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words2(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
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
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = i099898f9d795cf92(cx, fp.wrapping_add(3584), v30, a6);
			iffafcd94362b3d4d(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			iffafcd94362b3d4d(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `wv_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i306a8f06b418fd89(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = ic705dfdcf67fdde9(cx, fp.wrapping_add(2048), v1, a0, splat64(a1 as u64), splat64(a2 as u64), a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i15af50fa3127a620(cx, fp.wrapping_add(2048), v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30c62956fde7eeaf(cx: Cx) {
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
	ic85a9b9139d39062(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30d8e1c67141abcd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i2674ddb1178fa245(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rx_feed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30e19c43ae4a988f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) {
	let mut v10: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v227: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v251: bool;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v310: bool;
	'b3: {
		v10 = k;
		v38 = add64(a0, splat64(40u64 as u64));
		v39 = lda_u32(v38, v10);
		v41 = ceq_r(v39, splat(0u32 as u32));
		v42 = and_r(v10, v41);
		v43 = bic_r(v10, v41);
		v44 = any(&v42);
		if v44 {
			if3cd603f5daac18c(cx, fp.wrapping_add(3584), v42, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v49 = any(&v43);
	if v49 {
		'b8: {
			v52 = ceq_r(v39, splat(1u32 as u32));
			v53 = and_r(v43, v52);
			v54 = bic_r(v43, v52);
			v55 = any(&v53);
			if v55 {
				v58 = add64(a0, splat64(56u64 as u64));
				v59 = cge_r(a1, splat(48u32 as u32));
				v62 = and_r(and_r(v59, cle_r(a1, splat(57u32 as u32))), splat(1));
				v63 = lda_u32(v58, v53);
				sta_u32(v58, v53, orr_r(v63, v62));
				sta_u32(v38, v53, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v69 = any(&v54);
		if v69 {
			'b13: {
				v71 = ceq_r(v39, splat(2u32 as u32));
				v74 = and_r(v71, ceq_r(a1, splat(63u32 as u32)));
				v75 = and_r(v54, v74);
				v76 = bic_r(v54, v74);
				v77 = any(&v75);
				if v77 {
					sta_u32(v38, v75, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v83 = any(&v76);
			if v83 {
				'b18: {
					v85 = ceq_r(v39, splat(3u32 as u32));
					v88 = and_r(v85, ceq_r(a1, splat(80u32 as u32)));
					v89 = and_r(v76, v88);
					v90 = bic_r(v76, v88);
					v91 = any(&v89);
					if v91 {
						sta_u32(v38, v89, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v97 = any(&v90);
				if v97 {
					'b23: {
						v99 = ceq_r(v39, splat(4u32 as u32));
						v100 = orr_r(v85, v99);
						v103 = and_r(v100, ceq_r(a1, splat(60u32 as u32)));
						v104 = and_r(v90, v103);
						v105 = bic_r(v90, v103);
						v106 = any(&v104);
						if v106 {
							sta_u32(v38, v104, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v112 = any(&v105);
					if v112 {
						'b28: {
							v116 = orr_r(orr_r(v71, v85), v99);
							v117 = and_r(v105, v116);
							v118 = bic_r(v105, v116);
							v119 = any(&v117);
							if v119 {
								if3cd603f5daac18c(cx, fp.wrapping_add(3584), v117, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v125 = any(&v118);
						if v125 {
							'b33: {
								v127 = ceq_r(v39, splat(5u32 as u32));
								v128 = ceq_r(a1, splat(61u32 as u32));
								v130 = orr_r(v128, ceq_r(a1, splat(33u32 as u32)));
								v131 = ceq_r(a1, splat(62u32 as u32));
								v134 = and_r(v127, orr_r(v130, v131));
								v135 = and_r(v118, v134);
								v136 = bic_r(v118, v134);
								v137 = any(&v135);
								if v137 {
									sta_u32(v38, v135, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v143 = any(&v136);
							if v143 {
								'b40: {
									v145 = v127;
									v146 = and_r(v136, v145);
									v147 = bic_r(v136, v145);
									v148 = any(&v146);
									if v148 {
										'b41: {
											sta_u32(v38, v146, splat(6u32 as u32));
											v152 = fla((fp as u64).wrapping_add(4352), 40);
											cpy(at((fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v146, 24);
											v155 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v146);
											v156 = fla((fp as u64).wrapping_add(5632), 40);
											v157 = add64(v156, splat64(0u64 as u64));
											cpy(at((fp as u64).wrapping_add(5632).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(4352).wrapping_add(0u64), iota(0), 40), &v146, 24);
											stj_u32(v146, v155, |j| (((fp as u64).wrapping_add(5632).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											v168 = fla((fp as u64).wrapping_add(1536), 4);
											cpy(l64(a0), at((fp as u64).wrapping_add(5632), iota(0), 40), &v146, 40);
											v171 = add64(a0, splat64(60u64 as u64));
											sta_u32(v171, v146, splat(1u32 as u32));
											v173 = lda_u32(v171, v146);
											v174 = cne_r(v173, splat(0u32 as u32));
											v175 = v174;
											v176 = and_r(v146, v175);
											v177 = any(&v176);
											if v177 {
												v182 = i876086cd256e5123(cx, fp.wrapping_add(4608), v176, a0);
												v185 = bsl_r(v176, ceq_r(v182, a1), v174);
												v188 = v185;
												break 'b41;
											} else {
												v188 = v174;
												break 'b41;
											}
										}
										sta_u32(v171, v146, and_r(v188, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v180 = any(&v147);
								if v180 {
									'b48: {
										v192 = ceq_r(v39, splat(6u32 as u32));
										v194 = and_r(v192, v131);
										v195 = and_r(v147, v194);
										v196 = bic_r(v147, v194);
										v197 = any(&v195);
										if v197 {
											'b49: {
												v201 = lda_u32(add64(a0, splat64(60u64 as u64)), v195);
												v202 = cne_r(v201, splat(0u32 as u32));
												v203 = v202;
												v204 = and_r(v195, v203);
												v205 = any(&v204);
												if v205 {
													v210 = i876086cd256e5123(cx, fp.wrapping_add(3584), v204, a0);
													v212 = bsl_r(v204, ceq_r(v210, splat((-1i64 as i32) as u32)), v202);
													v215 = v212;
													break 'b49;
												} else {
													v215 = v202;
													break 'b49;
												}
											}
											'b56: {
												v216 = v215;
												v217 = and_r(v195, v216);
												v218 = add64(a0, splat64(52u64 as u64));
												v219 = lda_u32(v218, v217);
												v222 = and_r(v215, ceq_r(v219, splat(4294967295u32 as u32)));
												v223 = and_r(v195, v222);
												v224 = any(&v223);
												if v224 {
													v227 = lda_u32(add64(a0, splat64(48u64 as u64)), v223);
													sta_u32(v218, v223, v227);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v231 = add64(a0, splat64(48u64 as u64));
											v232 = lda_u32(v231, v195);
											sta_u32(v231, v195, add_r(v232, splat(1u32 as u32)));
											sta_u32(v38, v195, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v208 = any(&v196);
									if v208 {
										'b59: {
											v237 = v192;
											v238 = and_r(v196, v237);
											v239 = bic_r(v196, v237);
											v240 = any(&v238);
											if v240 {
												'b60: {
													v243 = add64(a0, splat64(60u64 as u64));
													v244 = lda_u32(v243, v238);
													v245 = cne_r(v244, splat(0u32 as u32));
													v246 = v245;
													v247 = and_r(v238, v246);
													v248 = any(&v247);
													if v248 {
														v253 = i876086cd256e5123(cx, fp.wrapping_add(4608), v247, a0);
														v256 = bsl_r(v247, ceq_r(v253, a1), v245);
														v259 = v256;
														break 'b60;
													} else {
														v259 = v245;
														break 'b60;
													}
												}
												sta_u32(v243, v238, and_r(v259, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v251 = any(&v239);
										if v251 {
											'b65: {
												v263 = ceq_r(v39, splat(7u32 as u32));
												v266 = and_r(v263, ceq_r(a1, splat(94u32 as u32)));
												v267 = and_r(v239, v266);
												v268 = bic_r(v239, v266);
												v269 = any(&v267);
												if v269 {
													sta_u32(v38, v267, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v275 = any(&v268);
											if v275 {
												'b70: {
													v278 = orr_r(v263, ceq_r(v39, splat(8u32 as u32)));
													v281 = and_r(v278, ceq_r(a1, splat(93u32 as u32)));
													v282 = and_r(v268, v281);
													v283 = bic_r(v268, v281);
													v284 = any(&v282);
													if v284 {
														sta_u32(v38, v282, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v290 = any(&v283);
												if v290 {
													'b75: {
														v293 = ceq_r(v39, splat(10u32 as u32));
														v294 = and_r(v283, v293);
														v295 = bic_r(v283, v293);
														v296 = any(&v294);
														if v296 {
															v299 = add64(a0, splat64(56u64 as u64));
															v300 = cge_r(a1, splat(48u32 as u32));
															v303 = and_r(and_r(v300, cle_r(a1, splat(57u32 as u32))), splat(1));
															v304 = lda_u32(v299, v294);
															sta_u32(v299, v294, orr_r(v304, v303));
															sta_u32(v38, v294, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v310 = any(&v295);
													if v310 {
														i565bd89aecef48e9(cx, fp.wrapping_add(3584), v295, a0, a1);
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
	} else {
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30e5a7d3a877311f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i4226138c877007b4(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31014b7b5441eaef(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	i9c8e94a77e689ade(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ia215259217eebe44(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i6109f43b296b50a5(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				i5034a73bdd5b3a4e(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				ic9d572c7ce1f165f(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				ibadb815a4ec54628(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i310f73a8bcc72b8f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v27: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v28: R<4>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32_o(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i76a67fe81132699f(cx, fp.wrapping_add(2048), v32, a0, a1, splat(v23 as u32));
							v38 = if3a19ac111e31064(cx, fp.wrapping_add(2048), v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = icb712607ec6cc54d(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = ie2f727685dd4cc0a(cx, fp.wrapping_add(0), v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `rr_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i318363063b47624c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: u64) {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 176);
	stj_u64(v1, add64(a0, a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 176)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 176);
	stj_u64(v1, add64(a2, a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 176)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 176);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 176)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 176);
	stj_u64(v1, a6, |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 176)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 176)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 176);
	if67d16dac7c02bda(cx, fp.wrapping_add(13312), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 176);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 176);
	return ;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3197ccf630c11a2b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: bool, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 368);
			v20 = (fp as u64).wrapping_add(20736);
			v21 = (fp as u64).wrapping_add(64512);
			i4692a533aeef0f2c(cx, fp.wrapping_add(33792), v1, a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(20736), 368);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v28 = id6570d2641e8098e(cx, fp.wrapping_add(33792), v1, v19);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = i874e253c314a16cf(cx, fp.wrapping_add(33792), v41, a0, splat(v15 as u32), v33, splat(2u32 as u32));
							v46 = i874e253c314a16cf(cx, fp.wrapping_add(33792), v41, a0, splat(v15 as u32), v33, splat(3u32 as u32));
							v47 = (!a3);
							if v47 {
								v50 = lt64s(a4, v45);
								v51 = eq64(a4, v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(a5, v46))), R([vdupq_n_u32(0); 2])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = id6570d2641e8098e(cx, fp.wrapping_add(33792), v41, v19);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31b8f4aae5fda1a7(cx: Cx) {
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
	ie27dcf0018b38de3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_kf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31b9d91d94558231(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v0: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(7936), 216);
	cpy(at((fp as u64).wrapping_add(7936), iota(0), 216), l64(a0), &v0, 176);
	v26 = lda_u64(a1, v0);
	v28 = eq64(v26, splat64(18446744073709551615u64 as u64));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, (lo::<2, 4>(v26)), splat(4294967295u32 as u32));
	v33 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	v38 = bsl_r(v36, (lo::<2, 4>(v33)), splat(4294967295u32 as u32));
	v40 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v42 = eq64(v40, splat64(18446744073709551615u64 as u64));
	v43 = bic_r(v0, v42);
	v45 = bsl_r(v43, (lo::<2, 4>(v40)), splat(4294967295u32 as u32));
	v47 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v49 = eq64(v47, splat64(18446744073709551615u64 as u64));
	v50 = bic_r(v0, v49);
	v52 = bsl_r(v50, (lo::<2, 4>(v47)), splat(4294967295u32 as u32));
	v54 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v56 = eq64(v54, splat64(18446744073709551615u64 as u64));
	v57 = bic_r(v0, v56);
	v59 = bsl_r(v57, (lo::<2, 4>(v54)), splat(4294967295u32 as u32));
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	v66 = bsl_r(v64, (lo::<2, 4>(v61)), splat(4294967295u32 as u32));
	v68 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v70 = eq64(v68, splat64(18446744073709551615u64 as u64));
	v71 = bic_r(v0, v70);
	v73 = bsl_r(v71, (lo::<2, 4>(v68)), splat(4294967295u32 as u32));
	v75 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v77 = eq64(v75, splat64(18446744073709551615u64 as u64));
	v78 = bic_r(v0, v77);
	v80 = bsl_r(v78, (lo::<2, 4>(v75)), splat(4294967295u32 as u32));
	v82 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v84 = eq64(v82, splat64(18446744073709551615u64 as u64));
	v85 = bic_r(v0, v84);
	v87 = bsl_r(v85, (lo::<2, 4>(v82)), splat(4294967295u32 as u32));
	v88 = fla((fp as u64).wrapping_add(14848), 216);
	v89 = add64(splat64(a2 as u64), v88);
	v90 = add64(v89, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(7936).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, v31, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v38, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v45, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v59, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v66, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v73, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v80, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v87, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31edda633f722c6a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i4aa0fb577885c8db(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `due_to_merge`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i320f7897c346221a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v24: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: bool;
	'b4: {
		v2 = k;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, a2, 1u32);
			'l3: loop {
				v15 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v2, a0, v12);
				v17 = (((v15.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				v19 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v20 = v17.wrapping_add(v19);
				if ((v13 <= v20.checked_div(2u32).unwrap_or(0))) {
					v24 = v14;
					break 'b4;
				} else {
					v29 = v13.wrapping_add(v20);
					v30 = v14.wrapping_add(1u32);
					v31 = (fp as u64).wrapping_add(7424);
					v32 = (fp as u64).wrapping_add(19456);
					ic3c611bb678d94ac(cx, fp.wrapping_add(10752), v2, a0, v12, v31.wrapping_sub(v32));
					v36 = (((v31.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v37 = any(&v2);
					if v37 {
						if ((v36 != 4294967295u32)) {
							(v12, v13, v14) = (v36, v29, v30);
							continue 'l3;
						} else {
							v24 = v30;
							break 'b4;
						}
					} else {
						v24 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v24 = 1u32;
			break 'b4;
		}
	}
	return v24;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32327e564f37d827(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i8700638f15d95730(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `packed_perm`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32875d207fc0c85e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32a736d8ae529d9e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i6f01a10c82623b2d(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i6b5b0526b5c51fb3(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ifd02c3521498fe7e(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `po_key_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32dc5d4a9bda4482(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words2(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words2(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `ch_pattern_insert`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32e1f920ddc1d8dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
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

/// `wv_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i336ec2473b2294e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v130: R<4>;
	let mut v131: u32;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v155: u64;
	let mut v156: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v166: R<2>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v201: R<4>;
	let mut v231: u64;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = fla((fp as u64).wrapping_add(48128), 280);
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = (fp as u64).wrapping_add(48128);
			v39 = (fp as u64).wrapping_add(85504);
			i646b882dc6cc9f25(cx, fp.wrapping_add(66560), v3, a0, splat64(a1 as u64), splat64(a4 as u64), splat64(a7 as u64), splat64(a6 as u64), splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v38.wrapping_sub(v39));
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(48128);
			v44 = (fp as u64).wrapping_add(85504);
			i13a02aa057404d53(cx, fp.wrapping_add(66560), v3, v32, a1, a4, a7, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v43.wrapping_sub(v44));
			break 'b3;
		}
	}
	'b6: {
		v48 = fla((fp as u64).wrapping_add(9728), 280);
		cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(48128), &v3, 280);
		v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v53 = ceq_r(v52, splat(6u32 as u32));
		v56 = orr_r(v53, ceq_r(v52, splat(8u32 as u32)));
		v57 = and_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = icf3b1d2b1c83b1a0(cx, fp.wrapping_add(39936), v57, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v63, v64) = (v57, v60);
			break 'b6;
		} else {
			(v63, v64) = (v15, splat(v20 as u32));
			break 'b6;
		}
	}
	'b11: {
		v65 = bic_r(v3, v63);
		v66 = any(&v65);
		if v66 {
			'b14: {
				v68 = a7.wrapping_add(324u64);
				v69 = (((v68 as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v69 as u32), a8), splat(0u32 as u32))));
				v76 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v65, v73), 1);
				v78 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v80 = add_r(splat(v78 as u32), mul_r(splat(4u32 as u32), v76));
				v83 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v65, v80), 1);
				v84 = add_r(v83, splat(20u32 as u32));
				v87 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v65, v84), 1);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v65, v89);
				v91 = any(&v90);
				if v91 {
					v96 = ceq_r(v52, splat(3u32 as u32));
					v99 = orr_r(v96, ceq_r(v52, splat(4u32 as u32)));
					v100 = and_r(v90, v99);
					v101 = bsl_r(v100, splat(1u32 as u32), v64);
					v102 = orr_r(v63, v100);
					v103 = bic_r(v90, v102);
					v104 = any(&v103);
					if v104 {
						'b19: {
							v112 = cne_r(v52, splat(1u32 as u32));
							v115 = and_r(v112, cne_r(v52, splat(2u32 as u32)));
							v116 = and_r(v103, v115);
							v117 = any(&v116);
							if v117 {
								v120 = icf3b1d2b1c83b1a0(cx, fp.wrapping_add(39936), v116, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v121 = bsl_r(v116, v120, v101);
								v122 = orr_r(v102, v116);
								(v125, v126) = (v122, v121);
								break 'b19;
							} else {
								(v125, v126) = (v102, v101);
								break 'b19;
							}
						}
						v127 = bic_r(v103, v125);
						v128 = any(&v127);
						if v128 {
							'b29: {
								v130 = fla((fp as u64).wrapping_add(27904), 4);
								v131 = (((v68 as u64)) as *const u32).read_unaligned();
								v135 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v131 as u32), a8), splat(1u32 as u32))));
								v138 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v127, v135), 1);
								{ let v = v138; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v140 = fla((fp as u64).wrapping_add(28160), 176);
								v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v142 = fla((fp as u64).wrapping_add(33792), 176);
								v143 = (l64(a0)[first(&v127) & 7] as u64);
								v145 = eq64(a0, splat64(v143 as u64));
								v146 = bic_r(v127, v145);
								v147 = (l64(a2)[first(&v127) & 7] as u64);
								v149 = eq64(a2, splat64(v147 as u64));
								v150 = bic_r(v127, v149);
								v151 = orr_r(v146, v150);
								v152 = any(&v151);
								if v152 {
									v155 = (fp as u64).wrapping_add(33792);
									v156 = (fp as u64).wrapping_add(57856);
									i6799e2569bb93c88(cx, fp.wrapping_add(39936), v127, a0, a2, v141, splat64(a3 as u64), splat64(v30 as u64), v155.wrapping_sub(v156));
									break 'b29;
								} else {
									v160 = (fp as u64).wrapping_add(33792);
									v161 = (fp as u64).wrapping_add(57856);
									ic2c30bf890731b28(cx, fp.wrapping_add(39936), v127, v143, v147, v141, a3, v30, v160.wrapping_sub(v161));
									break 'b29;
								}
							}
							cpyb((fp as u64).wrapping_add(28160), (fp as u64).wrapping_add(33792), &v127, 176);
							v166 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v173 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v166), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v127);
							v175 = i2805b58d0db2b309(cx, fp.wrapping_add(39936), v127, splat64(a1 as u64), v140, v173, splat64(a7 as u64), a8, a9);
							v176 = bsl_r(v127, v175, v126);
							v177 = orr_r(v125, v127);
							(v107, v108) = (v177, v176);
							break 'b14;
						} else {
							(v107, v108) = (v125, v126);
							break 'b14;
						}
					} else {
						(v107, v108) = (v102, v101);
						break 'b14;
					}
				} else {
					(v107, v108) = (v63, v64);
					break 'b14;
				}
			}
			v109 = bic_r(v65, v107);
			v110 = any(&v109);
			if v110 {
				'b24: {
					v180 = ceq_r(v52, splat(1u32 as u32));
					v181 = and_r(v109, v180);
					v182 = any(&v181);
					if v182 {
						v185 = ic3e9f68a39379a70(cx, fp.wrapping_add(39936), v181, v48, a8, a9);
						v186 = bsl_r(v181, v185, v108);
						v187 = orr_r(v107, v181);
						(v190, v191) = (v187, v186);
						break 'b24;
					} else {
						(v190, v191) = (v107, v108);
						break 'b24;
					}
				}
				v192 = bic_r(v109, v190);
				v193 = any(&v192);
				if v193 {
					'b32: {
						v196 = ceq_r(v52, splat(2u32 as u32));
						v197 = and_r(v192, v196);
						v198 = any(&v197);
						if v198 {
							v201 = fla((fp as u64).wrapping_add(27904), 4);
							v231 = (fp as u64).wrapping_add(27904);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v203 = fla((fp as u64).wrapping_add(28160), 4);
							{ let p = ((fp as u64).wrapping_add(28160)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v197.0[r], v.0[r], o)); } }
							v205 = i0d9eebc7df6ca4ab(cx, fp.wrapping_add(39936), v197, v48, a8, a9, v231, v203);
							v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v207 = bsl_r(v197, v206, v191);
							v208 = orr_r(v190, v197);
							(v211, v212) = (v208, v207);
							break 'b32;
						} else {
							(v211, v212) = (v190, v191);
							break 'b32;
						}
					}
					v213 = bic_r(v192, v211);
					v214 = any(&v213);
					if v214 {
						v216 = ceq_r(v52, splat(3u32 as u32));
						v219 = orr_r(v216, ceq_r(v52, splat(4u32 as u32)));
						v220 = and_r(v213, v219);
						v221 = bsl_r(v220, splat(1u32 as u32), v212);
						v222 = orr_r(v211, v220);
						v223 = bic_r(v213, v222);
						v224 = any(&v223);
						if v224 {
							v227 = icf3b1d2b1c83b1a0(cx, fp.wrapping_add(39936), v223, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v228 = bsl_r(v223, v227, v221);
							v94 = v228;
							break 'b11;
						} else {
							v94 = v221;
							break 'b11;
						}
					} else {
						v94 = v212;
						break 'b11;
					}
				} else {
					v94 = v191;
					break 'b11;
				}
			} else {
				v94 = v108;
				break 'b11;
			}
		} else {
			v94 = v64;
			break 'b11;
		}
	}
	return v94;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i337be36c85b76aaf(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: bool;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v174: u32;
	let mut v170: u32;
	let mut v176: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v6, v62);
	v64 = bic_r(v6, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v64, v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v64, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v64, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v64, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v64, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v150 = (fp as u64).wrapping_add(32512);
								v151 = (fp as u64).wrapping_add(52224);
								i43014f04b738eec5(cx, fp.wrapping_add(37888), v117, v148, v144, v147, v150.wrapping_sub(v151));
								v155 = (((v150.wrapping_add(112u64) as u64)) as *const u32).read_unaligned();
								v157 = ((((v150.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v158 = bsl_r(v117, splat(v155 as u32), v86);
								v159 = bsl_r(v117, splat(if v157 { u32::MAX } else { 0 }), v87);
								v161 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v162 = if4d177b29973b08b(cx, fp.wrapping_add(37888), v117, v148, v161);
								v163 = v157;
								if v163 {
									(v166, v167, v168) = (0u32, v158, v159);
									break 'b27;
								} else {
									v174 = v155;
									(v166, v167, v168) = (v174, v158, v159);
									break 'b27;
								}
							} else {
								(v166, v167, v168) = (v46, v86, v87);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v166 as u32)))[first(&v64) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v64, v94, v170);
						if v65 {
							v176 = v85.wrapping_add(1u32);
							if v65 {
								if ((v176 < v49)) {
									(v85, v86, v87) = (v176, v167, v168);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v64);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i337fb9302c7c0916(cx: Cx) {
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
	i79bd029cceaeeede(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `made_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i338791f975873bfe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), a2));
		v15 = add_r(v14, splat(8u32 as u32));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v15), 1);
		v19 = add_r(v14, splat(12u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
		v24 = ceq_r(v18, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(328u32 as u32), v18);
			v30 = add_r(v29, v22);
			v31 = fla((fp as u64).wrapping_add(3840), 24);
			zrob((fp as u64).wrapping_add(3840), &v26, 24);
			stj_u64(v26, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3840)).wrapping_add(j as u64 * 24)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(3848), 24);
			stj_u32(v26, v29, |j| (((fp as u64).wrapping_add(3848)).wrapping_add(j as u64 * 24)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(3852), 24);
			stj_u32(v26, v30, |j| (((fp as u64).wrapping_add(3852)).wrapping_add(j as u64 * 24)) as *mut u8);
			v38 = fla((fp as u64).wrapping_add(3856), 24);
			stj_u8(v26, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(3856)).wrapping_add(j as u64 * 24)) as *mut u8);
			v40 = fla((fp as u64).wrapping_add(4608), 4);
			v42 = fla((fp as u64).wrapping_add(1792), 4);
			cpy(l64(a3), at((fp as u64).wrapping_add(3840), iota(0), 24), &v26, 24);
			v45 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v48;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i338ac02ca6427e76(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: i64;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<4>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<4>;
	let mut v291: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v278: R<4>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v37 = ceq_r(a3, splat(6u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v45 = lda_u64(add64(a1, splat64(16u64 as u64)), v38);
					v47 = ceq_r(a5, splat(1u32 as u32));
					v48 = bic_r(v38, v47);
					v52 = lda_u32_o(add64(v45, cat_w(bsl_r(v48, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v38);
					v54 = bsl_w(v38, cat_w(v52, R([vdupq_n_u32(0); 2])), a2);
					v55 = orr_r(v32, v38);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v32, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v33, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = cle_r(a3, splat(1u32 as u32));
					v64 = ceq_r(a5, splat(2u32 as u32));
					v66 = and_r(v63, v64);
					v67 = and_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = i426f93f960738a2a(cx, fp.wrapping_add(3584), v67, a1, a4);
						v77 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v71, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
						v79 = bsl_w(v67, cat_w(v77, R([vdupq_n_u32(0); 2])), v59);
						v80 = orr_r(v58, v67);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v58, v59);
						break 'b11;
					}
				}
				v85 = bic_r(v60, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = ceq_r(a3, splat(0u32 as u32));
						v89 = ceq_r(a5, splat(3u32 as u32));
						v91 = and_r(v88, v89);
						v92 = and_r(v85, v91);
						v93 = any(&v92);
						if v93 {
							v96 = add64(a1, splat64(8u64 as u64));
							v97 = lda_u64(v96, v92);
							v98 = add64(a1, splat64(40u64 as u64));
							v99 = lda_u64(v96, v92);
							v100 = idedff3ad721ba7f9(cx, fp.wrapping_add(2560), v92, v97, v98, v99, a4);
							v102 = bsl_w(v92, cat_w(v100, R([vdupq_n_u32(0); 2])), v84);
							v103 = orr_r(v83, v92);
							(v106, v107) = (v103, v102);
							break 'b16;
						} else {
							(v106, v107) = (v83, v84);
							break 'b16;
						}
					}
					v108 = bic_r(v85, v106);
					v109 = any(&v108);
					if v109 {
						'b21: {
							v113 = and_r(v88, ceq_r(a5, splat(4u32 as u32)));
							v114 = and_r(v108, v113);
							v115 = any(&v114);
							if v115 {
								v118 = add64(a1, splat64(8u64 as u64));
								v119 = lda_u64(v118, v114);
								v120 = add64(a1, splat64(40u64 as u64));
								v121 = lda_u64(v118, v114);
								v122 = i340d04e0364c7486(cx, fp.wrapping_add(2560), v114, v119, v120, v121, a4);
								v124 = bsl_w(v114, cat_w(v122, R([vdupq_n_u32(0); 2])), v107);
								v125 = orr_r(v106, v114);
								(v128, v129) = (v125, v124);
								break 'b21;
							} else {
								(v128, v129) = (v106, v107);
								break 'b21;
							}
						}
						v130 = bic_r(v108, v128);
						v131 = any(&v130);
						if v131 {
							'b26: {
								v133 = ceq_r(a3, splat(2u32 as u32));
								v134 = ceq_r(a3, splat(3u32 as u32));
								v135 = orr_r(v133, v134);
								v138 = and_r(v135, ceq_r(a5, splat(1u32 as u32)));
								v139 = and_r(v130, v138);
								v140 = any(&v139);
								if v140 {
									v143 = add64(a1, splat64(8u64 as u64));
									v144 = lda_u64(v143, v139);
									v145 = add64(a1, splat64(40u64 as u64));
									v146 = lda_u64(v143, v139);
									v147 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v139, v144, v145, v146, a4);
									v149 = ceq_r(v147, splat(4294967295u32 as u32));
									v150 = bic_r(v139, v149);
									v151 = bsl_r(v150, v147, splat(4294967295u32 as u32));
									v153 = ceq_r(v151, splat(4294967295u32 as u32));
									v154 = bic_r(v139, v153);
									v155 = ((-1i64 as i32) as i64);
									v158 = bsl_w(v139, bsl_w(v154, cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(v155 as u64)), v129);
									v159 = orr_r(v128, v139);
									(v162, v163) = (v159, v158);
									break 'b26;
								} else {
									(v162, v163) = (v128, v129);
									break 'b26;
								}
							}
							v164 = bic_r(v130, v162);
							v165 = any(&v164);
							if v165 {
								'b31: {
									v168 = and_r(v133, v64);
									v169 = and_r(v164, v168);
									v170 = any(&v169);
									if v170 {
										v173 = i426f93f960738a2a(cx, fp.wrapping_add(3584), v169, a1, a4);
										v182 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v173, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })))), R([vdupq_n_u32(0); 2]))), v169);
										v184 = bsl_w(v169, cat_w(v182, R([vdupq_n_u32(0); 2])), v163);
										v185 = orr_r(v162, v169);
										(v188, v189) = (v185, v184);
										break 'b31;
									} else {
										(v188, v189) = (v162, v163);
										break 'b31;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									'b38: {
										v194 = and_r(v134, v89);
										v195 = and_r(v190, v194);
										v196 = any(&v195);
										if v196 {
											'b39: {
												v199 = add64(a1, splat64(8u64 as u64));
												v200 = lda_u64(v199, v195);
												v201 = add64(a1, splat64(40u64 as u64));
												v202 = lda_u64(v199, v195);
												v203 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v195, v200, v201, v202, a4);
												v205 = ceq_r(v203, splat(4294967295u32 as u32));
												v206 = bic_r(v195, v205);
												v207 = bsl_r(v206, v203, splat(4294967295u32 as u32));
												v209 = ceq_r(v207, splat(4294967295u32 as u32));
												v210 = bic_r(v195, v209);
												v211 = ((-1i64 as i32) as i64);
												v212 = any(&v210);
												if v212 {
													v220 = i22ad5fb368a82ba8(cx, fp.wrapping_add(2560), v210, a1, v207, a4);
													v221 = bsl_w(v210, v220, splat64(v211 as u64));
													v224 = v221;
													break 'b39;
												} else {
													v224 = splat64(v211 as u64);
													break 'b39;
												}
											}
											v225 = bsl_w(v195, v224, v189);
											v226 = orr_r(v188, v195);
											(v215, v216) = (v226, v225);
											break 'b38;
										} else {
											(v215, v216) = (v188, v189);
											break 'b38;
										}
									}
									v217 = bic_r(v190, v215);
									v218 = any(&v217);
									if v218 {
										'b44: {
											v230 = and_r(ceq_r(a3, splat(4u32 as u32)), v64);
											v231 = and_r(v217, v230);
											v232 = any(&v231);
											if v232 {
												v236 = lda_u64(add64(a1, splat64(16u64 as u64)), v231);
												v241 = lda_u32_o(add64(v236, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v231);
												v243 = bsl_w(v231, cat_w(v241, R([vdupq_n_u32(0); 2])), v216);
												v244 = orr_r(v215, v231);
												(v247, v248) = (v244, v243);
												break 'b44;
											} else {
												(v247, v248) = (v215, v216);
												break 'b44;
											}
										}
										v249 = bic_r(v217, v247);
										v250 = any(&v249);
										if v250 {
											'b51: {
												v254 = and_r(ceq_r(a3, splat(5u32 as u32)), v64);
												v255 = and_r(v249, v254);
												v256 = any(&v255);
												if v256 {
													v259 = fla((fp as u64).wrapping_add(1536), 4);
													v291 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v255, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v255, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v261 = id1f212af54630c3d(cx, fp.wrapping_add(2560), v255, a1, a4, v291);
													v262 = v261;
													v263 = and_r(v255, v262);
													v264 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v265 = bsl_w(v263, v264, v248);
													v266 = orr_r(v247, v263);
													v267 = bic_r(v255, v266);
													v268 = any(&v267);
													if v268 {
														v278 = lda_u64(add64(a1, splat64(16u64 as u64)), v267);
														v285 = lda_u32_o(add64(v278, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v267);
														v287 = bsl_w(v267, cat_w(v285, R([vdupq_n_u32(0); 2])), v265);
														v288 = orr_r(v266, v267);
														(v271, v272) = (v288, v287);
														break 'b51;
													} else {
														(v271, v272) = (v266, v265);
														break 'b51;
													}
												} else {
													(v271, v272) = (v247, v248);
													break 'b51;
												}
											}
											v273 = bic_r(v249, v271);
											v275 = bsl_w(v273, cat_w(a4, R([vdupq_n_u32(0); 2])), v272);
											v42 = v275;
											break 'b5;
										} else {
											v42 = v248;
											break 'b5;
										}
									} else {
										v42 = v216;
										break 'b5;
									}
								} else {
									v42 = v189;
									break 'b5;
								}
							} else {
								v42 = v163;
								break 'b5;
							}
						} else {
							v42 = v129;
							break 'b5;
						}
					} else {
						v42 = v107;
						break 'b5;
					}
				} else {
					v42 = v84;
					break 'b5;
				}
			} else {
				v42 = v59;
				break 'b5;
			}
		} else {
			v42 = a2;
			break 'b5;
		}
	}
	return v42;
}

