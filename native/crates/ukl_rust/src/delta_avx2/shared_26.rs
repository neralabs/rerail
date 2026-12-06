//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48cac73bf6c46e35(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: bool;
	let mut v153: R<1>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: bool;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v168: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(32512);
								i3856689e87f7b28e(cx, fp.wrapping_add(37888), v114, v145, v141, v144);
								v149 = (fp as u64).wrapping_add(52224);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 144);
								v152 = ((((v147.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v153 = bsl_r(v114, splat(if v152 { u32::MAX } else { 0 }), v84);
								v155 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v156 = i3da52405010071fc(cx, fp.wrapping_add(37888), v114, v145, v155);
								v157 = v152;
								if v157 {
									(v160, v161) = (0u32, v153);
									break 'b27;
								} else {
									(v160, v161) = (1u32, v153);
									break 'b27;
								}
							} else {
								(v160, v161) = (v45, v84);
								break 'b27;
							}
						}
						v163 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v160 as u32)))[first(&v62) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v62, v91, v163);
						if v63 {
							v168 = v83.wrapping_add(1u32);
							if v63 {
								if ((v168 < v48)) {
									(v83, v84) = (v168, v161);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d79bd023c4f742(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = ibf7ce170656f7dc3(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48fdbecfec9eb30a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u64;
	'b3: {
		v0 = k;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		if ((a2 == 0u32)) {
			v40 = 3u32;
			break 'b3;
		} else {
			v40 = 4u32;
			break 'b3;
		}
	}
	v51 = (((v25.wrapping_add(((v29.wrapping_add(v27.wrapping_add(a1).wrapping_mul(v31).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v52 = v51.wrapping_add(a2);
	v58 = v33.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v35).wrapping_add(0u32).wrapping_mul(64u32));
	v59 = (fp as u64).wrapping_add(5120);
	(((v59.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v59.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v59.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v59.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v52);
	(((v59.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v58);
	(((v59.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(64u32);
	return ;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i490e89486aa833a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-1)) }])));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49853207d3e41fe8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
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

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a00d078609a875b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i366e7bb7bec26e91(cx, fp.wrapping_add(1536), v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a08b00ded224462(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = idd5e6bc070584cf7(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = idd5e6bc070584cf7(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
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

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a28634bb17ec465(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	let mut v225: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i1589d6829c219f01(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i31c96e1c255d59d3(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					icb147acc183b4abf(cx, fp.wrapping_add(84480), v104, v55, v69, v72, true);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					id73a473afb4cb312(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					ia9d46fb9902e031a(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v170; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						i75eb167758750497(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					ieb1a9c7b20691bf6(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i4258ba0c3a6f64cd(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					i30ab3905d0dca307(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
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

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a9af21b129ece5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i73327e9a56f124d3(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i9bad399a9e5d67b4(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ade341325216017(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(30208), v5);
	v53 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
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
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(24576), 144);
				i7ac1f4a05539ec8e(cx, fp.wrapping_add(30208), v99, v50, v64, v67);
				v104 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(30208), v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				i9034cff5125b3161(cx, fp.wrapping_add(30208), v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_page_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b0077854d52da7c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]) }]);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]) }]);
			{ let i = words1(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `po_drawn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b2b5b2518362426(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v53: bool;
	let mut v55: u32;
	v4 = k;
	v14 = (l64(a0)[first(&v4) & 7] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v4, v16);
	v18 = any(&v17);
	if v18 {
		i6bf95d0051645902(cx, fp.wrapping_add(3072), v4, a0, a1);
		v23 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
		(v27, v28) = (v23, 63u32);
		'l3: loop {
			v29 = add64(v27, splat64(11400714819323198485u64 as u64));
			v32 = mul64(eor_r(v29, shr64(v29, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
			v35 = mul64(eor_r(v32, shr64(v32, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
			v37 = eor_r(v35, shr64(v35, (31u64 as u32) % 64));
			v39 = (v28.wrapping_add(1u32) as u64);
			v41 = lo::<1, 2>(bsl_w(v4, { let w0 = l64(v37); let w1 = l64(splat64(v39 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v42 = add_r(a1, splat(24u32 as u32));
			v45 = add64(a0, cat_w(add_r(v42, splat(v28 as u32)), R([vdupq_n_u32(0); 1])));
			v46 = lda_u8(v45, v4);
			v49 = add64(a0, cat_w(add_r(v42, v41), R([vdupq_n_u32(0); 1])));
			v50 = lda_u8(v49, v4);
			sta_u8(v45, v4, v50);
			sta_u8(v49, v4, v46);
			v53 = any(&v4);
			if v53 {
				v55 = v28.wrapping_sub(1u32);
				if v53 {
					if ((v55 >= 1u32)) {
						(v27, v28) = (v29, v55);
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
		i6931c4e21c51adc1(cx, fp.wrapping_add(0), v4, v14, a1, a2, a3);
		return ;
	}
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b378bf65669b8ab(cx: Cx) {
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
	i1f7f40a3d0d1f151(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b3e2dc016be659d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		stg_u64_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, a3);
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		stg_u32_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v29, 1, v0, (lo::<1, 2>(a3)));
		return ;
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4d60264753ae6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v96: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v91: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v176: R<1>;
	let mut v144: i64;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v170: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v211: bool;
	let mut v162: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v233: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v268: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 1]);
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
													v144 = i5d4f6c3549a7980e(cx, fp.wrapping_add(31744), v130, a2, v99, v128);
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
								v187 = fla((fp as u64).wrapping_add(38144), 368);
								v188 = (fp as u64).wrapping_add(49920);
								i5b811087219a0c20(cx, fp.wrapping_add(73728), v106, a0, a4);
								v190 = (fp as u64).wrapping_add(91648);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 368);
								cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v188 as u64); 8], &v106, 368);
								v193 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v199 = fla((fp as u64).wrapping_add(61952), 368);
								cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(38144), &v106, 368);
								v201 = fla((fp as u64).wrapping_add(18688), 368);
								cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(61952), &v106, 368);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18688), &v106, 368);
								v204 = id2759e3051c36eeb(cx, fp.wrapping_add(31744), v106, v179);
								(v207, v208, v209, v210) = (v106, v204, v104, v105);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i644a3c7a633dea71(cx, fp.wrapping_add(31744), v230, a0, a4, v208, v228);
																	v245 = 8u32.wrapping_mul(v228);
																	v246 = add_r(v181, splat(v245 as u32));
																	v249 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v246), 1);
																	v252 = bsl_r(v230, eq64(v244, v249), v227);
																	v255 = v252;
																	break 'b66;
																} else {
																	v255 = v227;
																	break 'b66;
																}
															}
															v256 = bsl_r(v226, v255, v227);
															v257 = bic_r(v226, v209);
															v258 = any(&v257);
															if v258 {
																v260 = v228.wrapping_add(1u32);
																if v258 {
																	if ((v260 < 4u32)) {
																		(v226, v227, v228) = (v257, v256, v260);
																		continue 'l60;
																	} else {
																		v233 = v256;
																		break 'b61;
																	}
																} else {
																	v233 = v256;
																	break 'b61;
																}
															} else {
																v233 = v256;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v268 = id2759e3051c36eeb(cx, fp.wrapping_add(31744), v239, v179);
													(v207, v208, v209, v210) = (v239, v268, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v106, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v96 = v216;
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

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b81f8d35cd89f83(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<2>;
	'b3: {
		v4 = k;
		v19 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32_o(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((fp as u64).wrapping_add(7168), 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((fp as u64).wrapping_add(16640), 248);
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i06cff6f1d652f325(cx, fp.wrapping_add(34304), v4, a0, a1);
			v37 = fla((fp as u64).wrapping_add(51712), 248);
			cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		} else {
			ic0e3bcb356137f72(cx, fp.wrapping_add(34304), v4, v25, v29);
			v41 = (fp as u64).wrapping_add(51712);
			cpy(at((fp as u64).wrapping_add(16640), iota(0), 248), [(v41 as u64); 8], &v4, 248);
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v46)), |j| (((fp as u64).wrapping_add(7168)).wrapping_add(j as u64 * 288)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(7172), 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v51)), |j| (((fp as u64).wrapping_add(7172)).wrapping_add(j as u64 * 288)) as *mut u8);
	v54 = fla((fp as u64).wrapping_add(7176), 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v56)), |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 288)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(7180), 288);
	stj_u32(v4, v21, |j| (((fp as u64).wrapping_add(7180)).wrapping_add(j as u64 * 288)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(7184), 288);
	stj_u32(v4, splat(6u32 as u32), |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 288)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(7188), 288);
	stj_u32(v4, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7188)).wrapping_add(j as u64 * 288)) as *mut u8);
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = i15bf03703ceb7254(cx, fp.wrapping_add(34304), v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			stj_u32(v4, R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)) }]), |j| (((fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(j as u64 * 288)) as *mut u8);
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla((fp as u64).wrapping_add(25088), 288);
		cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bcf57efe62a749b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v8: R<1>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v58: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v82: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: bool;
	let mut v83: u32;
	let mut v87: u32;
	'b3: {
		v8 = k;
		v23 = a3.wrapping_shr(3u32 as u32);
		v24 = i5a931607139a80c3(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = v23.wrapping_mul(8u32);
		v26 = a3.wrapping_sub(v25);
		if ((v26 == 0u32)) {
			v29 = (v24 as u32);
			v34 = v29;
			break 'b3;
		} else {
			'b8: {
				v31 = i6c8307ce4e80357b(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32);
				if ((v31 == 1u32)) {
					v37 = i80d60ece612cdf63(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 2u32, v25.wrapping_shr(10u32 as u32));
					v39 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5632), v8, a0, v37, ((v25 & 1023u32)), 8u32);
					v40 = (!0u64);
					v44 = v40.wrapping_shr(((7u32.wrapping_sub(v26).wrapping_mul(8u32) as u64)) as u32);
					v46 = (v44 & ((!255u64)));
					v47 = (v39 & v46);
					v48 = (!v47);
					if ((((((((!(((((v48 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v48)))) & 9259542123273814144u64)) & v46)) == 0u64)) {
						v61 = (v47 & 71777214294589695u64);
						v64 = v61.wrapping_add(((v47.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v65 = (v64 & 281470681808895u64);
						v68 = v65.wrapping_add(((v64.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v69 = (v68 & 4294967295u64);
						v73 = (v24.wrapping_add(v69.wrapping_add(v68.wrapping_shr(32u64 as u32))) as u32);
						v34 = v73;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v58 = v25.wrapping_add(1u32);
				if ((v58 <= a3)) {
					(v76, v77) = (v58, v24);
					'l11: loop {
						v78 = i92b1a4b225c671dc(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32, v76);
						v79 = v77.wrapping_add(v78);
						v80 = any(&v8);
						if v80 {
							v87 = v76.wrapping_add(1u32);
							if v80 {
								if ((v87 <= a3)) {
									(v76, v77) = (v87, v79);
									continue 'l11;
								} else {
									v82 = v79;
									break 'b12;
								}
							} else {
								v82 = v79;
								break 'b12;
							}
						} else {
							v82 = v79;
							break 'b12;
						}
					}
				} else {
					v82 = v24;
					break 'b12;
				}
			}
			v83 = (v82 as u32);
			v34 = v83;
			break 'b3;
		}
	}
	return v34;
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c01c6d2c85d8f60(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				icb147acc183b4abf(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = i3da52405010071fc(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				id73a473afb4cb312(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = i3da52405010071fc(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = i3da52405010071fc(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				ia9d46fb9902e031a(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				i7029cacd1fd5d046(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i46d5d25f58402972(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0608512e7559bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 368);
			v19 = (fp as u64).wrapping_add(40704);
			v20 = (fp as u64).wrapping_add(52480);
			i5b811087219a0c20(cx, fp.wrapping_add(76288), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(94208);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 368);
			v25 = (fp as u64).wrapping_add(41008);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40984);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40968);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40976);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 368);
			v35 = (fp as u64).wrapping_add(20736);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 368), [(v35 as u64); 8], &v2, 368);
			v38 = id2759e3051c36eeb(cx, fp.wrapping_add(33792), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ibcc5c47fffe10d12(cx, fp.wrapping_add(33792), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = ibcc5c47fffe10d12(cx, fp.wrapping_add(33792), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 1])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = id2759e3051c36eeb(cx, fp.wrapping_add(33792), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c063aa51fb959fa(cx: Cx) {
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
	i20d0e3110844452f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c505b8b4c77b3f4(cx: Cx) {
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
	i02f1dfcb30b35757(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c58f5c27c36e2d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i92760b72d0dfb2d2(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = (((a0.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c6a4ddfdf41267b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = ib67a88eb05344cc2(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

