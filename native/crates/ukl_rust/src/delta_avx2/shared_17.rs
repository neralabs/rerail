//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a42ed054beb3ba3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v119: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(38400);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(21504), v7, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v123 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v124 = i3da52405010071fc(cx, fp.wrapping_add(21504), v7, v52, v123);
			v126 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v127 = i3da52405010071fc(cx, fp.wrapping_add(21504), v7, v52, v126);
			v129 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v130 = i3da52405010071fc(cx, fp.wrapping_add(21504), v7, v52, v129);
			if8b48c7d5183a33c(cx, fp.wrapping_add(21504), v7, v52, v70, true, v124, v127, v130, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a73aed2dbb3a471(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v12: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v15 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v1, a2), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a2, splat(4u32 as u32));
			v25 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = idb9ffd0645e97425(cx, fp.wrapping_add(10240), v18, a0, a1, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v8 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a2, splat(8u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a2, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `atoms_append`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a8c9d8e0717ed7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v89: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: i32;
	let mut v77: i32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v84: u64;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: bool;
	let mut v133: bool;
	let mut v136: bool;
	let mut v91: u32;
	let mut v92: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v98: i32;
	let mut v101: i32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u32;
	let mut v113: i32;
	let mut v116: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v152: u32;
	let mut v142: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v150: bool;
	let mut v153: bool;
	let mut v157: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: bool;
	let mut v173: bool;
	'b3: {
		v3 = k;
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = v23.wrapping_add(((v25.wrapping_add(32u32) as u64)));
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v34 = v23.wrapping_add(((v25.wrapping_add(40u32) as u64)));
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v39 = (((v23.wrapping_add(((v25.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = i4b8d9100c388a772(cx, fp.wrapping_add(5120), v3, a1);
		v43 = v23.wrapping_add(((v25.wrapping_add(56u32) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v48 = (((v23.wrapping_add(((v25.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v31 >= v48)) {
			v89 = 4294967295u32;
			break 'b3;
		} else {
			v52 = v35.wrapping_add(v40);
			v56 = (((v23.wrapping_add(((v25.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 > v56)) {
				v89 = 4294967295u32;
				break 'b3;
			} else {
				if ((v44 >= v39.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32))) {
					v89 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v69 = (((v23.wrapping_add(((v25.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
						v70 = v69.wrapping_add(v31);
						v71 = v25.wrapping_add(88u32);
						v74 = (((v71 & ((!0u32)))) as i32);
						v77 = (((v23.wrapping_add(((v71 as u64))) as u64)) as *const i32).read_unaligned();
						v81 = ((v74.wrapping_add(v77.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v35);
						v82 = (fp as u64).wrapping_add(3328);
						(((v82 as u64)) as *mut u32).write_unaligned(v27);
						v84 = (fp as u64).wrapping_add(3584);
						v85 = i3f52fae7f0d97a1d(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
						v86 = (words1(v85)[first(&v3) & 7] as u32);
						v87 = (v86 != 0u32);
						if v87 {
							v133 = (v86 != 4294967295u32);
							v136 = v133;
							break 'b10;
						} else {
							v136 = v87;
							break 'b10;
						}
					}
					'b14: {
						if v136 {
							(v91, v92) = (v86, v81);
							'l13: loop {
								'b18: {
									if ((0u32 < v91)) {
										(v140, v141) = (v92, 0u32);
										'l17: loop {
											v142 = v140.wrapping_add(1u32);
											v144 = v23.wrapping_add(((v140 as u64)));
											v145 = (((v84 as u64)) as *const u32).read_unaligned();
											(((v144 as u64)) as *mut u8).write_unaligned(((v145.wrapping_shr(8u32.wrapping_mul(v141) as u32) as u8)));
											v150 = any(&v3);
											if v150 {
												v157 = v141.wrapping_add(1u32);
												if v150 {
													if ((v157 < v91)) {
														(v140, v141) = (v142, v157);
														continue 'l17;
													} else {
														v152 = v142;
														break 'b18;
													}
												} else {
													v152 = v142;
													break 'b18;
												}
											} else {
												v152 = v142;
												break 'b18;
											}
										}
									} else {
										v152 = v92;
										break 'b18;
									}
								}
								v153 = any(&v3);
								if v153 {
									'b29: {
										v165 = i3f52fae7f0d97a1d(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
										v166 = (words1(v165)[first(&v3) & 7] as u32);
										v167 = (v166 != 0u32);
										if v167 {
											v170 = (v166 != 4294967295u32);
											v173 = v170;
											break 'b29;
										} else {
											v173 = v167;
											break 'b29;
										}
									}
									if v173 {
										(v91, v92) = (v166, v152);
										continue 'l13;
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
					}
					v95 = v25.wrapping_add(64u32);
					v96 = (!7u32);
					v98 = (((v95 & v96)) as i32);
					v101 = (((v23.wrapping_add(((v95 as u64))) as u64)) as *const i32).read_unaligned();
					v104 = (v98.wrapping_add(v101.wrapping_mul((8i64 as i32))) as u32);
					v105 = 8u32.wrapping_mul(v31);
					v108 = v23.wrapping_add(((v104.wrapping_add(v105) as u64)));
					v109 = (v52 as u64);
					(((v108 as u64)) as *mut u64).write_unaligned(v109);
					v111 = v25.wrapping_add(72u32);
					v113 = (((v111 & v96)) as i32);
					v116 = (((v23.wrapping_add(((v111 as u64))) as u64)) as *const i32).read_unaligned();
					(((v23.wrapping_add((((((v113.wrapping_add(v116.wrapping_mul((8i64 as i32))) as u32)).wrapping_add(v105)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
					(((v43 as u64)) as *mut u64).write_unaligned(((v44.wrapping_add(1u32) as u64)));
					i4365d63a99ed169a(cx, fp.wrapping_add(5120), v3, a0, v70, a2);
					(((v34 as u64)) as *mut u64).write_unaligned(v109);
					(((v30 as u64)) as *mut u64).write_unaligned(((v31.wrapping_add(1u32) as u64)));
					v89 = v70;
					break 'b3;
				}
			}
		}
	}
	return v89;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a8df730d8cbaf24(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = id54fa0aab13113c0(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = id54fa0aab13113c0(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac2702be93355fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i4365d63a99ed169a(cx, fp.wrapping_add(3072), v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac720949f6f5758(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v64: R<1>;
	let mut v79: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v87: R<1>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i0f5f79440767c67c(cx, fp.wrapping_add(5120), v3, a0, a1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(5u32 as u32), 0u64);
			v34 = add_r(splat(v30 as u32), (lo::<1, 2>(v31)));
			v35 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(3u32 as u32), 0u64);
			v38 = add_r(v34, (lo::<1, 2>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R([{ let r = 0usize; vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1)) }]);
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v55, v17, 0u32, v60, splat(1u32 as u32), 0u64);
							v71 = clt_r((lo::<1, 2>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v50, v17, 0u32, v44, splat(1u32 as u32), 0u64);
						v83 = bsl_r(v50, ceq_r((lo::<1, 2>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `enc_field_bits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af9173d7605c79a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v2 = k;
		v8 = mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
		v10 = ge64(a0, add64(v8, splat64(64u64 as u64)));
		v15 = orr_r(v10, ge64(v8, add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])))));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			v21 = ge64(a0, v8);
			v22 = bic_r(v17, v21);
			v26 = shlv64(a2, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(a0, v8))), R([vdupq_n_u32(0); 1]))), splat(63)));
			v32 = bsl_w(v17, bsl_w(v22, shrv64(a2, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v8, a0))), R([vdupq_n_u32(0); 1]))), splat(63))), v26), splat64(0u64 as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `po_key_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b2db4800fbce8f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b64381752ec3ccf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v8 = lda_u64(a0, v2);
	v10 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	v11 = add_r(v10, splat(64u32 as u32));
	v14 = and_r(v11, splat(((!7u32)) as u32));
	v15 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v15, cat_w(v11, R([vdupq_n_u32(0); 1]))), v2);
	v21 = add_r(v14, mul_r(v18, splat((8i64 as i32) as u32)));
	v26 = lda_u32_o(add64(v8, cat_w(add_r(v21, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
	return v26;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6bd7693e6af70d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words1(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b76f43434804bc3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = ifbc35744496247e8(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = i8f09c859031d3867(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v29);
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
			v21 = ib4d26f8912a8c38a(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b9052fb4fb4260d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = id09516735a995677(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i397c3a4202f9063d(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b93ec9c6b471fe6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v200: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v158: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v258: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v270: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v234: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v591: R<2>;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<2>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v272: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v450: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v306: bool;
	let mut v472: bool;
	let mut v451: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v638: bool;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v308: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v640: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v327: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v641: R<1>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v689: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v501: R<1>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v667: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v691: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v533: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v425: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v535: R<2>;
	let mut v708: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v400: bool;
	let mut v581: R<1>;
	let mut v726: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v710: R<1>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v742: R<1>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v422: R<1>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(({ let w0 = l64(v91); let w1 = l64(v92); let mut _o = [0u64; 8]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(({ let w0 = l64(v95); let w1 = l64(v92); let mut _o = [0u64; 8]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i9b73e22b2d21b427(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v152 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v117, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92), v45, v149, a6);
								v154 = bsl_w(v117, orr_r(v108, v152), v108);
								v155 = bic_r(v117, v79);
								v156 = any(&v155);
								if v156 {
									v158 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v155, v158, v154);
									continue 'l6;
								} else {
									v111 = v154;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v162 = ceq_r(v41, splat(2u32 as u32));
				v163 = and_r(v87, v162);
				v164 = any(&v163);
				if v164 {
					v170 = ceq_r(a4, splat(0u32 as u32));
					v171 = bic_r(v163, v170);
					v172 = bsl_r(v171, v53, v45);
					v174 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v175 = cat_w(v172, R([vdupq_n_u32(0); 1]));
					v177 = lo::<1, 2>(({ let w0 = l64(v174); let w1 = l64(v175); let mut _o = [0u64; 8]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
					v178 = add64(v174, splat64(63u64 as u64));
					v180 = add64(({ let w0 = l64(v178); let w1 = l64(v175); let mut _o = [0u64; 8]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
					v183 = lt64(v180, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v184 = bic_r(v163, v183);
					v186 = bsl_r(v184, v57, (lo::<1, 2>(v180)));
					(v195, v196, v197) = (v163, v177, v85);
					'l17: loop {
						'b28: {
							v198 = any(&v195);
							if v198 {
								v206 = clt_r(v196, v186);
								v207 = and_r(v195, v206);
								v208 = any(&v207);
								if v208 {
									'b38: {
										v211 = i51e4d29080c73bad(cx, fp.wrapping_add(20480), v207, a0, a3, v196);
										v212 = and_r(v207, v170);
										v213 = bic_r(v207, v170);
										v214 = any(&v212);
										if v214 {
											v217 = i9b73e22b2d21b427(cx, fp.wrapping_add(20480), v212, a0, a3, v211);
											v218 = v217;
											v220 = sub64(v218, v61);
											v223 = v220;
											break 'b38;
										} else {
											v223 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v225 = bsl_w(v213, cat_w(v211, R([vdupq_n_u32(0); 1])), v223);
									v228 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v207, mul64(cat_w(v196, R([vdupq_n_u32(0); 1])), v175), v172, v225, a6);
									v230 = bsl_w(v207, orr_r(v197, v228), v197);
									v231 = bic_r(v207, v84);
									v232 = any(&v231);
									if v232 {
										v234 = add_r(v196, splat(1u32 as u32));
										(v195, v196, v197) = (v231, v234, v230);
										continue 'l17;
									} else {
										v200 = v230;
										break 'b28;
									}
								} else {
									v200 = v197;
									break 'b28;
								}
							} else {
								v200 = v197;
								break 'b28;
							}
						}
						v201 = bic_r(v163, v84);
						v202 = bsl_w(v201, v200, v86);
						v203 = orr_r(v84, v201);
						(v189, v190, v191) = (v203, v200, v202);
						break 'b18;
					}
				} else {
					(v189, v190, v191) = (v84, v85, v86);
					break 'b18;
				}
			}
			v192 = bic_r(v87, v189);
			v193 = any(&v192);
			if v193 {
				'b37: {
					v238 = ceq_r(v41, splat(4u32 as u32));
					v239 = and_r(v192, v238);
					v240 = any(&v239);
					if v240 {
						'b40: {
							v244 = lda_u64(add64(a0, splat64(248u64 as u64)), v239);
							v246 = ceq_r(a4, splat(0u32 as u32));
							v247 = and_r(v239, v246);
							v248 = any(&v247);
							if v248 {
								v258 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v267, v268, v269) = (v247, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v270 = any(&v267);
										if v270 {
											v276 = cgt_r(sub_r(v268, v269), splat(1u32 as u32));
											v277 = and_r(v267, v276);
											v278 = any(&v277);
											if v278 {
												v282 = R([{ let r = 0usize; vshlq_u32(add_r(v269, v268).0[r], vdupq_n_s32(-1)) }]);
												v284 = lda_u32(add64(a3, splat64(24u64 as u64)), v277);
												v286 = lda_u32(add64(a3, splat64(28u64 as u64)), v277);
												v292 = lda_u64(add64(v244, cat_w(add_r(add_r(v284, mul_r(v282, v286)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v277);
												v294 = ge64(v258, v292);
												v295 = and_r(v277, v294);
												v296 = bic_r(v277, v294);
												v297 = bsl_r(v295, v282, v269);
												v298 = bsl_r(v296, v282, v268);
												v299 = bic_r(v277, v189);
												(v267, v268, v269) = (v299, v298, v297);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v272 = bic_r(v247, v189);
									(v302, v303, v304, v305) = (v272, v269, v24, v190);
									'l59: loop {
										'b76: {
											v306 = any(&v302);
											if v306 {
												v313 = clt_r(v303, v57);
												v314 = and_r(v302, v313);
												v315 = any(&v314);
												if v315 {
													'b96: {
														v319 = lda_u32(add64(a3, splat64(24u64 as u64)), v314);
														v321 = lda_u32(add64(a3, splat64(28u64 as u64)), v314);
														v323 = add_r(v319, mul_r(v303, v321));
														v327 = lda_u64(add64(v244, cat_w(add_r(v323, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v314);
														v330 = ge64(v327, add64(v258, splat64(64u64 as u64)));
														v331 = and_r(v314, v330);
														v332 = orr_r(v304, v331);
														v333 = bic_r(v314, v332);
														v334 = bic_r(v333, v189);
														v335 = any(&v334);
														if v335 {
															v340 = lda_u64(add64(v244, cat_w(v323, R([vdupq_n_u32(0); 1]))), v334);
															v344 = lda_u64(add64(v244, cat_w(add_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v334);
															v345 = v344;
															v346 = v340;
															v347 = sub64(v345, v346);
															v348 = { let w0 = l64(v347); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v350 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v348)));
															v351 = mul_r(v303, splat(128u32 as u32));
															v352 = sub_r(v49, v351);
															v354 = clt_r(splat(128u32 as u32), v352);
															v355 = bic_r(v334, v354);
															v356 = bsl_r(v355, v352, splat(128u32 as u32));
															v358 = ceq_r(v350, splat(0u32 as u32));
															v359 = and_r(v334, v358);
															v360 = bic_r(v334, v332);
															v361 = bic_r(v360, v359);
															v362 = bic_r(v361, v189);
															v363 = any(&v362);
															if v363 {
																'b108: {
																	v369 = ge64(v327, v258);
																	v370 = bic_r(v362, v369);
																	v371 = any(&v370);
																	if v371 {
																		v374 = sub64(v258, v327);
																		v375 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																		v378 = bsl_r(v370, (lo::<1, 2>(({ let w0 = l64(v374); let w1 = l64(v375); let mut _o = [0u64; 8]; let mut _m = bits(&v370); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(0u32 as u32));
																		v381 = v378;
																		break 'b108;
																	} else {
																		v381 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v382 = add64(v258, splat64(63u64 as u64));
																v383 = sub64(v382, v327);
																v384 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																v387 = add_r((lo::<1, 2>(({ let w0 = l64(v383); let w1 = l64(v384); let mut _o = [0u64; 8]; let mut _m = bits(&v362); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
																v389 = clt_r(v356, v387);
																v390 = bic_r(v362, v389);
																v391 = bsl_r(v390, v387, v356);
																v393 = lt64(v382, v327);
																v394 = and_r(v362, v393);
																v395 = bsl_r(v394, splat(0u32 as u32), v391);
																(v397, v398, v399) = (v362, v381, v305);
																'l114: loop {
																	v400 = any(&v397);
																	if v400 {
																		v403 = clt_r(v398, v395);
																		v404 = and_r(v397, v403);
																		v405 = any(&v404);
																		if v405 {
																			v409 = i9b73e22b2d21b427(cx, fp.wrapping_add(20480), v404, a0, a3, add_r(v351, v398));
																			v411 = sub64(v409, v346);
																			v415 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v404, add64(v327, mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), v384)), v350, v411, a6);
																			v417 = bsl_w(v404, orr_r(v399, v415), v399);
																			v418 = bic_r(v404, v189);
																			v419 = any(&v418);
																			if v419 {
																				v422 = add_r(v398, splat(1u32 as u32));
																				(v397, v398, v399) = (v418, v422, v417);
																				continue 'l114;
																			} else {
																				v366 = v417;
																				break 'b96;
																			}
																		} else {
																			v366 = v399;
																			break 'b96;
																		}
																	} else {
																		v366 = v399;
																		break 'b96;
																	}
																}
															} else {
																v366 = v305;
																break 'b96;
															}
														} else {
															v366 = v305;
															break 'b96;
														}
													}
													if v335 {
														v425 = add_r(v303, splat(1u32 as u32));
														(v302, v303, v304, v305) = (v334, v425, v332, v366);
														continue 'l59;
													} else {
														v308 = v366;
														break 'b76;
													}
												} else {
													v308 = v305;
													break 'b76;
												}
											} else {
												v308 = v305;
												break 'b76;
											}
										}
										v309 = bsl_w(v272, v308, v191);
										v310 = orr_r(v189, v272);
										(v261, v262, v263) = (v310, v308, v309);
										break 'b40;
									}
								}
							} else {
								(v261, v262, v263) = (v189, v190, v191);
								break 'b40;
							}
						}
						v264 = bic_r(v239, v261);
						v265 = any(&v264);
						if v265 {
							'b61: {
								v429 = cgt_r(v45, splat(0u32 as u32));
								v430 = and_r(v264, v429);
								v431 = any(&v430);
								if v431 {
									v435 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v436 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v438 = lo::<1, 2>(({ let w0 = l64(v435); let w1 = l64(v436); let mut _o = [0u64; 8]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v439 = add64(v435, splat64(63u64 as u64));
									v441 = add64(({ let w0 = l64(v439); let w1 = l64(v436); let mut _o = [0u64; 8]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v444 = lt64(v441, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v445 = bic_r(v430, v444);
									v447 = bsl_r(v445, v57, (lo::<1, 2>(v441)));
									(v469, v470, v471) = (v430, v438, v262);
									'l60: loop {
										v472 = any(&v469);
										if v472 {
											v475 = clt_r(v470, v447);
											v476 = and_r(v469, v475);
											v477 = any(&v476);
											if v477 {
												v481 = mul64(cat_w(v470, R([vdupq_n_u32(0); 1])), v436);
												v483 = lda_u32(add64(a3, splat64(24u64 as u64)), v476);
												v485 = lda_u32(add64(a3, splat64(28u64 as u64)), v476);
												v490 = lda_u64(add64(v244, cat_w(add_r(v483, mul_r(v470, v485)), R([vdupq_n_u32(0); 1]))), v476);
												v491 = v490;
												v494 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v476, v481, v45, sub64(v491, v61), a6);
												v496 = bsl_w(v476, orr_r(v471, v494), v471);
												v497 = bic_r(v476, v261);
												v498 = any(&v497);
												if v498 {
													v501 = add_r(v470, splat(1u32 as u32));
													(v469, v470, v471) = (v497, v501, v496);
													continue 'l60;
												} else {
													v450 = v496;
													break 'b61;
												}
											} else {
												v450 = v471;
												break 'b61;
											}
										} else {
											v450 = v471;
											break 'b61;
										}
									}
								} else {
									v450 = v262;
									break 'b61;
								}
							}
							v451 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v457 = mul64(add64(shr64(add64(mul64(v451, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v459 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v462 = ge64(v457, add64(v459, splat64(64u64 as u64)));
							v463 = and_r(v264, v462);
							v464 = bsl_w(v463, v450, v263);
							v465 = orr_r(v261, v463);
							v466 = bic_r(v264, v465);
							v467 = any(&v466);
							if v467 {
								'b89: {
									v505 = lt64(v457, v459);
									v506 = and_r(v466, v505);
									v507 = bic_r(v466, v505);
									v508 = any(&v506);
									if v508 {
										v511 = sub64(v459, v457);
										v512 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v514 = lo::<1, 2>(({ let w0 = l64(v511); let w1 = l64(v512); let mut _o = [0u64; 8]; let mut _m = bits(&v506); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
										v517 = v514;
										break 'b89;
									} else {
										v517 = splat(v28 as u32);
										break 'b89;
									}
								}
								v518 = bsl_r(v507, splat(0u32 as u32), v517);
								v520 = sub64(add64(v459, splat64(63u64 as u64)), v457);
								v521 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v524 = add_r((lo::<1, 2>(({ let w0 = l64(v520); let w1 = l64(v521); let mut _o = [0u64; 8]; let mut _m = bits(&v466); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
								v526 = clt_r(v57, v524);
								v527 = bic_r(v466, v526);
								v528 = bsl_r(v527, v524, v57);
								(v530, v531, v532) = (v466, v518, v450);
								'l97: loop {
									'b111: {
										v533 = any(&v530);
										if v533 {
											v540 = clt_r(v531, v528);
											v541 = and_r(v530, v540);
											v542 = any(&v541);
											if v542 {
												v546 = lda_u32(add64(a3, splat64(24u64 as u64)), v541);
												v548 = lda_u32(add64(a3, splat64(28u64 as u64)), v541);
												v550 = add_r(v546, mul_r(v531, v548));
												v554 = lda_u64(add64(v244, cat_w(add_r(v550, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v555 = v554;
												v558 = lda_u64(add64(v244, cat_w(v550, R([vdupq_n_u32(0); 1]))), v541);
												v560 = sub64(v555, v558);
												v561 = { let w0 = l64(v560); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v563 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v561)));
												v567 = lda_u64(add64(v244, cat_w(add_r(v550, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v568 = shl64(v567, (7u64 as u32) % 64);
												v570 = orr_r(v568, cat_w(v563, R([vdupq_n_u32(0); 1])));
												v574 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v541, add64(v457, mul64(cat_w(v531, R([vdupq_n_u32(0); 1])), v521)), v53, v570, a6);
												v576 = bsl_w(v541, orr_r(v532, v574), v532);
												v577 = bic_r(v541, v465);
												v578 = any(&v577);
												if v578 {
													v581 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v577, v581, v576);
													continue 'l97;
												} else {
													v535 = v576;
													break 'b111;
												}
											} else {
												v535 = v532;
												break 'b111;
											}
										} else {
											v535 = v532;
											break 'b111;
										}
									}
									v536 = bsl_w(v466, v535, v464);
									v537 = orr_r(v465, v466);
									(v251, v252, v253) = (v537, v535, v536);
									break 'b37;
								}
							} else {
								(v251, v252, v253) = (v465, v450, v464);
								break 'b37;
							}
						} else {
							(v251, v252, v253) = (v261, v262, v263);
							break 'b37;
						}
					} else {
						(v251, v252, v253) = (v189, v190, v191);
						break 'b37;
					}
				}
				v254 = bic_r(v192, v251);
				v255 = any(&v254);
				if v255 {
					'b58: {
						v585 = ceq_r(v41, splat(5u32 as u32));
						v586 = and_r(v254, v585);
						v587 = any(&v586);
						if v587 {
							'b63: {
								v591 = lda_u64(add64(a0, splat64(248u64 as u64)), v586);
								v593 = lda_u32(add64(a0, splat64(304u64 as u64)), v586);
								v595 = add64(v591, cat_w(v593, R([vdupq_n_u32(0); 1])));
								v596 = mul_r(splat(8u32 as u32), a5);
								v598 = lda_u32(add64(a0, splat64(312u64 as u64)), v586);
								v601 = add64(v595, cat_w(mul_r(v596, v598), R([vdupq_n_u32(0); 1])));
								v603 = ceq_r(a4, splat(1u32 as u32));
								v604 = and_r(v586, v603);
								v605 = any(&v604);
								if v605 {
									v614 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v615 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v617 = lo::<1, 2>(({ let w0 = l64(v614); let w1 = l64(v615); let mut _o = [0u64; 8]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v618 = add64(v614, splat64(63u64 as u64));
									v620 = add64(({ let w0 = l64(v618); let w1 = l64(v615); let mut _o = [0u64; 8]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v623 = lt64(v620, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v624 = bic_r(v604, v623);
									v626 = bsl_r(v624, v57, (lo::<1, 2>(v620)));
									(v635, v636, v637) = (v604, v617, v252);
									'l62: loop {
										'b83: {
											v638 = any(&v635);
											if v638 {
												v646 = clt_r(v636, v626);
												v647 = and_r(v635, v646);
												v648 = any(&v647);
												if v648 {
													v652 = mul64(cat_w(v636, R([vdupq_n_u32(0); 1])), v615);
													v656 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v636), R([vdupq_n_u32(0); 1]))), v647);
													v657 = v656;
													v660 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v647, v652, v45, sub64(v657, v61), a6);
													v662 = bsl_w(v647, orr_r(v637, v660), v637);
													v663 = bic_r(v647, v251);
													v664 = any(&v663);
													if v664 {
														v667 = add_r(v636, splat(1u32 as u32));
														(v635, v636, v637) = (v663, v667, v662);
														continue 'l62;
													} else {
														v640 = v662;
														break 'b83;
													}
												} else {
													v640 = v637;
													break 'b83;
												}
											} else {
												v640 = v637;
												break 'b83;
											}
										}
										v641 = bic_r(v604, v251);
										v642 = bsl_w(v641, v640, v253);
										v643 = orr_r(v251, v641);
										(v629, v630, v631) = (v643, v640, v642);
										break 'b63;
									}
								} else {
									(v629, v630, v631) = (v251, v252, v253);
									break 'b63;
								}
							}
							v632 = bic_r(v586, v629);
							v633 = any(&v632);
							if v633 {
								v671 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v672 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v674 = lo::<1, 2>(({ let w0 = l64(v671); let w1 = l64(v672); let mut _o = [0u64; 8]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
								v675 = add64(v671, splat64(63u64 as u64));
								v677 = add64(({ let w0 = l64(v675); let w1 = l64(v672); let mut _o = [0u64; 8]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
								v680 = lt64(v677, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v681 = bic_r(v632, v680);
								v683 = bsl_r(v681, v49, (lo::<1, 2>(v677)));
								(v686, v687, v688) = (v632, v674, v630);
								'l84: loop {
									'b100: {
										v689 = any(&v686);
										if v689 {
											v696 = clt_r(v687, v683);
											v697 = and_r(v686, v696);
											v698 = any(&v697);
											if v698 {
												v701 = i9b73e22b2d21b427(cx, fp.wrapping_add(20480), v697, a0, a3, v687);
												v702 = v701;
												(v705, v706, v707) = (v697, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v708 = any(&v705);
														if v708 {
															v720 = clt_r(v706, v707);
															v721 = and_r(v705, v720);
															v722 = any(&v721);
															if v722 {
																v726 = R([{ let r = 0usize; vshlq_u32(add_r(v706, v707).0[r], vdupq_n_s32(-1)) }]);
																v730 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v726), R([vdupq_n_u32(0); 1]))), v721);
																v733 = lt64s(v730, v702);
																v734 = and_r(v721, v733);
																v735 = bic_r(v721, v733);
																v737 = bsl_r(v734, add_r(v726, splat(1u32 as u32)), v706);
																v738 = bsl_r(v735, v726, v707);
																v739 = bic_r(v721, v629);
																(v705, v706, v707) = (v739, v737, v738);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v710 = bic_r(v697, v629);
													v712 = mul64(cat_w(v687, R([vdupq_n_u32(0); 1])), v672);
													v714 = i3af9173d7605c79a(cx, fp.wrapping_add(20480), v710, v712, v53, cat_w(v706, R([vdupq_n_u32(0); 1])), a6);
													v716 = bsl_w(v710, orr_r(v688, v714), v688);
													v717 = any(&v710);
													if v717 {
														v742 = add_r(v687, splat(1u32 as u32));
														(v686, v687, v688) = (v710, v742, v716);
														continue 'l84;
													} else {
														v691 = v716;
														break 'b100;
													}
												}
											} else {
												v691 = v688;
												break 'b100;
											}
										} else {
											v691 = v688;
											break 'b100;
										}
									}
									v692 = bsl_w(v632, v691, v631);
									v693 = orr_r(v629, v632);
									(v608, v609) = (v693, v692);
									break 'b58;
								}
							} else {
								(v608, v609) = (v629, v631);
								break 'b58;
							}
						} else {
							(v608, v609) = (v251, v253);
							break 'b58;
						}
					}
					v610 = bic_r(v254, v608);
					v611 = bsl_w(v610, splat64(0u64 as u64), v609);
					v167 = v611;
					break 'b13;
				} else {
					v167 = v253;
					break 'b13;
				}
			} else {
				v167 = v191;
				break 'b13;
			}
		} else {
			v167 = v86;
			break 'b13;
		}
	}
	return v167;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ba24d8e62929a27(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v54: u32;
	let mut v52: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i1a24eaf414c40895(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v3, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v3, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v52 = 2u32.wrapping_mul(v41).wrapping_mul(v43);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ba366def723dcf5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i55597ab92e11996d(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v9 = ie543bf1af46dedd3(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `po_group_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3be6c881774b2793(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v28: R<2>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v246: u64;
	let mut v51: R<2>;
	let mut v247: u64;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v244: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v136: R<2>;
	let mut v248: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v199: R<2>;
	let mut v249: u64;
	let mut v201: R<2>;
	let mut v250: u64;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i328ce8402443cf09(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v17 = ic20bf30ec41754f8(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(11264), 4);
								v246 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(11520), 4);
								v247 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(11776), 4);
								{ let p = ((fp as u64).wrapping_add(11776)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v45.0[r], v.0[r], o)); } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = ibd42cc8bc9026950(cx, fp.wrapping_add(14848), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = ic20bf30ec41754f8(cx, fp.wrapping_add(14848), v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = i5e2c9ff0a65eb04e(cx, fp.wrapping_add(14848), v82, a0, a1, splat(v31 as u32), v246, v247);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = ic1da5be53c75b76a(cx, fp.wrapping_add(14848), v94, a0, a1, splat(v31 as u32), v25, v53);
									v98 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776)) as *const u32).add(8 * r)) }]);
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(12544), 4);
															v248 = (fp as u64).wrapping_add(12544);
															{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v132, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v132, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
															v138 = i9e04e26323589a81(cx, fp.wrapping_add(14848), v132, a0, a1, a2, v117, v248);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																v146 = i6a35dcd13d7be7bd(cx, fp.wrapping_add(14848), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 1])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																v157 = ice3c436739910062(cx, fp.wrapping_add(14848), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 1])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v178 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = ic1da5be53c75b76a(cx, fp.wrapping_add(14848), v185, a0, a1, splat(v31 as u32), a3, v53);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(12800), 4);
														v249 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(13056), 4);
														v250 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(13312), 8);
														{ let o = ld64n((fp as u64).wrapping_add(13312) as u64); st64n((fp as u64).wrapping_add(13312) as u64, bsl_w(v195, splat64(0u64 as u64), o)); }
														v205 = i328ce8402443cf09(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32));
														v206 = i5751fe95cb6ed622(cx, fp.wrapping_add(14848), v195, v205, v189, v249);
														v207 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v208 = i22369daeffebf120(cx, fp.wrapping_add(14848), v195, a0, v179, v206, v207, v203);
														v209 = idf16a263c372c595(cx, fp.wrapping_add(14848), v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = i00eafbac91423b8a(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v250);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = ic41a12a74b98ba04(cx, fp.wrapping_add(14848), v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c33bbf477031a68(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v188: u64;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(37376), v10, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(37376), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(37376), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = i999ee8489df3d9f6(cx, fp.wrapping_add(37376), v106, splat64(v56 as u64), v71, v74, v97, v111, v188);
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = i50c8a84c0067c599(cx, fp.wrapping_add(37376), v106, v111, v114, v113, v109);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(37376), v106, v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = i3da52405010071fc(cx, fp.wrapping_add(44032), v106, v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = i3da52405010071fc(cx, fp.wrapping_add(37376), v106, v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words1(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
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

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c3cc46d5c5eff5d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c4fe17640e65f69(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u32;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<1>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v268: R<1>;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v313: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v316: u32;
	let mut v317: u64;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v340: R<1>;
	v14 = k;
	v57 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v14, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v105 = v81.wrapping_add(24u64);
			v106 = (((v105 as u64)) as *const u32).read_unaligned();
			v107 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v106);
			v109 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v110 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v109);
			v112 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v116 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v117 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v116);
			v118 = (fp as u64).wrapping_add(19712);
			v119 = (fp as u64).wrapping_add(30720);
			i457f0031d8d30ec0(cx, fp.wrapping_add(27136), v14, v81, v107, v110, 8u32, v112, v114, v117, v118.wrapping_sub(v119));
			v122 = fla((fp as u64).wrapping_add(19712), 56);
			v123 = (l64(v122)[first(&v14) & 7] as u64);
			core::ptr::copy((v123 as u64) as *const u8, (v118 as u64) as *mut u8, 56);
			v127 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v132 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v14, v134);
			v136 = bic_r(v14, v135);
			v137 = any(&v136);
			if v137 {
				v140 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(27136), v136, v66, v140);
				v143 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(27136), v136, v66, v143);
				v146 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v150 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v146 as u32), v127), splat(3u32 as u32))));
				v153 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v136, v150), 1);
				v154 = (((v84 as u64)) as *const u32).read_unaligned();
				v157 = cne_r(R([{ let r = 0usize; vshlq_u32(v153.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(2u32 as u32));
				v158 = and_r(v136, v157);
				v159 = orr_r(v135, v158);
				v160 = bic_r(v136, v159);
				v161 = any(&v160);
				if v161 {
					v164 = v81.wrapping_add(20u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i3da52405010071fc(cx, fp.wrapping_add(27136), v160, v66, v165);
					v167 = i4c32d8f46765f213(cx, fp.wrapping_add(27136), v160, splat64(v141 as u64), v166, v144, v127, v154, 2u32);
					v169 = ceq_r(v167, splat(4294967295u32 as u32));
					v170 = and_r(v160, v169);
					v171 = orr_r(v159, v170);
					v172 = bic_r(v160, v171);
					v173 = any(&v172);
					if v173 {
						'b16: {
							v176 = i69eddf7fcdcea658(cx, fp.wrapping_add(27136), v172, splat64(v141 as u64), v144, v127, v154);
							v177 = v176;
							v178 = and_r(v172, v177);
							v179 = bic_r(v172, v177);
							v180 = any(&v178);
							if v180 {
								v184 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v185 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v184);
								v188 = v185;
								break 'b16;
							} else {
								v188 = v59;
								break 'b16;
							}
						}
						'b19: {
							v189 = any(&v179);
							if v189 {
								v192 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v193 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v192);
								v194 = bsl_w(v179, splat64(v193 as u64), splat64(v188 as u64));
								v197 = v194;
								break 'b19;
							} else {
								v197 = splat64(v188 as u64);
								break 'b19;
							}
						}
						'b22: {
							v198 = and_r(v153, splat(268435455u32 as u32));
							v199 = v81.wrapping_add(8u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v200);
							v202 = v81.wrapping_add(12u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v203);
							v205 = (((v164 as u64)) as *const u32).read_unaligned();
							v206 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v205);
							v207 = (((v105 as u64)) as *const u32).read_unaligned();
							v208 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v207);
							v209 = i572d71454fb314c3(cx, fp.wrapping_add(27136), v172, splat64(v66 as u64), v141, splat64(v201 as u64), v204, v206, v208, v118, v144, v127, v167, 2u32);
							if v180 {
								v211 = (((v199 as u64)) as *const u32).read_unaligned();
								v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v211);
								v213 = (((v202 as u64)) as *const u32).read_unaligned();
								v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v213);
								v215 = (((v164 as u64)) as *const u32).read_unaligned();
								v216 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v215);
								v217 = (((v105 as u64)) as *const u32).read_unaligned();
								v218 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v217);
								v220 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v221 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v220);
								v222 = i115021b46ddb95eb(cx, fp.wrapping_add(27136), v178, splat64(v66 as u64), v141, splat64(v212 as u64), v214, v216, v218, v118, v144, v127, v167, 2u32, v221, v198);
								v225 = v222;
								break 'b22;
							} else {
								v225 = splat(v57 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v189 {
								v227 = (((v199 as u64)) as *const u32).read_unaligned();
								v228 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v227);
								v229 = (((v202 as u64)) as *const u32).read_unaligned();
								v230 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v229);
								v231 = (((v164 as u64)) as *const u32).read_unaligned();
								v232 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v231);
								v233 = (((v105 as u64)) as *const u32).read_unaligned();
								v234 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v233);
								v236 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v237 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v236);
								v238 = i115021b46ddb95eb(cx, fp.wrapping_add(27136), v179, splat64(v66 as u64), v141, splat64(v228 as u64), v230, v232, v234, v118, v144, v127, v167, 2u32, v237, v198);
								v239 = bsl_r(v179, v238, v225);
								v242 = v239;
								break 'b25;
							} else {
								v242 = v225;
								break 'b25;
							}
						}
						v243 = add_r(v198, v242);
						(v245, v246) = (v172, v243);
						'l26: loop {
							'b31: {
								v247 = any(&v245);
								if v247 {
									v258 = clt_r(v246, add_r(v198, v209));
									v259 = and_r(v245, v258);
									v260 = any(&v259);
									if v260 {
										i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v259, v197, v246);
										v264 = bic_r(v259, v171);
										v265 = any(&v264);
										if v265 {
											v268 = add_r(v246, splat(1u32 as u32));
											(v245, v246) = (v264, v268);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v249 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
								v251 = and_r(v249, cne_r(v242, splat(0u32 as u32)));
								v252 = v251;
								v253 = and_r(v172, v252);
								v254 = any(&v253);
								if v254 {
									v271 = (((v105 as u64)) as *const u32).read_unaligned();
									v272 = i3da52405010071fc(cx, fp.wrapping_add(27136), v253, v66, v271);
									v273 = v272.wrapping_add(328u64);
									v274 = { let mut b = bits(&v253); let mut o = [0; 8]; if b != 0 { let a = [(v273 as u64); 8]; let xs = words1(v242);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v277 = clt_r(add_r(v274, v242), v274);
									v278 = and_r(v253, v277);
									v279 = any(&v278);
									if v279 {
										{ let b = bits(&v278); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v273.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v254 {
									v287 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v253, v141, v167);
									v288 = bsl_r(v253, v287, v251);
									v291 = v288;
									break 'b41;
								} else {
									v291 = v251;
									break 'b41;
								}
							}
							'b46: {
								v292 = v291;
								v293 = and_r(v172, v292);
								v294 = any(&v293);
								if v294 {
									v296 = (((v105 as u64)) as *const u32).read_unaligned();
									v297 = i3da52405010071fc(cx, fp.wrapping_add(27136), v293, v66, v296);
									v298 = v297.wrapping_add(376u64);
									v299 = { let mut b = bits(&v293); let mut o = [0; 8]; if b != 0 { let a = [(v298 as u64); 8]; let xs = words1(v242);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v302 = clt_r(add_r(v299, v242), v299);
									v303 = and_r(v293, v302);
									v304 = any(&v303);
									if v304 {
										{ let b = bits(&v303); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v298.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b46;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							'b49: {
								v307 = v249;
								v308 = and_r(v172, v307);
								v309 = bic_r(v172, v307);
								v310 = any(&v308);
								if v310 {
									v316 = (((v164 as u64)) as *const u32).read_unaligned();
									v317 = i3da52405010071fc(cx, fp.wrapping_add(27136), v308, v66, v316);
									v318 = i79682004aab17532(cx, fp.wrapping_add(27136), v308, splat64(v66 as u64), v141, v317, v118, v144, v127, v167);
									v321 = v318;
									break 'b49;
								} else {
									v321 = splat(v57 as u32);
									break 'b49;
								}
							}
							v322 = bsl_r(v309, splat(0u32 as u32), v321);
							v324 = cne_r(v322, splat(0u32 as u32));
							v325 = and_r(v172, v324);
							v326 = any(&v325);
							if v326 {
								v328 = (((v105 as u64)) as *const u32).read_unaligned();
								v329 = i3da52405010071fc(cx, fp.wrapping_add(27136), v325, v66, v328);
								v330 = v329.wrapping_add(336u64);
								v331 = { let mut b = bits(&v325); let mut o = [0; 8]; if b != 0 { let a = [(v330 as u64); 8]; let xs = words1(v322);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v334 = clt_r(add_r(v331, v322), v331);
								v335 = and_r(v325, v334);
								v336 = any(&v335);
								if v336 {
									{ let b = bits(&v335); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v330.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
}

