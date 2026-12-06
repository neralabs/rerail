//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia52f45cedfc0f63d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i8855ca9a274a3015(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia540398b7ef42581(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<1>;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(splat(((v44 as i32)) as u32), a4));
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

/// `wv_xfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia543d557cacd7426(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			(v30, v31, v32, v33) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v34 = any(&v30);
					if v34 {
						v41 = add64(a0, splat64(176u64 as u64));
						v42 = lda_u64(v41, v30);
						v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
						v48 = clt_r(splat(v31 as u32), v46);
						v49 = and_r(v30, v48);
						v50 = any(&v49);
						if v50 {
							'b12: {
								v56 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v31))) as u32));
								v57 = lda_u64(v41, v49);
								v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 1]))), v49);
								v62 = ceq_r(v60, splat(3u32 as u32));
								v63 = and_r(v49, v62);
								v64 = bic_r(v49, v62);
								v65 = any(&v63);
								if v65 {
									v68 = add64(a0, splat64(184u64 as u64));
									v69 = lda_u64(v68, v63);
									v70 = i74f78bd38fddab03(cx, fp.wrapping_add(11264), v63, a0, v69, a2, a3, a4, splat(v31 as u32));
									v71 = lda_u64(v68, v63);
									v72 = lda_u64(v41, v63);
									v76 = lda_u32(add64(v72, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
									v79 = i74f78bd38fddab03(cx, fp.wrapping_add(11264), v63, a0, v71, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v81 = ne64(v70, v79);
									v82 = and_r(v63, v81);
									v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v32);
									v84 = orr_r(v33, v82);
									(v87, v88) = (v83, v84);
									break 'b12;
								} else {
									(v87, v88) = (v32, v33);
									break 'b12;
								}
							}
							'b17: {
								v89 = any(&v64);
								if v89 {
									'b18: {
										v91 = i083feca3cc4e2d14(cx, fp.wrapping_add(11264), v64, a0, a1, v31);
										v92 = v91;
										v93 = and_r(v64, v92);
										v94 = any(&v93);
										if v94 {
											v103 = lda_u64(add64(a0, splat64(184u64 as u64)), v93);
											v104 = i74f78bd38fddab03(cx, fp.wrapping_add(11264), v93, a0, v103, a2, a3, a4, splat(v31 as u32));
											v105 = i7258c63d72100cb1(cx, fp.wrapping_add(11264), v93, a0, a1, v31);
											v107 = bsl_r(v93, ne64(v104, v105), v91);
											v110 = v107;
											break 'b18;
										} else {
											v110 = v91;
											break 'b18;
										}
									}
									v111 = v110;
									v112 = and_r(v64, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v87);
									v114 = orr_r(v88, v112);
									(v97, v98) = (v114, v113);
									break 'b17;
								} else {
									(v97, v98) = (v88, v87);
									break 'b17;
								}
							}
							v99 = bic_r(v49, v97);
							v100 = any(&v99);
							if v100 {
								v116 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33) = (v99, v116, v98, v97);
								continue 'l3;
							} else {
								(v36, v37) = (v97, v98);
								break 'b9;
							}
						} else {
							(v36, v37) = (v33, v32);
							break 'b9;
						}
					} else {
						(v36, v37) = (v33, v32);
						break 'b9;
					}
				}
				v38 = bic_r(v2, v36);
				v39 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
				v28 = v39;
				break 'b4;
			}
		} else {
			v26 = i1acef2187e76ff38(cx, fp.wrapping_add(0), v2, v19, a1, a2, a3, a4);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ea212306fe46a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v22: bool;
	let mut v23: u32;
	let mut v58: bool;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: bool;
	let mut v62: u8;
	let mut v64: bool;
	let mut v67: bool;
	let mut v72: u64;
	let mut v73: u8;
	let mut v85: u32;
	let mut v79: u8;
	let mut v69: u32;
	let mut v92: u64;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v106: R<1>;
	let mut v107: u64;
	let mut v108: bool;
	let mut v101: u8;
	let mut v103: u32;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v117: u64;
	let mut v114: R<1>;
	let mut v126: R<1>;
	let mut v127: u64;
	let mut v128: bool;
	let mut v124: u64;
	let mut v144: i64;
	let mut v148: i64;
	let mut v146: i64;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v150: bool;
	let mut v133: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = ifad974beac024767(cx, fp.wrapping_add(5120), v5, a0, a1);
		if ((((v23 & 65535u32)) != 44u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v28 = (fp as u64).wrapping_add(4608);
				core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
				v30 = (((a0 as u64)) as *const u64).read_unaligned();
				(((v28 as u64)) as *mut u64).write_unaligned(v30);
				v32 = (fp as u64).wrapping_add(4616);
				v33 = a0.wrapping_add(8u64);
				v34 = (((v33 as u64)) as *const u64).read_unaligned();
				v35 = a0.wrapping_add(40u64);
				v36 = (((v33 as u64)) as *const u64).read_unaligned();
				v37 = i9e4e1ee52af6fdd4(cx, fp.wrapping_add(6656), v5, v34, v35, v36, a1);
				(((v32 as u64)) as *mut u32).write_unaligned(v37);
				v39 = (fp as u64).wrapping_add(4620);
				v40 = (((v33 as u64)) as *const u64).read_unaligned();
				v41 = (((v33 as u64)) as *const u64).read_unaligned();
				v42 = i9ea6ccefefcb2576(cx, fp.wrapping_add(6656), v5, v40, v35, v41, a1);
				(((v39 as u64)) as *mut u32).write_unaligned(v42);
				v44 = (fp as u64).wrapping_add(4624);
				(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = (fp as u64).wrapping_add(5632);
				core::ptr::copy((v28 as u64) as *const u8, (v46 as u64) as *mut u8, 24);
				v48 = (fp as u64).wrapping_add(1536);
				core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 24);
				v51 = (((v48.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v53 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = (((v48.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v56 = (v53 < v55);
				if v56 {
					v62 = (((v51.wrapping_add(((v53 as u64))) as u64)) as *const u8).read_unaligned();
					v64 = (((v62 as i32)) == (45i64 as i32));
					v67 = v64;
					break 'b6;
				} else {
					v67 = v56;
					break 'b6;
				}
			}
			'b11: {
				if v56 {
					'b12: {
						v72 = v51.wrapping_add(((v53 as u64)));
						v73 = (((v72 as u64)) as *const u8).read_unaligned();
						if ((((v73 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v79 = (((v72 as u64)) as *const u8).read_unaligned();
							if ((((v79 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v85 = v53;
								break 'b11;
							}
						}
					}
					v69 = v53.wrapping_add(1u32);
					v85 = v69;
					break 'b11;
				} else {
					v85 = v53;
					break 'b11;
				}
			}
			if ((v85 == v55)) {
				v58 = false;
				break 'b3;
			} else {
				'b19: {
					if v67 {
						v92 = 9223372036854775808u64;
						break 'b19;
					} else {
						v92 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v85 < v55)) {
						(v95, v96, v97, v98) = (v85, 0u64, v9, v22);
						'l22: loop {
							'b33: {
								'b28: {
									v101 = (((v51.wrapping_add(((v95 as u64))) as u64)) as *const u8).read_unaligned();
									v103 = ((v101 as u32)).wrapping_sub(48u32);
									if ((v103 > 9u32)) {
										break 'b28;
									} else {
										v117 = (v103 as u64);
										if ((v96 > v92.wrapping_sub(v117).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v124 = v96.wrapping_mul(10u64).wrapping_add(v117);
											(v126, v127, v128) = (v97, v124, v98);
											break 'b33;
										}
									}
								}
								v114 = orr_r(v97, v5);
								(v126, v127, v128) = (v114, v96, false);
								break 'b33;
							}
							v129 = bic_r(v5, v126);
							v130 = any(&v129);
							if v130 {
								v133 = if any(&v129) { v95.wrapping_add(1u32) } else { v95 };
								if v130 {
									if ((v133 < v55)) {
										(v95, v96, v97, v98) = (v133, v127, v126, v128);
										continue 'l22;
									} else {
										(v106, v107, v108) = (v126, v127, v128);
										break 'b23;
									}
								} else {
									(v106, v107, v108) = (v126, v127, v128);
									break 'b23;
								}
							} else {
								(v106, v107, v108) = (v126, v127, v128);
								break 'b23;
							}
						}
					} else {
						(v106, v107, v108) = (v9, 0u64, v22);
						break 'b23;
					}
				}
				v109 = bic_r(v5, v106);
				v110 = any(&v109);
				if v110 {
					'b34: {
						if v67 {
							v144 = (0u64.wrapping_sub(v107) as i64);
							v148 = v144;
							break 'b34;
						} else {
							v146 = (v107 as i64);
							v148 = v146;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v148);
					v150 = if any(&v109) { true } else { v108 };
					v58 = v150;
					break 'b3;
				} else {
					v58 = v108;
					break 'b3;
				}
			}
		}
	}
	return v58;
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5ad253bc6bd9269(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v241: R<2>;
	let mut v259: R<2>;
	let mut v1525: u64;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v194: u32;
	let mut v271: R<1>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v315: bool;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v437: R<1>;
	let mut v438: u32;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: u32;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v446: bool;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v380: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v460: bool;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v418: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v1300: R<1>;
	let mut v1301: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v1351: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1357: R<1>;
	let mut v1358: R<1>;
	let mut v420: u32;
	let mut v474: bool;
	let mut v477: R<1>;
	let mut v1359: R<1>;
	let mut v1360: bool;
	let mut v498: R<1>;
	let mut v496: R<1>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v1523: u64;
	let mut v484: R<2>;
	let mut v1524: u64;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v1383: R<2>;
	let mut v1406: R<1>;
	let mut v1407: u32;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: R<1>;
	let mut v691: R<2>;
	let mut v1526: u64;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v1411: bool;
	let mut v504: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1422: bool;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v513: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v506: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v1425: R<2>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1429: R<1>;
	let mut v1431: R<1>;
	let mut v1432: R<1>;
	let mut v1433: R<1>;
	let mut v1434: bool;
	let mut v1416: R<1>;
	let mut v1417: bool;
	let mut v522: u64;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v724: R<1>;
	let mut v727: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v1437: R<2>;
	let mut v1438: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1445: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1518: R<1>;
	let mut v1520: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v549: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v1297: u32;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1466: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1471: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v550: bool;
	let mut v749: bool;
	let mut v1475: R<1>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1507: R<1>;
	let mut v542: u32;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v552: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v563: u64;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v553: R<1>;
	let mut v587: R<1>;
	let mut v588: u32;
	let mut v589: R<1>;
	let mut v765: R<2>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v1509: u32;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v590: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v592: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v812: R<1>;
	let mut v584: u32;
	let mut v602: u64;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v800: u32;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v613: u32;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v823: R<1>;
	let mut v824: u32;
	let mut v825: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v826: bool;
	let mut v627: R<1>;
	let mut v628: u32;
	let mut v629: R<1>;
	let mut v847: bool;
	let mut v828: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v630: bool;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v639: bool;
	let mut v632: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v935: R<1>;
	let mut v965: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: bool;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v863: R<2>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v955: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v947: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v956: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v981: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v963: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1094: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v671: R<1>;
	let mut v885: u32;
	let mut v1008: R<2>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v1016: R<1>;
	let mut v1095: R<1>;
	let mut v1105: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1137: R<1>;
	let mut v1138: u32;
	let mut v1139: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v1023: R<2>;
	let mut v1024: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1140: bool;
	let mut v676: R<1>;
	let mut v678: R<1>;
	let mut v681: R<1>;
	let mut v1036: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1069: R<1>;
	let mut v1072: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: bool;
	let mut v1142: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1060: R<1>;
	let mut v1063: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1183: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1187: R<1>;
	let mut v1191: R<2>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: bool;
	let mut v1144: R<1>;
	let mut v1149: R<2>;
	let mut v1151: R<1>;
	let mut v1153: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1171: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v688: u32;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1199: R<2>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1212: R<2>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: bool;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: bool;
	let mut v1220: R<1>;
	let mut v1222: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1229: R<1>;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1255: R<1>;
	let mut v1256: bool;
	let mut v1268: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: bool;
	let mut v1294: u32;
	let mut v1277: R<1>;
	let mut v1280: R<1>;
	let mut v1281: bool;
	let mut v1284: R<1>;
	let mut v1285: R<1>;
	let mut v1288: R<1>;
	let mut v1291: R<1>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v55 = (l64(a0)[first(&v25) & 7] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v25, v57);
		v59 = (l64(a1)[first(&v25) & 7] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v25, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v25) & 7] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v25, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(8704), 56);
			v72 = ib587b535fafc8f29(cx, fp.wrapping_add(22528), v25, a0, a1, a2, a3, v71);
			v74 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
			v75 = and_r(v25, v74);
			v76 = bic_r(v25, v75);
			v77 = any(&v76);
			if v77 {
				'b8: {
					v83 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
					v84 = fla((fp as u64).wrapping_add(8712), 56);
					v85 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
					v86 = fla((fp as u64).wrapping_add(8752), 56);
					v87 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
					v88 = fla((fp as u64).wrapping_add(8732), 56);
					v89 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v90 = ceq_r(v89, splat(0u32 as u32));
					v91 = v90;
					v92 = and_r(v76, v91);
					v93 = any(&v92);
					if v93 {
						v96 = i126d0ee4caaa8233(cx, fp.wrapping_add(22528), v92, a0, a1, v83, v85);
						v97 = bsl_r(v92, v96, v90);
						v100 = v97;
						break 'b8;
					} else {
						v100 = v90;
						break 'b8;
					}
				}
				v101 = ifb77f59edd8f185d(cx, fp.wrapping_add(22528), v76, a1, v71);
				v102 = i446fde0563eb3c6c(cx, fp.wrapping_add(22528), v76, a0, a1, v71);
				v103 = i10c063c0b82ffab1(cx, fp.wrapping_add(22528), v76, a1, v71);
				v105 = lda_u32(add64(a1, splat64(424u64 as u64)), v76);
				v106 = cat_w(v105, R([vdupq_n_u32(0); 1]));
				v108 = lda_u32(add64(a1, splat64(420u64 as u64)), v76);
				v109 = cat_w(v108, R([vdupq_n_u32(0); 1]));
				v111 = lda_u32(add64(a1, splat64(428u64 as u64)), v76);
				v112 = cat_w(v111, R([vdupq_n_u32(0); 1]));
				(v114, v115, v116, v117) = (v76, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v118 = any(&v114);
						if v118 {
							v160 = clt_r(splat(v115 as u32), v87);
							v161 = and_r(v114, v160);
							v162 = any(&v161);
							if v162 {
								'b19: {
									v165 = i6d009875a6acd83a(cx, fp.wrapping_add(22528), v161, a0, a1, v71, splat(v115 as u32));
									v166 = i6dca63fbf7838276(cx, fp.wrapping_add(22528), v161, a0, a1, v71, v165);
									v167 = iacdae931604f8811(cx, fp.wrapping_add(22528), v161, a1, v166);
									v169 = ceq_r(v167, R([vdupq_n_u32(0); 1]));
									v170 = and_r(v161, v169);
									v171 = any(&v170);
									if v171 {
										v175 = bsl_r(v170, add_r(v116, splat(1u32 as u32)), v116);
										v176 = fla((fp as u64).wrapping_add(8748), 56);
										v177 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v178 = cgt_r(v177, splat(0u32 as u32));
										v179 = v178;
										v180 = and_r(v170, v179);
										v181 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v184 = and_r(v178, ceq_r(v175, v181));
										v185 = and_r(v170, v184);
										v186 = bsl_r(v185, splat(v115 as u32), v117);
										(v189, v190) = (v175, v186);
										break 'b19;
									} else {
										(v189, v190) = (v116, v117);
										break 'b19;
									}
								}
								v191 = bic_r(v161, v75);
								v192 = any(&v191);
								if v192 {
									v194 = v115.wrapping_add(1u32);
									(v114, v115, v116, v117) = (v191, v194, v189, v190);
									continue 'l9;
								} else {
									(v120, v121) = (v189, v190);
									break 'b14;
								}
							} else {
								(v120, v121) = (v116, v117);
								break 'b14;
							}
						} else {
							(v120, v121) = (v116, v117);
							break 'b14;
						}
					}
					'b22: {
						v122 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v123 = ceq_r(v122, splat(0u32 as u32));
						v124 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
						v125 = and_r(v123, v124);
						v126 = v125;
						v127 = and_r(v76, v126);
						v128 = fla((fp as u64).wrapping_add(8748), 56);
						v129 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
						v132 = and_r(v125, ceq_r(v129, add_r(v120, splat(1u32 as u32))));
						v135 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v135, v76, (lo::<1, 2>(v83)));
						v140 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v140, v76, (lo::<1, 2>(v85)));
						v145 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v146 = lo::<1, 2>(v101);
						sta_u32_o(v145, v76, v146);
						v150 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v151 = add64(a0, splat64(204u64 as u64));
						v152 = lda_u32(v151, v76);
						v154 = ceq_r(v152, splat(4294967295u32 as u32));
						v155 = and_r(v76, v154);
						v156 = bic_r(v76, v155);
						v157 = any(&v156);
						if v157 {
							'b25: {
								v197 = lda_u32(v151, v156);
								v198 = (words1(v197)[first(&v156) & 7] as u32);
								v199 = i43095942d8edc584(cx, fp.wrapping_add(30720), v156, a0, v198, 0u32, v83);
								v201 = ceq_r(v199, splat(4294967295u32 as u32));
								v202 = bic_r(v156, v201);
								v203 = any(&v202);
								if v203 {
									v264 = lda_u32(v151, v202);
									v265 = i59dd7146e4432b86(cx, fp.wrapping_add(30720), v202, a0, v264, v199, splat(1u32 as u32));
									v267 = bsl_r(v202, (lo::<1, 2>(v265)), splat(4294967295u32 as u32));
									v270 = v267;
									break 'b25;
								} else {
									v270 = splat(4294967295u32 as u32);
									break 'b25;
								}
							}
							v271 = bsl_r(v156, v270, splat(4294967295u32 as u32));
							v206 = v271;
							break 'b22;
						} else {
							v206 = splat(4294967295u32 as u32);
							break 'b22;
						}
					}
					'b29: {
						sta_u32_o(v150, v76, v206);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, v121);
						v214 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v215 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v217 = ceq_r(v215, splat(1u32 as u32));
						v218 = bic_r(v76, v217);
						v219 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v221 = ceq_r(v219, splat(2u32 as u32));
						v222 = bic_r(v218, v221);
						v223 = v100;
						v224 = bic_r(v222, v223);
						v225 = v132;
						v226 = bic_r(v224, v225);
						sta_u32_o(v214, v76, bsl_r(v218, bsl_r(v222, bsl_r(v224, bsl_r(v226, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), splat(4u32 as u32)), splat(3u32 as u32)));
						v234 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v235 = bic_r(v76, v225);
						sta_u32_o(v234, v76, add_r(v87, bsl_r(v235, splat(0u32 as u32), splat(1u32 as u32))));
						v241 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v241, v76, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, v102);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, splat(0u32 as u32));
						v259 = fla((fp as u64).wrapping_add(14080), 4);
						v1525 = (fp as u64).wrapping_add(14080);
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v76, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v261 = and_r(v76, v225);
						v262 = any(&v261);
						if v262 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, v146);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, v102);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v261, splat(0u32 as u32));
							(v310, v311, v312, v313, v314) = (v261, 0u32, splat(0u32 as u32), v75, splat(0u32 as u32));
							'l28: loop {
								'b36: {
									v315 = any(&v310);
									if v315 {
										v324 = clt_r(splat(v311 as u32), v102);
										v325 = and_r(v310, v324);
										v326 = any(&v325);
										if v326 {
											'b46: {
												v329 = fla((fp as u64).wrapping_add(15360), 8);
												v330 = i32c0657e4151881a(cx, fp.wrapping_add(22528), v325, a0, a1, v71, v311, v329);
												v332 = 20u32.wrapping_add(4u32.wrapping_mul(v311));
												v336 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332) as u32)), R([vdupq_n_u32(0); 1])));
												sta_u32(v336, v325, splat(0u32 as u32));
												v339 = ceq_r(v330, splat(1u32 as u32));
												v340 = and_r(v325, v339);
												v341 = bic_r(v325, v339);
												v342 = any(&v340);
												if v342 {
													v345 = ld64n((fp as u64).wrapping_add(15360) as u64);
													v346 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(22528), v340, a1, a4, splat(v332 as u32), v345);
													v348 = cne_r(v346, splat(4294967295u32 as u32));
													v349 = and_r(v340, v348);
													v350 = bic_r(v340, v348);
													v351 = bsl_r(v349, splat(3u32 as u32), v330);
													v357 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v346, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v349);
													v358 = bsl_r(v349, v357, splat(0u32 as u32));
													v359 = any(&v350);
													if v359 {
														v380 = bsl_r(v350, splat(((65024u32 | v311.wrapping_shl(16u32 as u32))) as u32), v358);
														(v362, v363) = (v351, v380);
														break 'b46;
													} else {
														(v362, v363) = (v351, v358);
														break 'b46;
													}
												} else {
													(v362, v363) = (v330, splat(0u32 as u32));
													break 'b46;
												}
											}
											'b56: {
												v365 = ceq_r(v362, splat(6u32 as u32));
												v366 = and_r(v341, v365);
												v367 = bic_r(v341, v365);
												v368 = bsl_r(v366, splat(6u32 as u32), v312);
												v369 = orr_r(v313, v366);
												v371 = ceq_r(v362, splat(0u32 as u32));
												v372 = and_r(v367, v371);
												v373 = bsl_r(v372, splat(8u32 as u32), v368);
												v374 = orr_r(v369, v372);
												v375 = bic_r(v325, v374);
												v376 = any(&v375);
												if v376 {
													v383 = ceq_r(v362, splat(4u32 as u32));
													v386 = orr_r(v383, ceq_r(v362, splat(5u32 as u32)));
													v387 = and_r(v375, v386);
													v390 = bsl_r(v387, orr_r(v314, splat(1u32.wrapping_shl(v311 as u32) as u32)), v314);
													sta_u32(v336, v375, v362);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v375, v363);
													v402 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v403 = ld64n((fp as u64).wrapping_add(15360) as u64);
													sta_u32(v402, v375, (lo::<1, 2>(v403)));
													v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v411 = ld64n((fp as u64).wrapping_add(15360) as u64);
													sta_u32(v410, v375, (lo::<1, 2>(shr64(v411, (32u64 as u32) % 64))));
													v418 = v390;
													break 'b56;
												} else {
													v418 = v314;
													break 'b56;
												}
											}
											if v376 {
												v420 = v311.wrapping_add(1u32);
												(v310, v311, v312, v313, v314) = (v375, v420, v373, v374, v418);
												continue 'l28;
											} else {
												(v317, v318, v319) = (v374, v418, v373);
												break 'b36;
											}
										} else {
											(v317, v318, v319) = (v313, v314, v312);
											break 'b36;
										}
									} else {
										(v317, v318, v319) = (v313, v314, v312);
										break 'b36;
									}
								}
								v320 = bic_r(v261, v317);
								v321 = any(&v320);
								if v321 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v320, v318);
									v430 = bsl_r(v320, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v320, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v432 = bsl_r(v320, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v303, v304, v305, v306) = (v317, v430, v319, v432);
									break 'b29;
								} else {
									(v303, v304, v305, v306) = (v317, splat(12u32 as u32), v319, splat(if true { u32::MAX } else { 0 }));
									break 'b29;
								}
							}
						} else {
							(v303, v304, v305, v306) = (v75, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					v307 = bic_r(v76, v303);
					v308 = any(&v307);
					if v308 {
						(v437, v438, v439, v440, v441, v442, v443, v444, v445) = (v307, 0u32, splat64(0u64 as u64), v304, v303, v305, splat(v36 as u32), splat(v36 as u32), v306);
						'l37: loop {
							'b49: {
								v446 = any(&v437);
								if v446 {
									v455 = clt_r(splat(v438 as u32), v87);
									v456 = and_r(v437, v455);
									v457 = any(&v456);
									if v457 {
										'b57: {
											v460 = (v438 == 0u32);
											if v460 {
												v464 = bsl_r(v456, cne_r(v121, splat(4294967295u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
												v467 = v464;
												break 'b57;
											} else {
												v467 = splat(if v460 { u32::MAX } else { 0 });
												break 'b57;
											}
										}
										'b67: {
											v468 = v467;
											v469 = and_r(v456, v468);
											v470 = bic_r(v456, v468);
											v471 = bsl_r(v469, v121, splat(4294967295u32 as u32));
											v472 = any(&v470);
											if v472 {
												'b70: {
													v474 = (v438 > 0u32);
													if v474 {
														v498 = splat(if v474 { u32::MAX } else { 0 });
														break 'b70;
													} else {
														v496 = bsl_r(v470, cne_r(v121, splat(4294967295u32 as u32)), splat(if v474 { u32::MAX } else { 0 }));
														v498 = v496;
														break 'b70;
													}
												}
												v499 = orr_r(v498, v132);
												(v501, v502, v503) = (v470, 0u32, v471);
												'l74: loop {
													'b87: {
														v504 = any(&v501);
														if v504 {
															v513 = clt_r(splat(v502 as u32), v87);
															v517 = and_r(and_r(v513, ceq_r(v503, splat(4294967295u32 as u32))), v499);
															v518 = and_r(v501, v517);
															v519 = any(&v518);
															if v519 {
																'b103: {
																	v522 = (v502 as u64);
																	v525 = eq64(and_r(shr64(v439, (v522 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v526 = v525;
																	v527 = and_r(v518, v526);
																	v528 = any(&v527);
																	if v528 {
																		v531 = i13a6444d4291d6aa(cx, fp.wrapping_add(22528), v527, a0, a1, v71, a4, v440, v502, v100, v132, v101);
																		v532 = bsl_r(v527, v531, v525);
																		v535 = v532;
																		break 'b103;
																	} else {
																		v535 = v525;
																		break 'b103;
																	}
																}
																v536 = v535;
																v537 = and_r(v518, v536);
																v538 = bsl_r(v537, splat(v502 as u32), v503);
																v539 = bic_r(v518, v441);
																v540 = any(&v539);
																if v540 {
																	v542 = v502.wrapping_add(1u32);
																	(v501, v502, v503) = (v539, v542, v538);
																	continue 'l74;
																} else {
																	v506 = v538;
																	break 'b87;
																}
															} else {
																v506 = v503;
																break 'b87;
															}
														} else {
															v506 = v503;
															break 'b87;
														}
													}
													v507 = bic_r(v470, v441);
													v509 = ceq_r(v506, splat(4294967295u32 as u32));
													v510 = and_r(v507, v509);
													v511 = any(&v510);
													if v511 {
														(v547, v548, v549) = (v510, 0u32, v506);
														'l104: loop {
															'b117: {
																v550 = any(&v547);
																if v550 {
																	v555 = clt_r(splat(v548 as u32), v87);
																	v558 = and_r(v555, ceq_r(v549, splat(4294967295u32 as u32)));
																	v559 = and_r(v547, v558);
																	v560 = any(&v559);
																	if v560 {
																		'b130: {
																			v563 = (v548 as u64);
																			v566 = eq64(and_r(shr64(v439, (v563 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v567 = v566;
																			v568 = and_r(v559, v567);
																			v569 = any(&v568);
																			if v569 {
																				v572 = iaea0fc4ac5e03ac6(cx, fp.wrapping_add(22528), v568, a0, a1, v71, splat(v548 as u32), v439, a4, v440);
																				v574 = bsl_r(v568, ceq_r(v572, R([vdupq_n_u32(0); 1])), v566);
																				v577 = v574;
																				break 'b130;
																			} else {
																				v577 = v566;
																				break 'b130;
																			}
																		}
																		v578 = v577;
																		v579 = and_r(v559, v578);
																		v580 = bsl_r(v579, splat(v548 as u32), v549);
																		v581 = bic_r(v559, v441);
																		v582 = any(&v581);
																		if v582 {
																			v584 = v548.wrapping_add(1u32);
																			(v547, v548, v549) = (v581, v584, v580);
																			continue 'l104;
																		} else {
																			v552 = v580;
																			break 'b117;
																		}
																	} else {
																		v552 = v549;
																		break 'b117;
																	}
																} else {
																	v552 = v549;
																	break 'b117;
																}
															}
															v553 = bic_r(v510, v441);
															(v587, v588, v589) = (v553, 0u32, v552);
															'l125: loop {
																'b142: {
																	v590 = any(&v587);
																	if v590 {
																		v594 = clt_r(splat(v588 as u32), v87);
																		v597 = and_r(v594, ceq_r(v589, splat(4294967295u32 as u32)));
																		v598 = and_r(v587, v597);
																		v599 = any(&v598);
																		if v599 {
																			v602 = (v588 as u64);
																			v606 = eq64(and_r(shr64(v439, (v602 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v607 = and_r(v598, v606);
																			v608 = bsl_r(v607, splat(v588 as u32), v589);
																			v609 = bic_r(v598, v441);
																			v610 = any(&v609);
																			if v610 {
																				v613 = v588.wrapping_add(1u32);
																				(v587, v588, v589) = (v609, v613, v608);
																				continue 'l125;
																			} else {
																				v592 = v608;
																				break 'b142;
																			}
																		} else {
																			v592 = v589;
																			break 'b142;
																		}
																	} else {
																		v592 = v589;
																		break 'b142;
																	}
																}
																'b153: {
																	if a7 {
																		v616 = i6f4737f9ad794a05(cx, fp.wrapping_add(22528), v553, a0, a1, v71, v592);
																		v617 = bsl_r(v553, v616, splat(if a7 { u32::MAX } else { 0 }));
																		v620 = v617;
																		break 'b153;
																	} else {
																		v620 = splat(if a7 { u32::MAX } else { 0 });
																		break 'b153;
																	}
																}
																v621 = v620;
																v622 = and_r(v553, v621);
																v623 = any(&v622);
																if v623 {
																	(v627, v628, v629) = (v622, 0u32, splat(4294967295u32 as u32));
																	'l162: loop {
																		'b178: {
																			v630 = any(&v627);
																			if v630 {
																				'b186: {
																					v639 = (v628 < 64u32);
																					if v639 {
																						v643 = bsl_r(v627, ceq_r(v629, splat(4294967295u32 as u32)), splat(if v639 { u32::MAX } else { 0 }));
																						v646 = v643;
																						break 'b186;
																					} else {
																						v646 = splat(if v639 { u32::MAX } else { 0 });
																						break 'b186;
																					}
																				}
																				v647 = v646;
																				v648 = and_r(v627, v647);
																				v649 = any(&v648);
																				if v649 {
																					'b209: {
																						v654 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v628 as u32)), R([vdupq_n_u32(0); 1]))), v648);
																						v655 = v654;
																						v656 = clt_r(v655, v87);
																						v661 = and_r(v656, eq64(and_r(shrv64(v439, and_r(lo::<1, 2>(cat_w(v654, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v662 = v661;
																						v663 = and_r(v648, v662);
																						v664 = any(&v663);
																						if v664 {
																							v667 = i6f4737f9ad794a05(cx, fp.wrapping_add(22528), v663, a0, a1, v71, v655);
																							v668 = bsl_r(v663, v667, v661);
																							v671 = v668;
																							break 'b209;
																						} else {
																							v671 = v661;
																							break 'b209;
																						}
																					}
																					'b222: {
																						v672 = v671;
																						v673 = and_r(v648, v672);
																						v674 = any(&v673);
																						if v674 {
																							v676 = iaea0fc4ac5e03ac6(cx, fp.wrapping_add(22528), v673, a0, a1, v71, v655, v439, a4, v440);
																							v678 = bsl_r(v673, ceq_r(v676, R([vdupq_n_u32(0); 1])), v671);
																							v681 = v678;
																							break 'b222;
																						} else {
																							v681 = v671;
																							break 'b222;
																						}
																					}
																					v682 = v681;
																					v683 = and_r(v648, v682);
																					v684 = bsl_r(v683, v655, v629);
																					v685 = bic_r(v648, v441);
																					v686 = any(&v685);
																					if v686 {
																						v688 = v628.wrapping_add(1u32);
																						(v627, v628, v629) = (v685, v688, v684);
																						continue 'l162;
																					} else {
																						v632 = v684;
																						break 'b178;
																					}
																				} else {
																					v632 = v629;
																					break 'b178;
																				}
																			} else {
																				v632 = v629;
																				break 'b178;
																			}
																		}
																		v633 = bic_r(v622, v441);
																		v635 = cne_r(v632, splat(4294967295u32 as u32));
																		v636 = and_r(v633, v635);
																		v637 = bsl_r(v636, v632, v592);
																		v477 = v637;
																		break 'b67;
																	}
																} else {
																	v477 = v592;
																	break 'b67;
																}
															}
														}
													} else {
														v477 = v506;
														break 'b67;
													}
												}
											} else {
												v477 = v471;
												break 'b67;
											}
										}
										'b75: {
											v481 = bsl_w(v456, orr_r(v439, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v477, R([vdupq_n_u32(0); 1]))), splat(63)))), v439);
											v482 = i6d009875a6acd83a(cx, fp.wrapping_add(22528), v456, a0, a1, v71, v477);
											v483 = fla((fp as u64).wrapping_add(15616), 4);
											v1523 = (fp as u64).wrapping_add(15616);
											v484 = fla((fp as u64).wrapping_add(15872), 4);
											v1524 = (fp as u64).wrapping_add(15872);
											ie01549d7e7647f67(cx, fp.wrapping_add(22528), v456, a0, a1, v71, v482, v1523, v1524);
											v486 = i6dca63fbf7838276(cx, fp.wrapping_add(22528), v456, a0, a1, v71, v482);
											v487 = i99b6b20381196bef(cx, fp.wrapping_add(22528), v456, a0, a1, v71, v482);
											v488 = i09961f2a11b80e3b(cx, fp.wrapping_add(22528), v456, a0, a1, v71, v482);
											v490 = eq64(v486, v112);
											v491 = and_r(v456, v490);
											v492 = any(&v491);
											if v492 {
												v691 = fla((fp as u64).wrapping_add(16896), 4);
												v1526 = (fp as u64).wrapping_add(16896);
												{ let v = v440; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v491, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v693 = i58e7a13c662c1c65(cx, fp.wrapping_add(22528), v491, a0, a1, a4, v440, v83, v85, v482, v1525, v1526);
												v695 = cne_r(v693, splat(0u32 as u32));
												v696 = and_r(v491, v695);
												v697 = bsl_r(v696, v693, v442);
												v698 = orr_r(v441, v696);
												v699 = bic_r(v491, v698);
												v700 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r))));
												v701 = bsl_r(v699, v700, v440);
												(v704, v705, v706, v707) = (v699, v698, v701, v697);
												break 'b75;
											} else {
												(v704, v705, v706, v707) = (v34, v441, v440, v442);
												break 'b75;
											}
										}
										'b90: {
											v708 = bic_r(v456, v704);
											v709 = bic_r(v708, v705);
											v710 = any(&v709);
											if v710 {
												'b99: {
													if v460 {
														v724 = bsl_r(v709, cne_r(v121, splat(4294967295u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
														v727 = v724;
														break 'b99;
													} else {
														v727 = splat(if v460 { u32::MAX } else { 0 });
														break 'b99;
													}
												}
												v728 = ceq_r(v121, splat(4294967295u32 as u32));
												v729 = eq64(v486, v106);
												v731 = orr_r(v728, v729);
												v732 = bic_r(v709, v731);
												v733 = v727;
												v734 = bic_r(v732, v733);
												v736 = clt_r(v477, v121);
												v737 = bic_r(v734, v736);
												v740 = bsl_r(v732, bsl_r(v734, bsl_r(v737, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v742, v743, v744, v745, v746, v747, v748) = (v709, 0u32, v707, v705, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v444);
												'l105: loop {
													'b120: {
														v749 = any(&v742);
														if v749 {
															v760 = clt_r(splat(v743 as u32), v488);
															v761 = and_r(v742, v760);
															v762 = any(&v761);
															if v762 {
																'b135: {
																	v765 = fla((fp as u64).wrapping_add(18176), 8);
																	v766 = i75d22dd9d4b06260(cx, fp.wrapping_add(22528), v761, a0, a1, v71, v482, splat(v743 as u32), v765);
																	v768 = ceq_r(v766, splat(0u32 as u32));
																	v769 = and_r(v761, v768);
																	v770 = bsl_r(v769, splat(8u32 as u32), v744);
																	v771 = orr_r(v745, v769);
																	v772 = bic_r(v761, v771);
																	v773 = any(&v772);
																	if v773 {
																		'b143: {
																			v776 = ceq_r(v766, splat(1u32 as u32));
																			v777 = v776;
																			v778 = and_r(v772, v777);
																			v779 = any(&v778);
																			if v779 {
																				v785 = ld64n((fp as u64).wrapping_add(18176) as u64);
																				v786 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(22528), v778, a1, a4, v706, v785);
																				v788 = bsl_r(v778, ceq_r(v786, splat(4294967295u32 as u32)), v776);
																				v791 = v788;
																				break 'b143;
																			} else {
																				v791 = v776;
																				break 'b143;
																			}
																		}
																		v792 = v791;
																		v793 = and_r(v772, v792);
																		v794 = bsl_r(v793, splat(if true { u32::MAX } else { 0 }), v746);
																		v796 = ceq_r(v766, splat(6u32 as u32));
																		v797 = and_r(v772, v796);
																		v798 = bsl_r(v797, splat(if true { u32::MAX } else { 0 }), v747);
																		(v782, v783) = (v794, v798);
																		break 'b135;
																	} else {
																		(v782, v783) = (v746, v747);
																		break 'b135;
																	}
																}
																if v773 {
																	v800 = v743.wrapping_add(1u32);
																	(v742, v743, v744, v745, v746, v747, v748) = (v772, v800, v770, v771, v782, v783, v766);
																	continue 'l105;
																} else {
																	(v751, v752, v753, v754, v755) = (v771, v770, v782, v783, v766);
																	break 'b120;
																}
															} else {
																(v751, v752, v753, v754, v755) = (v745, v744, v746, v747, v748);
																break 'b120;
															}
														} else {
															(v751, v752, v753, v754, v755) = (v745, v744, v746, v747, v748);
															break 'b120;
														}
													}
													v756 = bic_r(v709, v751);
													v757 = any(&v756);
													if v757 {
														'b146: {
															v803 = v729;
															v804 = bic_r(v756, v803);
															v805 = any(&v804);
															if v805 {
																v808 = i367b1137230b68c8(cx, fp.wrapping_add(22528), v804, a1, v487, v488);
																v809 = bsl_r(v804, v808, splat(4294967295u32 as u32));
																v812 = v809;
																break 'b146;
															} else {
																v812 = splat(4294967295u32 as u32);
																break 'b146;
															}
														}
														'b155: {
															v813 = and_r(v756, v803);
															v814 = any(&v813);
															if v814 {
																(v823, v824, v825) = (v813, 0u32, splat(4294967295u32 as u32));
																'l154: loop {
																	'b165: {
																		v826 = any(&v823);
																		if v826 {
																			'b171: {
																				v847 = (v824 < 6u32);
																				if v847 {
																					v851 = bsl_r(v823, ceq_r(v825, splat(4294967295u32 as u32)), splat(if v847 { u32::MAX } else { 0 }));
																					v854 = v851;
																					break 'b171;
																				} else {
																					v854 = splat(if v847 { u32::MAX } else { 0 });
																					break 'b171;
																				}
																			}
																			v855 = v854;
																			v856 = and_r(v823, v855);
																			v857 = any(&v856);
																			if v857 {
																				'b197: {
																					v863 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v824))) as u64)) as u64));
																					v864 = lda_u32(v863, v856);
																					v866 = ne64(cat_w(v864, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v867 = v866;
																					v868 = and_r(v856, v867);
																					v869 = any(&v868);
																					if v869 {
																						v872 = lda_u32(v863, v868);
																						v875 = bsl_r(v868, eq64(cat_w(v872, R([vdupq_n_u32(0); 1])), v487), v866);
																						v878 = v875;
																						break 'b197;
																					} else {
																						v878 = v866;
																						break 'b197;
																					}
																				}
																				v879 = v878;
																				v880 = and_r(v856, v879);
																				v881 = bsl_r(v880, splat(v824 as u32), v825);
																				v882 = bic_r(v856, v751);
																				v883 = any(&v882);
																				if v883 {
																					v885 = v824.wrapping_add(1u32);
																					(v823, v824, v825) = (v882, v885, v881);
																					continue 'l154;
																				} else {
																					v828 = v881;
																					break 'b165;
																				}
																			} else {
																				v828 = v825;
																				break 'b165;
																			}
																		} else {
																			v828 = v825;
																			break 'b165;
																		}
																	}
																	v829 = bic_r(v813, v751);
																	v831 = ceq_r(v828, splat(4294967295u32 as u32));
																	v832 = and_r(v829, v831);
																	v833 = bsl_r(v832, splat(7u32 as u32), v752);
																	v834 = orr_r(v751, v832);
																	v835 = bic_r(v829, v704);
																	v836 = bic_r(v835, v834);
																	v838 = orr_r(v753, v754);
																	v839 = and_r(v836, v838);
																	v840 = bsl_r(v839, splat(5u32 as u32), v833);
																	v841 = orr_r(v834, v839);
																	v842 = bic_r(v836, v704);
																	v843 = bic_r(v842, v841);
																	v844 = bsl_r(v843, splat(5u32 as u32), v443);
																	v845 = bsl_r(v843, v828, v755);
																	(v818, v819, v820, v821) = (v840, v841, v844, v845);
																	break 'b155;
																}
															} else {
																(v818, v819, v820, v821) = (v752, v751, v443, v755);
																break 'b155;
															}
														}
														'b168: {
															if v805 {
																v889 = eq64(v486, v109);
																v890 = and_r(v804, v889);
																v891 = bic_r(v804, v889);
																v894 = and_r(ceq_r(v727, R([vdupq_n_u32(0); 1])), v753);
																v895 = and_r(v890, v894);
																v896 = bsl_r(v895, splat(4u32 as u32), v818);
																v897 = orr_r(v819, v895);
																v898 = bic_r(v890, v704);
																v899 = bic_r(v898, v897);
																v900 = bic_r(v899, v733);
																v902 = bsl_r(v899, bsl_r(v900, splat(4u32 as u32), splat(1u32 as u32)), v820);
																v904 = ceq_r(v812, splat(4294967295u32 as u32));
																v905 = bic_r(v899, v904);
																v907 = bsl_r(v899, bsl_r(v905, v812, splat(255u32 as u32)), v821);
																v908 = bsl_r(v899, splat(1u32 as u32), splat(0u32 as u32));
																v909 = any(&v891);
																if v909 {
																	'b183: {
																		v921 = and_r(v754, v124);
																		v924 = orr_r(v753, and_r(v921, ceq_r(v132, R([vdupq_n_u32(0); 1]))));
																		v925 = v924;
																		v926 = bic_r(v891, v925);
																		v927 = any(&v926);
																		if v927 {
																			'b191: {
																				v930 = v124;
																				v931 = and_r(v926, v930);
																				v932 = any(&v931);
																				if v932 {
																					'b198: {
																						v949 = eq64(v487, v101);
																						v950 = v949;
																						v951 = bic_r(v931, v950);
																						v952 = any(&v951);
																						if v952 {
																							v958 = ia4dcc5c9a5eeb143(cx, fp.wrapping_add(22528), v951, a0, v487);
																							v959 = bsl_r(v951, v958, v949);
																							v962 = v959;
																							break 'b198;
																						} else {
																							v962 = v949;
																							break 'b198;
																						}
																					}
																					v963 = bsl_r(v931, v962, v124);
																					v955 = v963;
																					break 'b191;
																				} else {
																					v955 = v124;
																					break 'b191;
																				}
																			}
																			v956 = bsl_r(v926, v955, v924);
																			v935 = v956;
																			break 'b183;
																		} else {
																			v935 = v924;
																			break 'b183;
																		}
																	}
																	v938 = orr_r(v727, and_r(v935, v445));
																	v939 = bic_r(v891, v938);
																	v940 = v935;
																	v941 = bic_r(v939, v940);
																	v944 = bsl_r(v891, bsl_r(v939, bsl_r(v941, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v902);
																	v945 = bic_r(v891, v904);
																	v947 = bsl_r(v891, bsl_r(v945, v812, splat(255u32 as u32)), v907);
																	(v912, v913, v914, v915, v916) = (v897, v944, v947, v908, v896);
																	break 'b168;
																} else {
																	(v912, v913, v914, v915, v916) = (v897, v902, v907, v908, v896);
																	break 'b168;
																}
															} else {
																(v912, v913, v914, v915, v916) = (v819, v820, v821, splat(0u32 as u32), v818);
																break 'b168;
															}
														}
														v917 = bic_r(v756, v704);
														v918 = bic_r(v917, v912);
														v919 = any(&v918);
														if v919 {
															'b194: {
																v965 = ceq_r(v913, splat(1u32 as u32));
																v968 = orr_r(v965, ceq_r(v913, splat(2u32 as u32)));
																v969 = and_r(v918, v968);
																v970 = any(&v969);
																if v970 {
																	'b199: {
																		v974 = ceq_r(v812, splat(4294967295u32 as u32));
																		v975 = bic_r(v969, v974);
																		v976 = any(&v975);
																		if v976 {
																			v988 = ceq_r(v812, splat(2u32 as u32));
																			v989 = bic_r(v975, v988);
																			v991 = ceq_r(v812, splat(3u32 as u32));
																			v992 = bic_r(v989, v991);
																			v994 = ceq_r(v812, splat(6u32 as u32));
																			v995 = bic_r(v992, v994);
																			v999 = bsl_r(v975, bsl_r(v989, bsl_r(v992, bsl_r(v995, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1002 = v999;
																			break 'b199;
																		} else {
																			v1002 = splat(4294967295u32 as u32);
																			break 'b199;
																		}
																	}
																	'b212: {
																		v1004 = cne_r(v1002, splat(4294967295u32 as u32));
																		v1005 = and_r(v969, v1004);
																		v1006 = any(&v1005);
																		if v1006 {
																			v1008 = fla((fp as u64).wrapping_add(19968), 8);
																			v1009 = i75d22dd9d4b06260(cx, fp.wrapping_add(22528), v1005, a0, a1, v71, v482, v1002, v1008);
																			v1011 = ceq_r(v1009, splat(1u32 as u32));
																			v1012 = and_r(v1005, v1011);
																			v1013 = any(&v1012);
																			if v1013 {
																				v1023 = ld64n((fp as u64).wrapping_add(19968) as u64);
																				v1024 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(22528), v1012, a1, a4, v706, v1023);
																				v1026 = cne_r(v1024, splat(4294967295u32 as u32));
																				v1027 = and_r(v1012, v1026);
																				v1028 = any(&v1027);
																				if v1028 {
																					'b231: {
																						v1036 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1024, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1027);
																						v1038 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1039 = clt_r(v1038, splat(6u32 as u32));
																						v1040 = v1039;
																						v1041 = and_r(v1027, v1040);
																						v1042 = any(&v1041);
																						if v1042 {
																							v1046 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1048 = ceq_r(v1038, splat(2u32 as u32));
																							v1049 = bic_r(v1041, v1048);
																							v1051 = ceq_r(v1038, splat(3u32 as u32));
																							v1052 = bic_r(v1049, v1051);
																							v1054 = ceq_r(v1038, splat(6u32 as u32));
																							v1055 = bic_r(v1052, v1054);
																							v1060 = bsl_r(v1041, ceq_r(v1046, bsl_r(v1049, bsl_r(v1052, bsl_r(v1055, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1039);
																							v1063 = v1060;
																							break 'b231;
																						} else {
																							v1063 = v1039;
																							break 'b231;
																						}
																					}
																					v1064 = v1063;
																					v1065 = and_r(v1027, v1064);
																					v1066 = bsl_r(v1065, v1036, splat(4294967295u32 as u32));
																					v1016 = v1066;
																					break 'b212;
																				} else {
																					v1016 = splat(4294967295u32 as u32);
																					break 'b212;
																				}
																			} else {
																				v1016 = splat(4294967295u32 as u32);
																				break 'b212;
																			}
																		} else {
																			v1016 = splat(4294967295u32 as u32);
																			break 'b212;
																		}
																	}
																	'b225: {
																		v1018 = cne_r(v1016, splat(4294967295u32 as u32));
																		v1019 = and_r(v969, v1018);
																		v1020 = bic_r(v969, v1018);
																		v1021 = any(&v1019);
																		if v1021 {
																			v1069 = bsl_r(v1019, and_r(v1016, splat(255u32 as u32)), splat(255u32 as u32));
																			v1072 = v1069;
																			break 'b225;
																		} else {
																			v1072 = splat(255u32 as u32);
																			break 'b225;
																		}
																	}
																	v1077 = orr_r(ceq_r(and_r(v100, ceq_r(v812, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v727);
																	v1078 = and_r(v1020, v1077);
																	v1079 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
																	v1080 = bsl_r(v1078, v1079, splat(4294967295u32 as u32));
																	v1081 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
																	v1082 = bsl_r(v1078, v1081, v1072);
																	v1083 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
																	{ let v = add_r(v1083, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1078, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
																	(v979, v980) = (v1080, v1082);
																	break 'b194;
																} else {
																	(v979, v980) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b194;
																}
															}
															'b208: {
																v981 = i1058d29fce7847d1(cx, fp.wrapping_add(22528), v918, a0, a1, v71, v482);
																v983 = ceq_r(v981, splat(4294967295u32 as u32));
																v984 = bic_r(v918, v983);
																v985 = any(&v984);
																if v985 {
																	v1090 = lda_u32(add64(a1, cat_w(add_r(v981, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v984);
																	v1091 = bsl_r(v984, v1090, splat(0u32 as u32));
																	v1094 = v1091;
																	break 'b208;
																} else {
																	v1094 = splat(0u32 as u32);
																	break 'b208;
																}
															}
															v1095 = ibf3ffbd54bc103d4(cx, fp.wrapping_add(22528), v918, a0, a1, v71, v482);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v706)), R([vdupq_n_u32(0); 1]))), v918, v913);
															v1105 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1105, v918, (lo::<1, 2>(v487)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v918, v488);
															v1118 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1119 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
															sta_u32(v1118, v918, (lo::<1, 2>(v1119)));
															v1126 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1127 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
															sta_u32(v1126, v918, (lo::<1, 2>(v1127)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v918, v979);
															(v1137, v1138, v1139) = (v918, 0u32, splat(0u32 as u32));
															'l213: loop {
																'b228: {
																	v1140 = any(&v1137);
																	if v1140 {
																		v1178 = clt_r(splat(v1138 as u32), v488);
																		v1179 = and_r(v1137, v1178);
																		v1180 = any(&v1179);
																		if v1180 {
																			'b236: {
																				v1183 = fla((fp as u64).wrapping_add(20736), 8);
																				v1184 = i75d22dd9d4b06260(cx, fp.wrapping_add(22528), v1179, a0, a1, v71, v482, splat(v1138 as u32), v1183);
																				v1185 = add_r(v706, splat(8u32 as u32));
																				v1187 = add_r(v1185, splat(4u32.wrapping_mul(v1138) as u32));
																				v1191 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1187)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1191, v1179, splat(0u32 as u32));
																				v1194 = ceq_r(v1184, splat(1u32 as u32));
																				v1195 = and_r(v1179, v1194);
																				v1196 = any(&v1195);
																				if v1196 {
																					v1199 = ld64n((fp as u64).wrapping_add(20736) as u64);
																					v1200 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(22528), v1195, a1, a4, v1187, v1199);
																					v1201 = cne_r(v1200, splat(4294967295u32 as u32));
																					v1204 = and_r(v1201, cge_r(v1200, v706));
																					v1205 = and_r(v1195, v1204);
																					v1206 = bic_r(v1195, v1204);
																					v1207 = bsl_r(v1205, splat(3u32 as u32), v1184);
																					v1212 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1200, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1213 = lda_u32(v1212, v1205);
																					v1214 = bsl_r(v1205, v1213, splat(0u32 as u32));
																					v1215 = any(&v1206);
																					if v1215 {
																						v1258 = v1201;
																						v1259 = and_r(v1206, v1258);
																						v1260 = bic_r(v1206, v1258);
																						v1261 = bsl_r(v1259, splat(2u32 as u32), v1207);
																						v1262 = lda_u32(v1212, v1259);
																						v1263 = bsl_r(v1259, v1262, v1214);
																						v1264 = any(&v1260);
																						if v1264 {
																							'b243: {
																								v1268 = and_r(v100, cne_r(v812, splat(4294967295u32 as u32)));
																								v1271 = and_r(v1268, splat(if ((v1138 == 0u32)) { u32::MAX } else { 0 }));
																								v1272 = and_r(v1260, v1271);
																								v1273 = bic_r(v1260, v1271);
																								v1274 = any(&v1272);
																								if v1274 {
																									v1277 = bsl_r(v1272, splat(65535u32 as u32), v1263);
																									v1280 = v1277;
																									break 'b243;
																								} else {
																									v1280 = v1263;
																									break 'b243;
																								}
																							}
																							v1281 = any(&v1273);
																							if v1281 {
																								v1284 = ceq_r(v812, splat(4294967295u32 as u32));
																								v1285 = bic_r(v1273, v1284);
																								v1288 = orr_r(v980, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1285, v812, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1291 = bsl_r(v1273, orr_r(v1288, splat(v1138.wrapping_shl(16u32 as u32) as u32)), v1280);
																								(v1218, v1219) = (v1261, v1291);
																								break 'b236;
																							} else {
																								(v1218, v1219) = (v1261, v1280);
																								break 'b236;
																							}
																						} else {
																							(v1218, v1219) = (v1261, v1263);
																							break 'b236;
																						}
																					} else {
																						(v1218, v1219) = (v1207, v1214);
																						break 'b236;
																					}
																				} else {
																					(v1218, v1219) = (v1184, splat(0u32 as u32));
																					break 'b236;
																				}
																			}
																			v1220 = ceq_r(v1218, splat(2u32 as u32));
																			v1222 = orr_r(v1220, ceq_r(v1218, splat(4u32 as u32)));
																			v1225 = orr_r(v1222, ceq_r(v1218, splat(5u32 as u32)));
																			v1226 = and_r(v1179, v1225);
																			v1229 = bsl_r(v1226, orr_r(v1139, splat(1u32.wrapping_shl(v1138 as u32) as u32)), v1139);
																			sta_u32(v1191, v1179, v1218);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1179, v1219);
																			v1241 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1242 = ld64n((fp as u64).wrapping_add(20736) as u64);
																			sta_u32(v1241, v1179, (lo::<1, 2>(v1242)));
																			v1249 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1250 = ld64n((fp as u64).wrapping_add(20736) as u64);
																			sta_u32(v1249, v1179, (lo::<1, 2>(shr64(v1250, (32u64 as u32) % 64))));
																			v1255 = bic_r(v1179, v912);
																			v1256 = any(&v1255);
																			if v1256 {
																				v1294 = v1138.wrapping_add(1u32);
																				(v1137, v1138, v1139) = (v1255, v1294, v1229);
																				continue 'l213;
																			} else {
																				v1142 = v1229;
																				break 'b228;
																			}
																		} else {
																			v1142 = v1139;
																			break 'b228;
																		}
																	} else {
																		v1142 = v1139;
																		break 'b228;
																	}
																}
																v1144 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1094.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
																v1149 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1151 = orr_r(v914, R(core::array::from_fn(|r| vshlq_u32(v740.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																v1153 = orr_r(v1151, R(core::array::from_fn(|r| vshlq_u32(v915.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																v1157 = and_r(v1095, ceq_r(and_r(v1142, v1144), v1144));
																v1158 = bic_r(v918, v1157);
																sta_u32(v1149, v918, orr_r(v1153, bsl_r(v1158, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v918, v1142);
																v1171 = bsl_r(v918, add_r(v706, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v488))), v706);
																v1173 = ne64(v486, v106);
																v1174 = and_r(v918, v1173);
																v1175 = bsl_r(v1174, splat(if false { u32::MAX } else { 0 }), v445);
																(v714, v715, v716, v717, v718, v719) = (v912, v1171, v916, v913, v914, v1175);
																break 'b90;
															}
														} else {
															(v714, v715, v716, v717, v718, v719) = (v912, v706, v916, v913, v914, v445);
															break 'b90;
														}
													} else {
														(v714, v715, v716, v717, v718, v719) = (v751, v706, v752, v443, v755, v445);
														break 'b90;
													}
												}
											} else {
												(v714, v715, v716, v717, v718, v719) = (v705, v706, v707, v443, v444, v445);
												break 'b90;
											}
										}
										v720 = bic_r(v456, v714);
										v721 = any(&v720);
										if v721 {
											v1297 = v438.wrapping_add(1u32);
											(v437, v438, v439, v440, v441, v442, v443, v444, v445) = (v720, v1297, v481, v715, v714, v716, v717, v718, v719);
											continue 'l37;
										} else {
											(v448, v449, v450) = (v714, v715, v716);
											break 'b49;
										}
									} else {
										(v448, v449, v450) = (v441, v440, v442);
										break 'b49;
									}
								} else {
									(v448, v449, v450) = (v441, v440, v442);
									break 'b49;
								}
							}
							v451 = bic_r(v307, v448);
							v452 = any(&v451);
							if v452 {
								'b64: {
									v1300 = and_r(v451, v225);
									v1301 = any(&v1300);
									if v1301 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v449)), R([vdupq_n_u32(0); 1]))), v1300, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, v146);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1300, splat(0u32 as u32));
										v1351 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
										sta_u32(v241, v1300, v1351);
										v1353 = bsl_r(v1300, splat(0u32 as u32), v450);
										v1354 = orr_r(v448, v1300);
										(v1357, v1358) = (v1354, v1353);
										break 'b64;
									} else {
										(v1357, v1358) = (v448, v450);
										break 'b64;
									}
								}
								v1359 = bic_r(v451, v1357);
								v1360 = any(&v1359);
								if v1360 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v449)), R([vdupq_n_u32(0); 1]))), v1359, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1359, v146);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1359, v102);
									v1383 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									sta_u32_o(v1383, v1359, orr_r(splat(255u32 as u32), v103));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1359, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1359, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1359, splat(4294967295u32 as u32));
									(v1406, v1407, v1408, v1409, v1410) = (v1359, 0u32, v1358, v1357, splat(0u32 as u32));
									'l73: loop {
										'b84: {
											v1411 = any(&v1406);
											if v1411 {
												v1420 = clt_r(splat(v1407 as u32), v102);
												v1421 = and_r(v1406, v1420);
												v1422 = any(&v1421);
												if v1422 {
													'b102: {
														v1425 = fla((fp as u64).wrapping_add(15360), 8);
														v1426 = i32c0657e4151881a(cx, fp.wrapping_add(22528), v1421, a0, a1, v71, v1407, v1425);
														v1427 = add_r(v449, splat(8u32 as u32));
														v1429 = add_r(v1427, splat(4u32.wrapping_mul(v1407) as u32));
														v1431 = ceq_r(v1426, splat(1u32 as u32));
														v1432 = and_r(v1421, v1431);
														v1433 = bic_r(v1421, v1431);
														v1434 = any(&v1432);
														if v1434 {
															v1437 = ld64n((fp as u64).wrapping_add(15360) as u64);
															v1438 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(22528), v1432, a1, a4, v449, v1437);
															v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
															v1441 = and_r(v1432, v1440);
															v1442 = bsl_r(v1441, splat(6u32 as u32), v1408);
															v1443 = orr_r(v1409, v1441);
															v1444 = bic_r(v1432, v1443);
															v1445 = bsl_r(v1444, splat(2u32 as u32), v1426);
															v1451 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1438, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1444);
															v1452 = bsl_r(v1444, v1451, splat(0u32 as u32));
															(v1455, v1456, v1457, v1458) = (v1445, v1442, v1443, v1452);
															break 'b102;
														} else {
															(v1455, v1456, v1457, v1458) = (v1426, v1408, v1409, splat(0u32 as u32));
															break 'b102;
														}
													}
													'b114: {
														v1460 = ceq_r(v1455, splat(6u32 as u32));
														v1461 = and_r(v1433, v1460);
														v1462 = bic_r(v1433, v1460);
														v1463 = bsl_r(v1461, splat(6u32 as u32), v1456);
														v1464 = orr_r(v1457, v1461);
														v1466 = ceq_r(v1455, splat(0u32 as u32));
														v1467 = and_r(v1462, v1466);
														v1468 = bsl_r(v1467, splat(8u32 as u32), v1463);
														v1469 = orr_r(v1464, v1467);
														v1470 = bic_r(v1421, v1469);
														v1471 = any(&v1470);
														if v1471 {
															v1475 = bsl_r(v1470, orr_r(v1410, splat(1u32.wrapping_shl(v1407 as u32) as u32)), v1410);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1429)), R([vdupq_n_u32(0); 1]))), v1470, v1455);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1470, v1458);
															v1491 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1492 = ld64n((fp as u64).wrapping_add(15360) as u64);
															sta_u32(v1491, v1470, (lo::<1, 2>(v1492)));
															v1499 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1500 = ld64n((fp as u64).wrapping_add(15360) as u64);
															sta_u32(v1499, v1470, (lo::<1, 2>(shr64(v1500, (32u64 as u32) % 64))));
															v1507 = v1475;
															break 'b114;
														} else {
															v1507 = v1410;
															break 'b114;
														}
													}
													if v1471 {
														v1509 = v1407.wrapping_add(1u32);
														(v1406, v1407, v1408, v1409, v1410) = (v1470, v1509, v1468, v1469, v1507);
														continue 'l73;
													} else {
														(v1413, v1414, v1415) = (v1469, v1507, v1468);
														break 'b84;
													}
												} else {
													(v1413, v1414, v1415) = (v1409, v1410, v1408);
													break 'b84;
												}
											} else {
												(v1413, v1414, v1415) = (v1409, v1410, v1408);
												break 'b84;
											}
										}
										v1416 = bic_r(v1359, v1413);
										v1417 = any(&v1416);
										if v1417 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1416, v1414);
											v1518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
											sta_u32(v241, v1416, v1518);
											v1520 = bsl_r(v1416, splat(0u32 as u32), v1415);
											v81 = v1520;
											break 'b5;
										} else {
											v81 = v1415;
											break 'b5;
										}
									}
								} else {
									v81 = v1358;
									break 'b5;
								}
							} else {
								v81 = v450;
								break 'b5;
							}
						}
					} else {
						v81 = v305;
						break 'b5;
					}
				}
			} else {
				v81 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v79 = i8f0092c1b70784bc(cx, fp.wrapping_add(0), v25, v55, v59, a2, a3, a4, v64, a6, a7);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5d9df923496f300(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v21: u32;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = a0.wrapping_add(8u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = a0.wrapping_add(40u64);
		v14 = (((v11 as u64)) as *const u64).read_unaligned();
		v15 = icf49a503777bf73f(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
		if ((v15 != 4294967295u32)) {
			(v18, v19, v20) = (v15, v4, v10);
			'l3: loop {
				'b7: {
					v21 = ifad974beac024767(cx, fp.wrapping_add(2560), v0, a0, v18);
					if (((((v21 & ((!2147483648u32)))).wrapping_shr(16u32 as u32)) == a2)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, v18);
						break 'b7;
					} else {
						(v37, v38) = (v19, v20);
						break 'b7;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = i83fea38eed49d4f9(cx, fp.wrapping_add(1536), v39, a0, a1, v18);
					if v40 {
						if ((v42 != 4294967295u32)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l3;
						} else {
							(v27, v28) = (v37, v38);
							break 'b4;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b4;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v10);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia617b9e74793254c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	if428f35b9755da7e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia68689ccfdca79f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia68ae776a87c55e4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i71d36bb9754c8f86(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ord_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia68ba6dd4f94ca1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i5e13e84a9d09a287(cx, fp.wrapping_add(7680), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia69add908b9a7c15(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32_o(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(11264), v31, a1, a2, splat(v19 as u32));
					v36 = i98a79a84dcf2bd9d(cx, fp.wrapping_add(11264), v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `ch_agg_result`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia70898305d203788(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: R<1>;
	let mut v51: R<2>;
	let mut v52: i64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = fla((fp as u64).wrapping_add(7936), 376);
	v18 = fla((fp as u64).wrapping_add(19968), 376);
	id47b7467b654d603(cx, fp.wrapping_add(33280), v2, a0, a2, a3);
	v20 = fla((fp as u64).wrapping_add(52736), 376);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(52736), &v2, 376);
	cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19968), &v2, 376);
	v23 = iff322a4aee70ec69(cx, fp.wrapping_add(33280), v2, v17);
	(v25, v26, v27, v28) = (v2, v23, v8, splat(if v14 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = cne_r(v26, splat(4294967295u32 as u32));
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b11: {
						v42 = i7229531ef0fd6043(cx, fp.wrapping_add(33280), v38, a0, a1, v26);
						v44 = ceq_r(v42, R([vdupq_n_u32(0); 1]));
						v45 = and_r(v38, v44);
						v46 = bic_r(v38, v45);
						v47 = bic_r(v46, v27);
						v48 = any(&v47);
						if v48 {
							'b12: {
								v51 = i71f9f898b0451e24(cx, fp.wrapping_add(40960), v47, a0, splat(v16 as u32), v26, splat(2u32 as u32));
								v52 = ((-1i64 as i32) as i64);
								v53 = i9af1be78354311e5(cx, fp.wrapping_add(33280), v47, a0, a2, a3, v51, v52, v52);
								v54 = cne_r(v53, splat(4294967295u32 as u32));
								v55 = v54;
								v56 = and_r(v47, v55);
								v57 = any(&v56);
								if v57 {
									v65 = cat_w(v53, R([vdupq_n_u32(0); 1]));
									v66 = fla((fp as u64).wrapping_add(32512), 8);
									v67 = i2807b4c3b8e3c5df(cx, fp.wrapping_add(33280), v56, splat64(a0 as u64), a2, v65, v66);
									v69 = bsl_r(v56, ceq_r(v67, splat(1u32 as u32)), v54);
									v72 = v69;
									break 'b12;
								} else {
									v72 = v54;
									break 'b12;
								}
							}
							v73 = v72;
							v74 = and_r(v47, v73);
							v75 = fla((fp as u64).wrapping_add(32512), 8);
							v76 = ld64n((fp as u64).wrapping_add(32512) as u64);
							v79 = and_r(v72, eq64(v76, a4));
							v80 = and_r(v47, v79);
							v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v28);
							v82 = orr_r(v27, v80);
							(v60, v61) = (v82, v81);
							break 'b11;
						} else {
							(v60, v61) = (v27, v28);
							break 'b11;
						}
					}
					v62 = bic_r(v38, v60);
					v63 = any(&v62);
					if v63 {
						v84 = iff322a4aee70ec69(cx, fp.wrapping_add(33280), v62, v17);
						(v25, v26, v27, v28) = (v62, v84, v60, v61);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v61);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
	}
}

