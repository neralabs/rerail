//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8040bef48ff55080(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = i55d2704a3a1bac32(cx, fp.wrapping_add(2048), v3, a0, a1, v14);
				v17 = ib9bb908e5670916f(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = ib9bb908e5670916f(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d4faece0369b16(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d60ece612cdf63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811f3fd88973f490(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v95: R<1>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v18);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = lda_u8(add64(a0, cat_w(v40, R([vdupq_n_u32(0); 1]))), v55);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 1]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<1, 2>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814b917bbcffb885(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8153761c8bd79f4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	v1 = k;
	v7 = (fp as u64).wrapping_add(512);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(((v7 as u64)) as *mut u64).write_unaligned(v9);
	v11 = (fp as u64).wrapping_add(520);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = if34389febf799c5f(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	(((v11 as u64)) as *mut u32).write_unaligned(v16);
	v18 = (fp as u64).wrapping_add(524);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i86fb8ed3e2c73c95(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	(((v18 as u64)) as *mut u32).write_unaligned(v21);
	v23 = (fp as u64).wrapping_add(528);
	(((v23 as u64)) as *mut u8).write_unaligned((false as u8));
	v25 = (fp as u64).wrapping_add(1536);
	v26 = a2.wrapping_add(v25);
	core::ptr::copy((v7 as u64) as *const u8, (v26 as u64) as *mut u8, 24);
	return ;
}

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i816cc702174eedc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: u32;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = 0i64;
		v33 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v40 = and_r(a2, splat(255u32 as u32));
		v42 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v44 = and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v46 = ceq_r(v44, splat(253u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = add_r(splat(4u32 as u32), v40);
			v52 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a1), v50)));
			v59 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v47, v56), 1);
			v61 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v59));
			v64 = ldg_u64_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v47, v61), 1);
			v65 = v64;
			(v68, v69) = (v47, v65);
			break 'b3;
		} else {
			(v68, v69) = (v11, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			'b9: {
				v74 = ceq_r(v44, splat(252u32 as u32));
				v75 = and_r(v70, v74);
				v76 = any(&v75);
				if v76 {
					v81 = add_r(splat(4u32 as u32), v40);
					v83 = (((v35.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v87 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v83 as u32), a1), v81)));
					v90 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v75, v87), 1);
					v92 = bsl_w(v75, cat_w(v90, R([vdupq_n_u32(0); 1])), v69);
					v93 = orr_r(v68, v75);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v68, v69);
					break 'b9;
				}
			}
			v98 = bic_r(v70, v96);
			v99 = any(&v98);
			if v99 {
				'b14: {
					v101 = v35.wrapping_add(324u64);
					v102 = (((v101 as u64)) as *const u32).read_unaligned();
					v106 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v102 as u32), a1), splat(0u32 as u32))));
					v109 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v98, v106), 1);
					v110 = i393b7385320dc6fc(cx, fp.wrapping_add(12800), v98, v37, v109, v40);
					v111 = add_r(v110, splat(4u32 as u32));
					v114 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v111), 1);
					v115 = i66bf22d8191d49a1(cx, fp.wrapping_add(12800), v98, v39, v114);
					v116 = add_r(v110, splat(12u32 as u32));
					v118 = add64(splat64(v37 as u64), cat_w(v116, R([vdupq_n_u32(0); 1])));
					v119 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v98, v116), 1);
					v123 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
					v124 = and_r(v98, v123);
					v125 = bic_r(v98, v123);
					v126 = any(&v124);
					if v126 {
						v130 = iad53dd0d90417a96(cx, fp.wrapping_add(12800), v124, v39, a0.wrapping_add(200u64), v115);
						v133 = v130;
						break 'b14;
					} else {
						v133 = splat(v16 as u32);
						break 'b14;
					}
				}
				'b17: {
					v134 = bsl_r(v125, splat(4294967295u32 as u32), v133);
					v136 = cne_r(v134, splat(4294967295u32 as u32));
					v137 = and_r(v98, v136);
					v138 = any(&v137);
					if v138 {
						v140 = a0.wrapping_add(200u64);
						v141 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v140 as u64) as *const u8, (v141 as u64) as *mut u8, 56);
						v143 = (((v141 as u64)) as *const u64).read_unaligned();
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						v146 = add_r(splat(v145 as u32), v134);
						v150 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v143 as u64))) as *const u32, v146.0[r], v137.0[r]) }]);
						v151 = i6c2029adf23c09f0(cx, fp.wrapping_add(20992), v137, a0, v150);
						v152 = add_r(splat(4u32 as u32), v40);
						v153 = (((v101 as u64)) as *const u32).read_unaligned();
						v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), a1), v152)));
						v160 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v137, v157), 1);
						v161 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(12800), v137, v151, v160, v42);
						v162 = bsl_w(v137, v161, v97);
						v163 = orr_r(v96, v137);
						(v166, v167) = (v163, v162);
						break 'b17;
					} else {
						(v166, v167) = (v96, v97);
						break 'b17;
					}
				}
				v168 = bic_r(v98, v166);
				v169 = any(&v168);
				if v169 {
					'b22: {
						v171 = (((v101 as u64)) as *const u32).read_unaligned();
						v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v171 as u32), a1), splat(2u32 as u32))));
						v178 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v175), 1);
						v179 = v178;
						v180 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v168, v116), 1);
						v183 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v180.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
						v184 = v183;
						v185 = and_r(v168, v184);
						v186 = any(&v185);
						if v186 {
							v189 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v185, v116), 1);
							v193 = bsl_r(v185, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v189.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), v183);
							v196 = v193;
							break 'b22;
						} else {
							v196 = v183;
							break 'b22;
						}
					}
					'b25: {
						v197 = v196;
						v198 = and_r(v168, v197);
						v200 = bsl_r(v198, sub_r(R([vdupq_n_u32(0); 1]), v179), v179);
						v201 = add_r(splat(4u32 as u32), v40);
						v202 = (((v101 as u64)) as *const u32).read_unaligned();
						v206 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v202 as u32), a1), v201)));
						v209 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v168, v206), 1);
						v210 = a0.wrapping_add(200u64);
						v211 = i136a5158ff019922(cx, fp.wrapping_add(12800), v168, v39, v210, v115);
						v213 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v216 = and_r(v213, cne_r(v211, splat(4294967295u32 as u32)));
						v217 = and_r(v168, v216);
						v218 = any(&v217);
						if v218 {
							v220 = i84c0f9f47288a317(cx, fp.wrapping_add(12800), v217, a0, v210, v211, v209, v42);
							v221 = bsl_w(v217, v220, v167);
							v222 = orr_r(v166, v217);
							(v225, v226) = (v222, v221);
							break 'b25;
						} else {
							(v225, v226) = (v166, v167);
							break 'b25;
						}
					}
					v227 = bic_r(v168, v225);
					v228 = any(&v227);
					if v228 {
						'b30: {
							v230 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v227, v116), 1);
							v232 = cne_r(and_r(v230, splat(536870912u32 as u32)), splat(0u32 as u32));
							v236 = and_r(v232, cne_r(and_r(v209, splat(1073741824u32 as u32)), splat(0u32 as u32)));
							v237 = and_r(v227, v236);
							v238 = any(&v237);
							if v238 {
								v241 = add_r(v110, splat(8u32 as u32));
								v244 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v237, v241), 1);
								v246 = ceq_r(v42, sub_r(v244, splat(1u32 as u32)));
								v249 = orr_r(v246, ceq_r(v209, splat(2147483647u32 as u32)));
								v250 = and_r(v237, v249);
								v251 = bsl_w(v250, splat64((0i64 as i64) as u64), v226);
								v252 = orr_r(v225, v250);
								v253 = bic_r(v237, v252);
								v255 = bsl_r(v253, sub_r(R([vdupq_n_u32(0); 1]), v200), v200);
								v257 = bsl_r(v253, and_r(v209, splat(1073741823u32 as u32)), v209);
								(v260, v261, v262, v263) = (v252, v255, v257, v251);
								break 'b30;
							} else {
								(v260, v261, v262, v263) = (v225, v200, v209, v226);
								break 'b30;
							}
						}
						v264 = bic_r(v227, v260);
						v265 = any(&v264);
						if v265 {
							v267 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v264, v116), 1);
							v270 = i3d03c34cab75785f(cx, fp.wrapping_add(12800), v264, a0, a1, v115, and_r(R([{ let r = 0usize; vshlq_u32(v267.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), v261);
							v271 = i51703446e5a1ccb5(cx, fp.wrapping_add(12800), v264, a0, v39, v115, v270, v262, v42);
							v272 = bsl_w(v264, v271, v263);
							v79 = v272;
							break 'b8;
						} else {
							v79 = v263;
							break 'b8;
						}
					} else {
						v79 = v226;
						break 'b8;
					}
				} else {
					v79 = v167;
					break 'b8;
				}
			} else {
				v79 = v97;
				break 'b8;
			}
		} else {
			v79 = v69;
			break 'b8;
		}
	}
	return v79;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f15c74c4599ddc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v53: u32;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v102: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v124: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v11 = k;
	v53 = 0u32;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v11, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v11) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v11, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v11, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v102 = v78.wrapping_add(24u64);
			v103 = (((v102 as u64)) as *const u32).read_unaligned();
			v104 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v63, v103);
			v106 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v107 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v63, v106);
			v109 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v110 = v81.wrapping_add(8u64);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v113 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v114 = i3da52405010071fc(cx, fp.wrapping_add(27136), v11, v63, v113);
			v115 = (fp as u64).wrapping_add(19712);
			v116 = (fp as u64).wrapping_add(30720);
			i457f0031d8d30ec0(cx, fp.wrapping_add(27136), v11, v78, v104, v107, 8u32, v109, v111, v114, v115.wrapping_sub(v116));
			v119 = fla((fp as u64).wrapping_add(19712), 56);
			v120 = (l64(v119)[first(&v11) & 7] as u64);
			core::ptr::copy((v120 as u64) as *const u8, (v115 as u64) as *mut u8, 56);
			v124 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v129 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v131 = cge_r(v124, splat(v129 as u32));
			v132 = and_r(v11, v131);
			v133 = bic_r(v11, v132);
			v134 = any(&v133);
			if v134 {
				v137 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(27136), v133, v63, v137);
				v140 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(27136), v133, v63, v140);
				v143 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v124), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v133, v147), 1);
				v151 = (((v81 as u64)) as *const u32).read_unaligned();
				v154 = cne_r(R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(5u32 as u32));
				v155 = and_r(v133, v154);
				v156 = orr_r(v132, v155);
				v157 = bic_r(v133, v156);
				v158 = any(&v157);
				if v158 {
					v161 = v78.wrapping_add(20u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i3da52405010071fc(cx, fp.wrapping_add(27136), v157, v63, v162);
					v164 = (((v110 as u64)) as *const u32).read_unaligned();
					v165 = i4b902f51de5eab81(cx, fp.wrapping_add(27136), v157, v138, v163, v141, v124, v151, 5u32, v164);
					v167 = ceq_r(v165, splat(4294967295u32 as u32));
					v168 = and_r(v157, v167);
					v169 = orr_r(v156, v168);
					v170 = bic_r(v157, v169);
					v171 = any(&v170);
					if v171 {
						'b16: {
							v174 = i1a19615b75f67318(cx, fp.wrapping_add(27136), v170, v138, v141, v124, v151);
							v175 = v174;
							v176 = and_r(v170, v175);
							v177 = bic_r(v170, v175);
							v178 = any(&v176);
							if v178 {
								v182 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v182);
								v186 = v183;
								break 'b16;
							} else {
								v186 = v56;
								break 'b16;
							}
						}
						'b19: {
							v187 = any(&v177);
							if v187 {
								v190 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v191 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v190);
								v192 = bsl_w(v177, splat64(v191 as u64), splat64(v186 as u64));
								v195 = v192;
								break 'b19;
							} else {
								v195 = splat64(v186 as u64);
								break 'b19;
							}
						}
						'b22: {
							v196 = and_r(v150, splat(268435455u32 as u32));
							v197 = v78.wrapping_add(8u64);
							v198 = (((v197 as u64)) as *const u32).read_unaligned();
							v199 = i3da52405010071fc(cx, fp.wrapping_add(27136), v170, v63, v198);
							v200 = v78.wrapping_add(12u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v170, v63, v201);
							v203 = (((v161 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v170, v63, v203);
							v205 = (((v102 as u64)) as *const u32).read_unaligned();
							v206 = i3da52405010071fc(cx, fp.wrapping_add(27136), v170, v63, v205);
							v207 = i141dc73ba73d7d22(cx, fp.wrapping_add(27136), v170, v63, v138, v199, v202, v204, v206, v115, v141, v124, v165, 5u32);
							if v178 {
								v209 = (((v197 as u64)) as *const u32).read_unaligned();
								v210 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v209);
								v211 = (((v200 as u64)) as *const u32).read_unaligned();
								v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v211);
								v213 = (((v161 as u64)) as *const u32).read_unaligned();
								v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v213);
								v215 = (((v102 as u64)) as *const u32).read_unaligned();
								v216 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v215);
								v218 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v219 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v63, v218);
								v220 = i8aa6dc171c2a8926(cx, fp.wrapping_add(27136), v176, v63, v138, v210, v212, v214, v216, v115, v141, v124, v165, 5u32, v219, v196);
								v223 = v220;
								break 'b22;
							} else {
								v223 = splat(v53 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v187 {
								v225 = (((v197 as u64)) as *const u32).read_unaligned();
								v226 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v225);
								v227 = (((v200 as u64)) as *const u32).read_unaligned();
								v228 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v227);
								v229 = (((v161 as u64)) as *const u32).read_unaligned();
								v230 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v229);
								v231 = (((v102 as u64)) as *const u32).read_unaligned();
								v232 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v231);
								v234 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v63, v234);
								v236 = i8aa6dc171c2a8926(cx, fp.wrapping_add(27136), v177, v63, v138, v226, v228, v230, v232, v115, v141, v124, v165, 5u32, v235, v196);
								v237 = bsl_r(v177, v236, v223);
								v240 = v237;
								break 'b25;
							} else {
								v240 = v223;
								break 'b25;
							}
						}
						v241 = add_r(v196, v240);
						(v243, v244) = (v170, v241);
						'l26: loop {
							v245 = any(&v243);
							if v245 {
								v249 = clt_r(v244, add_r(v196, v207));
								v250 = and_r(v243, v249);
								v251 = any(&v250);
								if v251 {
									i761f321b1fe3059d(cx, fp.wrapping_add(27136), v250, v195, v244);
									v255 = bic_r(v250, v169);
									v256 = any(&v255);
									if v256 {
										v259 = add_r(v244, splat(1u32 as u32));
										(v243, v244) = (v255, v259);
										continue 'l26;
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
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f2e591f89ca84c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v20 = add64(a2, splat64(24u64 as u64));
	v21 = lda_u32(v20, v3);
	v22 = { let w0 = words1(a4); let w1 = words1(v21); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v23 = lda_u32(v20, v3);
	v24 = { let w0 = words1(a4); let w1 = words1(v23); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v25 = lda_u32(a2, v3);
	v27 = cge_r(v22, v25);
	v28 = and_r(v3, v27);
	v29 = bic_r(v3, v28);
	v30 = any(&v29);
	if v30 {
		v32 = i246f24e940490e2d(cx, fp.wrapping_add(16384), v29, a0, a2, v22);
		v33 = i246f24e940490e2d(cx, fp.wrapping_add(26624), v29, a0, a2, v22);
		v37 = lda_u32_o(add64(a0, cat_w(add_r(v33, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v29);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = and_r(v29, v39);
		v41 = orr_r(v28, v40);
		v42 = bic_r(v29, v41);
		v43 = any(&v42);
		if v43 {
			v46 = lda_u64(a1, v42);
			v51 = lda_u32_o(add64(v46, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v42);
			v52 = lda_u64(a1, v42);
			v53 = add64(a1, splat64(20u64 as u64));
			v54 = lda_u32(v53, v42);
			v59 = lda_u64_o(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), v51)), R([vdupq_n_u32(0); 1]))), v42);
			v60 = add_r(v32, splat(32u32 as u32));
			v61 = (!3u32);
			v63 = cat_w(and_r(v60, splat(v61 as u32)), R([vdupq_n_u32(0); 1]));
			v66 = lda_u32_o(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 1]))), v42);
			v70 = lo::<1, 2>(add64(v63, mul64(sx64(v66), splat64((4i64 as i64) as u64))));
			v71 = lo::<1, 2>(v59);
			v73 = lda_u32(add64(a2, splat64(32u64 as u64)), v42);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v70, mul_r(splat(4u32 as u32), and_r(v71, sub_r(v73, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v42);
			v82 = lo::<1, 2>(shr64(v59, (32u64 as u32) % 64));
			v83 = (!1u32);
			v84 = and_r(v82, splat(v83 as u32));
			(v87, v88, v89) = (v42, v24, v10);
			'l5: loop {
				v90 = any(&v87);
				if v90 {
					v92 = cgt_r(v88, v80);
					v96 = and_r(v92, cgt_r(add_r(v88, splat(8u32 as u32)), v24));
					v97 = and_r(v87, v96);
					v98 = any(&v97);
					if v98 {
						'b14: {
							v101 = lda_u64(a1, v97);
							v102 = lda_u32(v20, v97);
							v110 = lda_u32(add64(v101, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v22, v102), v88), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v97);
							v111 = lda_u64(a1, v97);
							v112 = lda_u32(v53, v97);
							v117 = lda_u64(add64(v111, cat_w(add_r(v112, mul_r(splat(8u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v97);
							v122 = cne_r(and_r((lo::<1, 2>(shr64(v117, (32u64 as u32) % 64))), splat(v83 as u32)), v84);
							v123 = and_r(v97, v122);
							v124 = bic_r(v97, v89);
							v125 = bic_r(v124, v123);
							v126 = bic_r(v125, v41);
							v127 = any(&v126);
							if v127 {
								'b15: {
									v130 = add64(a2, splat64(40u64 as u64));
									v131 = lda_u32(v20, v126);
									v132 = { let w0 = words1(v110); let w1 = words1(v131); let mut _o = [0u32; 8]; let mut _m = bits(&v126); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
									v133 = lda_u32(v20, v126);
									v135 = i260846c3ef1b402f(cx, fp.wrapping_add(16384), v126, v130, v132, ({ let w0 = words1(v51); let w1 = words1(v133); let mut _o = [0u32; 8]; let mut _m = bits(&v126); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), a0, v32);
									v136 = v135;
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										v146 = add_r(v32, splat(48u32 as u32));
										v148 = cat_w(and_r(v146, splat(v61 as u32)), R([vdupq_n_u32(0); 1]));
										v151 = lda_u32(add64(a0, cat_w(v146, R([vdupq_n_u32(0); 1]))), v137);
										v155 = lo::<1, 2>(add64(v148, mul64(sx64(v151), splat64((4i64 as i64) as u64))));
										v159 = add64(a0, cat_w(add_r(v155, mul_r(splat(4u32 as u32), v24)), R([vdupq_n_u32(0); 1])));
										v160 = lda_u32(v159, v137);
										sta_u32(v159, v137, orr_r(v160, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v165 = orr_r(v89, v126);
								v141 = v165;
								break 'b14;
							} else {
								v141 = v89;
								break 'b14;
							}
						}
						v142 = bic_r(v97, v141);
						v143 = bic_r(v142, v41);
						v144 = any(&v143);
						if v144 {
							v167 = sub_r(v88, splat(1u32 as u32));
							(v87, v88, v89) = (v143, v167, v141);
							continue 'l5;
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
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i822120a687bfcb29(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i824f4d590d68fab4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v7) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v7, v62);
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v64, v70);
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
					(v85, v86) = (0u32, splat(v46 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v64, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v64, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v64, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v64, v115);
							if v117 {
								v143 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								ic1330ad1bec6ca81(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v86);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(41728);
								v161 = iota(cx.lid0 % 32);
								v162 = (words1(v161)[first(&v116) & 7] as u32);
								v165 = v160.wrapping_add((((v162 as u64)).wrapping_mul(64u64)));
								v166 = (fp as u64).wrapping_add(49664);
								i7e58f0dc5a9ddae0(cx, fp.wrapping_add(46592), v116, v158, v159, v165.wrapping_sub(v166));
								v169 = (((v156 as u64)) as *const u32).read_unaligned();
								v170 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v169);
								(v173, v174) = (v159, v155);
								break 'b25;
							} else {
								(v173, v174) = (v46, v86);
								break 'b25;
							}
						}
						v176 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v64) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v64, v93, v176);
						if v65 {
							v179 = v85.wrapping_add(1u32);
							if v65 {
								if ((v179 < v49)) {
									(v85, v86) = (v179, v174);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v64);
		return ;
	} else {
		return ;
	}
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i825737f4ea36bf17(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> bool {
	let mut v10: R<1>;
	let mut v16: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v243: u32;
	let mut v241: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v155: bool;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v263: u32;
	let mut v265: bool;
	let mut v268: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v270: u64;
	let mut v274: u16;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v193: i64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v206: bool;
	let mut v282: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v305: bool;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v229: i64;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v311: bool;
	let mut v314: bool;
	let mut v306: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v332: bool;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v287: u64;
	let mut v291: u16;
	let mut v292: u32;
	let mut v294: u64;
	let mut v301: bool;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v459: u32;
	let mut v346: i64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v355: i64;
	let mut v358: i32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v318: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v394: R<1>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v407: i64;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v435: R<1>;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: i64;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v424: bool;
	let mut v425: R<1>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(360u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v141 = add_r(v129, R([{ let r = 0usize; vshlq_u32(sub_r(v130, v129).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v142 = i5112031cd11b274d(cx, fp.wrapping_add(6144), v135, a0, a1, v141, splat(v56 as u32));
											v144 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v145 = and_r(v135, v144);
											v146 = bic_r(v135, v144);
											v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v129);
											v149 = bsl_r(v146, v141, v130);
											(v128, v129, v130) = (v135, v148, v149);
											continue 'l30;
										} else {
											(v152, v153, v154) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v152, v153, v154) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v155 = any(&v152);
										if v155 {
											v158 = clt_r(v153, v154);
											v159 = and_r(v152, v158);
											v160 = any(&v159);
											if v160 {
												v165 = add_r(v153, R([{ let r = 0usize; vshlq_u32(sub_r(v154, v153).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
												v166 = i5112031cd11b274d(cx, fp.wrapping_add(6144), v159, a0, a1, v165, splat(v56 as u32));
												v168 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v169 = and_r(v159, v168);
												v170 = bic_r(v159, v168);
												v172 = bsl_r(v169, add_r(v165, splat(1u32 as u32)), v153);
												v173 = bsl_r(v170, v165, v154);
												(v152, v153, v154) = (v159, v172, v173);
												continue 'l41;
											} else {
												(v176, v177, v178) = (v10, v129, v153);
												break 'b50;
											}
										} else {
											(v176, v177, v178) = (v10, v129, v153);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v179 = any(&v176);
											if v179 {
												v182 = clt_r(v177, v178);
												v183 = and_r(v176, v182);
												v184 = any(&v183);
												if v184 {
													v189 = add_r(v177, R([{ let r = 0usize; vshlq_u32(sub_r(v178, v177).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
													v190 = (((v50 as u64)) as *const u32).read_unaligned();
													v191 = i92962890b03ced1b(cx, fp.wrapping_add(6144), v183, a1, v189, splat(v190 as u32));
													v193 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v195 = lt64s(v191, splat64(v193 as u64));
													v196 = and_r(v183, v195);
													v197 = bic_r(v183, v195);
													v199 = bsl_r(v196, add_r(v189, splat(1u32 as u32)), v177);
													v200 = bsl_r(v197, v189, v178);
													(v176, v177, v178) = (v183, v199, v200);
													continue 'l50;
												} else {
													(v203, v204, v205) = (v10, v177, v153);
													break 'b58;
												}
											} else {
												(v203, v204, v205) = (v10, v177, v153);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v205);
													v219 = and_r(v203, v218);
													v220 = any(&v219);
													if v220 {
														v225 = add_r(v204, R([{ let r = 0usize; vshlq_u32(sub_r(v205, v204).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
														v226 = (((v50 as u64)) as *const u32).read_unaligned();
														v227 = i92962890b03ced1b(cx, fp.wrapping_add(6144), v219, a1, v225, splat(v226 as u32));
														v229 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v231 = ge64s(splat64(v229 as u64), v227);
														v232 = and_r(v219, v231);
														v233 = bic_r(v219, v231);
														v235 = bsl_r(v232, add_r(v225, splat(1u32 as u32)), v204);
														v236 = bsl_r(v233, v225, v205);
														(v203, v204, v205) = (v219, v235, v236);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v48 {
					v243 = 0u32;
					break 'b31;
				} else {
					v241 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v243 = v241;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v243)) {
					(v246, v247, v248, v249) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v250 = i5a998ee151fdff86(cx, fp.wrapping_add(6144), v246, a1, v247);
							v252 = (((base_on(&v246, (v250.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v253 = (v252 == 2u32);
							if v253 {
								v263 = (((base_on(&v246, (v250.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v265 = if any(&v246) { ((v263 > v56)) } else { v253 };
								v268 = v265;
								break 'b51;
							} else {
								v268 = v253;
								break 'b51;
							}
						}
						'b59: {
							if v268 {
								v270 = v250.wrapping_add(8u64);
								v274 = (((base_on(&v246, (v270.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v275 = (v274 as u32);
								v276 = (((base_on(&v246, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v278 = if any(&v246) { ((v275 == v276)) } else { v268 };
								v281 = v278;
								break 'b59;
							} else {
								v281 = v268;
								break 'b59;
							}
						}
						'b69: {
							v282 = any(&v246);
							if v282 {
								'b70: {
									if v57 {
										v311 = if any(&v246) { v281 } else { v57 };
										v314 = v311;
										break 'b70;
									} else {
										v314 = v57;
										break 'b70;
									}
								}
								if v314 {
									(v284, v285, v286) = (v246, 0u32, v281);
									'l78: loop {
										v287 = v250.wrapping_add(8u64);
										v291 = (((base_on(&v284, (v287.wrapping_add(((2u32.wrapping_mul(v285) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v292 = (v291 as u32);
										v294 = (((base_on(&v284, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v301 = if any(&v284) { ((v292 == ((((v294.wrapping_shr(((4u32.wrapping_mul(v285) as u64)) as u32) as u32)) & 15u32)))) } else { v286 };
										v302 = bic_r(v284, v248);
										v303 = any(&v302);
										if v303 {
											v318 = v285.wrapping_add(1u32);
											if v303 {
												'b97: {
													v321 = (v318 < v56);
													if v321 {
														v324 = if any(&v302) { v301 } else { v321 };
														v327 = v324;
														break 'b97;
													} else {
														v327 = v321;
														break 'b97;
													}
												}
												if v327 {
													(v284, v285, v286) = (v302, v318, v301);
													continue 'l78;
												} else {
													v305 = v301;
													break 'b69;
												}
											} else {
												v305 = v301;
												break 'b69;
											}
										} else {
											v305 = v301;
											break 'b69;
										}
									}
								} else {
									v305 = v281;
									break 'b69;
								}
							} else {
								v305 = v281;
								break 'b69;
							}
						}
						'b75: {
							v306 = bic_r(v246, v248);
							if ((!v305)) {
								(v334, v335) = (v248, v249);
								break 'b75;
							} else {
								v332 = any(&v306);
								if v332 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											ib79cdea04cfd49e4(cx, fp.wrapping_add(6144), v306, a0, v250);
											break 'b87;
										} else {
											v346 = (v250 as i64);
											v350 = (v346.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v351 = a0.wrapping_add(340u64);
											v352 = v350.wrapping_add(40u32);
											v355 = (((v352 & ((!3u32)))) as i64);
											v358 = (((v49.wrapping_add(((v352 as u64))) as u64)) as *const i32).read_unaligned();
											(((v351 as u64)) as *mut u32).write_unaligned(((v355.wrapping_add((((v358 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v366 = a0.wrapping_add(332u64);
											v370 = (((v49.wrapping_add(((v352.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v366 as u64)) as *mut u32).write_unaligned(v370);
											break 'b87;
										}
									}
									v373 = a0.wrapping_add(328u64);
									v374 = (((v373 as u64)) as *const u32).read_unaligned();
									v375 = a0.wrapping_add(332u64);
									v376 = (((v375 as u64)) as *const u32).read_unaligned();
									v377 = (((v375 as u64)) as *const u32).read_unaligned();
									(v379, v380, v381) = (v306, splat(v374 as u32), splat(v376 as u32));
									'l92: loop {
										'b100: {
											v382 = any(&v379);
											if v382 {
												v387 = clt_r(v380, v381);
												v388 = and_r(v379, v387);
												v389 = any(&v388);
												if v389 {
													v394 = add_r(v380, R([{ let r = 0usize; vshlq_u32(sub_r(v381, v380).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
													v396 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v398 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v400 = add_r(splat(v398 as u32), mul_r(splat(4u32 as u32), v394));
													v403 = ld_u32((0u64.wrapping_add((v396 as u64))) as *const u8, ix_on(v388, v400), 1);
													v404 = (((v50 as u64)) as *const u32).read_unaligned();
													v405 = i97edfed9e4ded1ff(cx, fp.wrapping_add(6144), v388, a1, v403, v404);
													v407 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v409 = lt64s(v405, splat64(v407 as u64));
													v410 = and_r(v388, v409);
													v411 = bic_r(v388, v409);
													v413 = bsl_r(v410, add_r(v394, splat(1u32 as u32)), v380);
													v414 = bsl_r(v411, v394, v381);
													v415 = bic_r(v388, v248);
													(v379, v380, v381) = (v415, v413, v414);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v373 as u64)) as *mut u32).write_unaligned((words1(v380)[last(&v306)] as u32));
										(v418, v419, v420) = (v306, v380, splat(v377 as u32));
										'l103: loop {
											'b108: {
												v421 = any(&v418);
												if v421 {
													v428 = clt_r(v419, v420);
													v429 = and_r(v418, v428);
													v430 = any(&v429);
													if v430 {
														v435 = add_r(v419, R([{ let r = 0usize; vshlq_u32(sub_r(v420, v419).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
														v437 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v439 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v441 = add_r(splat(v439 as u32), mul_r(splat(4u32 as u32), v435));
														v444 = ld_u32((0u64.wrapping_add((v437 as u64))) as *const u8, ix_on(v429, v441), 1);
														v445 = (((v50 as u64)) as *const u32).read_unaligned();
														v446 = i97edfed9e4ded1ff(cx, fp.wrapping_add(6144), v429, a1, v444, v445);
														v448 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v450 = ge64s(splat64(v448 as u64), v446);
														v451 = and_r(v429, v450);
														v452 = bic_r(v429, v450);
														v454 = bsl_r(v451, add_r(v435, splat(1u32 as u32)), v419);
														v455 = bsl_r(v452, v435, v420);
														v456 = bic_r(v429, v248);
														(v418, v419, v420) = (v456, v454, v455);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v375 as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v306)] as u32));
											v424 = if any(&v306) { true } else { v249 };
											v425 = orr_r(v248, v306);
											(v334, v335) = (v425, v424);
											break 'b75;
										}
									}
								} else {
									(v334, v335) = (v248, v249);
									break 'b75;
								}
							}
						}
						v336 = bic_r(v246, v334);
						v337 = any(&v336);
						if v337 {
							v459 = v247.wrapping_add(1u32);
							if v337 {
								if ((v459 < v243)) {
									(v246, v247, v248, v249) = (v336, v459, v334, v335);
									continue 'l42;
								} else {
									(v255, v256) = (v334, v335);
									break 'b43;
								}
							} else {
								(v255, v256) = (v334, v335);
								break 'b43;
							}
						} else {
							(v255, v256) = (v334, v335);
							break 'b43;
						}
					}
				} else {
					(v255, v256) = (v16, v38);
					break 'b43;
				}
			}
			v257 = bic_r(v10, v255);
			v258 = if any(&v257) { false } else { v256 };
			v59 = v258;
			break 'b3;
		}
	}
	return v59;
}

/// `wave_head_groups_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i828b36405cb10e6c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82a11ea577231726(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83043dc7b5b1af72(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832902b66c3615ac(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ifbae942d9131d72e(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8343a3a16a59e003(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<1>;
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
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v30);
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
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v53);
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
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v76);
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
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v99);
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
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v122);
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
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v145);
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
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v168);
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
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i3da52405010071fc(cx, fp.wrapping_add(10240), v10, a0, v191);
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

/// `rg_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8353da14661a1a91(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v28: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v62 = fla((fp as u64).wrapping_add(0), 4);
		v63 = (fp as u64).wrapping_add(0);
		v64 = a2.wrapping_sub(v63);
		v65 = add64(v62, splat64(v64 as u64));
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v69 = add64(v66, splat64(a3.wrapping_sub(v67) as u64));
		v70 = fla((fp as u64).wrapping_add(0), 4);
		v71 = (fp as u64).wrapping_add(0);
		v73 = add64(v70, splat64(a4.wrapping_sub(v71) as u64));
		v17 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v19 = R([{ let r = 0usize; vshlq_u32(and_r(v17, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, 0u32, a1);
			'l3: loop {
				'b9: {
					v33 = any(&v30);
					if v33 {
						v41 = clt_r(splat(v31 as u32), v19);
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v49 = lda_u32(add64(a0, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v42);
							v54 = bsl_r(v42, add_r(v32, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v49)))), v32);
							v55 = bic_r(v42, v22);
							v56 = any(&v55);
							if v56 {
								v59 = v31.wrapping_add(1u32);
								(v30, v31, v32) = (v55, v59, v54);
								continue 'l3;
							} else {
								v35 = v54;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				{ let v = v35; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v23, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v37 = i003d5939660f7011(cx, fp.wrapping_add(2560), v23, a0, a1, v35, a3, a4);
				v38 = bsl_r(v23, v37, splat(if false { u32::MAX } else { 0 }));
				v28 = v38;
				break 'b4;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v28;
}

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i836b3bacda05bdf1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3)));
		v28 = add_r(a2, splat(v27 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v0, v28), 1);
		v33 = ceq_r(v31, splat(1u32 as u32));
		v34 = and_r(v0, v33);
		v35 = any(&v34);
		if v35 {
			v37 = iaecd4f1e9fcbc110(cx, fp.wrapping_add(11264), v34, a0, a1, a3);
			v38 = ia32723673b74cac6(cx, fp.wrapping_add(11264), v34, a0, v18, v20, v22, v24, v37);
			(v41, v42) = (v34, v38);
			break 'b3;
		} else {
			(v41, v42) = (v5, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b6: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			v46 = ib89a9cfaa4d50177(cx, fp.wrapping_add(11264), v43, a0, a1, v28);
			v47 = bsl_w(v43, v46, v42);
			v50 = v47;
			break 'b6;
		} else {
			v50 = v42;
			break 'b6;
		}
	}
	return v50;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ccdd3d97c1380c(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie1860f8872b51fa6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d111610f8f85d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v5 = ie054838f5599d5bb(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			i522ea891fb5239d6(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 7] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = id628ea2ccc2321ae(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `runs_net`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d2d52038cc554c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v1);
			v19 = i5b64bcb3e21158fa(cx, fp.wrapping_add(1024), v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i9d58adb07bc721ab(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

