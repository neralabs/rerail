//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i910110ed1ddd14db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v77 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(a2 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(v63 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(v69 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v76; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i911f4c330dccd895(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: i64;
	let mut v33: i64;
	let mut v30: u64;
	let mut v31: i64;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = ia4851b2dd32a17c4(cx, fp.wrapping_add(9216), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = ifaf3a5e162e7612c(cx, fp.wrapping_add(10752), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i912142b582c92c20(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32_o(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(44u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(40u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32_o(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = if04048f01abe6001(cx, fp.wrapping_add(0), v0, v14, a1);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i913448d3fe1682b3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i3da52405010071fc(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919159514861af8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = ic0eee471cd76d712(cx, fp.wrapping_add(1536), v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8_o(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = ib553a954b8d9f8c5(cx, fp.wrapping_add(0), v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919f3341ddd2c3a7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ia68689ccfdca79f0(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i920259f795302398(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>) {
	let mut v0: R<1>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v23 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v23 as u64) as *mut u8, 176);
	v25 = v23.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v25 as u64) as *mut u8, 56);
	v27 = fla((fp as u64).wrapping_add(18944), 280);
	v28 = add64(v27, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(0u64), iota(0), 280), [(v23.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(200u64), iota(0), 280), [(v25 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i929d8ea32ca5aee1(cx: Cx) {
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
	iff979b4206f35d8b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92b7fc07d52d5fc7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(7168), 480);
		v14 = fla((fp as u64).wrapping_add(22528), 216);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			i538abe46fb2bd718(cx, fp.wrapping_add(52736), v1, a0);
			v22 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			id40927658ef869ba(cx, fp.wrapping_add(52736), v1, v15);
			v26 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v31 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v32 = lo::<1, 2>(v31);
		v33 = add64(v13, splat64(232u64 as u64));
		v34 = fla((fp as u64).wrapping_add(29440), 248);
		v35 = (l64(a1)[first(&v1) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v18, v38);
		v40 = any(&v39);
		if v40 {
			i1882d4a14ca38db1(cx, fp.wrapping_add(52736), v1, a0, a1);
			v43 = fla((fp as u64).wrapping_add(70144), 248);
			cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			ic4c402d89b242fcc(cx, fp.wrapping_add(52736), v1, v15, v35);
			v47 = (fp as u64).wrapping_add(70144);
			cpy(at((fp as u64).wrapping_add(29440), iota(0), 248), [(v47 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v51 = i15bf03703ceb7254(cx, fp.wrapping_add(52736), v1, v33);
	v55 = lda_u32_o(add64(a1, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	(v57, v58) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v59 = any(&v57);
			if v59 {
				v77 = clt_r(v58, v51);
				v78 = and_r(v57, v77);
				v79 = any(&v78);
				if v79 {
					v83 = bsl_r(v78, mul_r(v58, splat(2u32 as u32)), v58);
					(v57, v58) = (v78, v83);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v61 = fla((fp as u64).wrapping_add(37376), 480);
		v62 = add64(v61, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v32, |j| (((fp as u64).wrapping_add(37376).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(37376).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v55, |j| (((fp as u64).wrapping_add(37376).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v58, |j| (((fp as u64).wrapping_add(37376).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92e2d541d7e6480b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v15);
			v29 = iaf87570f2fbc4183(cx, fp.wrapping_add(9216), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i87b975794be8ea85(cx, fp.wrapping_add(10752), v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i930ccd8adb18a557(cx: Cx) {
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
	i6126e52e5319bf8b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rel_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9312600e2c3a4a18(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i25373c793e61d841(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i932c17b47a9455d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<1>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v342: bool;
	let mut v398: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v410: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: bool;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v357: u64;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v362: R<1>;
	let mut v413: R<1>;
	let mut v191: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v374: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v395: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v493: bool;
	let mut v544: u64;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v555: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v273: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v556: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v572: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v590: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v541: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v652: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v659: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v677: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v692: bool;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v801: R<1>;
	let mut v802: u32;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v635: R<1>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v806: bool;
	let mut v721: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v824: R<1>;
	let mut v739: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v878: u32;
	let mut v796: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = add_r(a2, splat(4u32 as u32));
		v41 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v38), 1);
		v42 = i66bf22d8191d49a1(cx, fp.wrapping_add(37376), v3, v33, v41);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v49 = add_r(a2, splat(12u32 as u32));
				v51 = add64(splat64(v35 as u64), cat_w(v49, R([vdupq_n_u32(0); 1])));
				v52 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v46, v49), 1);
				v56 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v57 = and_r(v46, v56);
				v58 = any(&v57);
				if v58 {
					'b11: {
						v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v57, v49), 1);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = v37.wrapping_add(324u64);
						v67 = (((v66 as u64)) as *const u32).read_unaligned();
						v71 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v67 as u32), a1), splat(2u32 as u32))));
						v74 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v71), 1);
						v76 = i6566641b5ba1ac58(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = iebdfdf19729ce018(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
						v80 = ceq_r(v76, splat(4294967295u32 as u32));
						v81 = and_r(v57, v80);
						v82 = any(&v81);
						if v82 {
							'b14: {
								v92 = cne_r(v78, splat(4294967295u32 as u32));
								v93 = and_r(v81, v92);
								v94 = bic_r(v81, v92);
								v95 = any(&v93);
								if v95 {
									v103 = iaa27b882aa99b2a1(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
									v106 = v103;
									break 'b14;
								} else {
									v106 = splat(v15 as u32);
									break 'b14;
								}
							}
							v108 = bsl_r(v81, bsl_r(v94, splat(0u32 as u32), v106), splat(0u32 as u32));
							v109 = orr_r(v45, v81);
							(v98, v99) = (v109, v108);
							break 'b11;
						} else {
							(v98, v99) = (v45, splat(0u32 as u32));
							break 'b11;
						}
					}
					v100 = bic_r(v57, v98);
					v101 = any(&v100);
					if v101 {
						v111 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v100, v49), 1);
						v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32))));
						v121 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v100, v118), 1);
						v122 = ceq_r(v121, splat(4294967295u32 as u32));
						v124 = and_r(v114, v122);
						v125 = and_r(v100, v124);
						v126 = bsl_r(v125, splat(0u32 as u32), v99);
						v127 = orr_r(v98, v125);
						v128 = bic_r(v100, v127);
						v129 = any(&v128);
						if v129 {
							'b31: {
								v132 = v114;
								v133 = and_r(v128, v132);
								v134 = bic_r(v128, v132);
								v135 = any(&v133);
								if v135 {
									v138 = v122;
									v139 = bic_r(v133, v138);
									v140 = any(&v139);
									if v140 {
										v154 = fla((fp as u64).wrapping_add(43264), 80);
										iab01d58d32b19110(cx, fp.wrapping_add(46592), v139, a0, v121);
										v156 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v139, 80);
										v159 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v160 = bsl_r(v139, v159, splat(0u32 as u32));
										v143 = v160;
										break 'b31;
									} else {
										v143 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v143 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b42: {
								v144 = bsl_r(v134, splat(0u32 as u32), v143);
								v145 = iebdfdf19729ce018(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v163 = (((v66 as u64)) as *const u32).read_unaligned();
									v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), a1), splat(2u32 as u32))));
									v170 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v167), 1);
									v173 = bsl_r(v151, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v149);
									v176 = v173;
									break 'b42;
								} else {
									v176 = v149;
									break 'b42;
								}
							}
							v177 = fla((fp as u64).wrapping_add(12544), 368);
							v178 = fla((fp as u64).wrapping_add(24320), 368);
							i6aa45b1ac82375c6(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76);
							v180 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v128, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(72192), &v128, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v177, v42, v145);
							v184 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v128, v177);
							(v186, v187, v188, v189, v190) = (v128, v184, v127, splat(0u32 as u32), v126);
							'l47: loop {
								'b59: {
									v191 = any(&v186);
									if v191 {
										v200 = cne_r(v187, splat(4294967295u32 as u32));
										v201 = and_r(v186, v200);
										v202 = any(&v201);
										if v202 {
											'b74: {
												v205 = and_r(v201, v132);
												v206 = any(&v205);
												if v206 {
													'b80: {
														v209 = cge_r(v187, v144);
														v210 = v209;
														v211 = bic_r(v205, v210);
														v212 = any(&v211);
														if v212 {
															v222 = i223efbc75402336a(cx, fp.wrapping_add(37376), v211, a0, v121, v187);
															v224 = bsl_r(v211, ceq_r(v222, R([vdupq_n_u32(0); 1])), v209);
															v227 = v224;
															break 'b80;
														} else {
															v227 = v209;
															break 'b80;
														}
													}
													v228 = bsl_r(v205, v227, v114);
													v215 = v228;
													break 'b74;
												} else {
													v215 = v114;
													break 'b74;
												}
											}
											'b89: {
												v216 = v215;
												v217 = and_r(v201, v216);
												v218 = bic_r(v201, v217);
												v219 = bic_r(v218, v188);
												v220 = any(&v219);
												if v220 {
													v230 = ie7074ab97c3f16d1(cx, fp.wrapping_add(37376), v219, a0, a1, a2, v42, v76, v187);
													v232 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
													v233 = and_r(v219, v232);
													v234 = orr_r(v217, v233);
													v235 = bic_r(v219, v234);
													v236 = bic_r(v235, v188);
													v237 = any(&v236);
													if v237 {
														'b104: {
															v246 = cne_r(v145, splat(4294967295u32 as u32));
															v247 = v246;
															v248 = and_r(v236, v247);
															v249 = any(&v248);
															if v249 {
																v252 = i565a3b702fcea370(cx, fp.wrapping_add(37376), v248, a0, v33, v77, v42, v145, v76, v187, v176);
																v254 = bsl_r(v248, ceq_r(v252, R([vdupq_n_u32(0); 1])), v246);
																v257 = v254;
																break 'b104;
															} else {
																v257 = v246;
																break 'b104;
															}
														}
														v258 = v257;
														v259 = and_r(v236, v258);
														v260 = orr_r(v234, v259);
														v261 = bic_r(v236, v260);
														v262 = bic_r(v261, v188);
														v263 = any(&v262);
														if v263 {
															v265 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v262, a0, a1, a2, v187, splat((1i64 as i32) as u32), a4, a5, v189);
															v266 = bsl_r(v262, v265, v189);
															if a3 {
																v269 = bsl_r(v262, v265, v190);
																v270 = orr_r(v188, v262);
																(v240, v241, v242) = (v270, v266, v269);
																break 'b89;
															} else {
																(v240, v241, v242) = (v188, v266, v190);
																break 'b89;
															}
														} else {
															(v240, v241, v242) = (v188, v189, v190);
															break 'b89;
														}
													} else {
														(v240, v241, v242) = (v188, v189, v190);
														break 'b89;
													}
												} else {
													(v240, v241, v242) = (v188, v189, v190);
													break 'b89;
												}
											}
											v243 = bic_r(v201, v240);
											v244 = any(&v243);
											if v244 {
												v273 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v243, v177);
												(v186, v187, v188, v189, v190) = (v243, v273, v240, v241, v242);
												continue 'l47;
											} else {
												(v193, v194, v195) = (v240, v241, v242);
												break 'b59;
											}
										} else {
											(v193, v194, v195) = (v188, v189, v190);
											break 'b59;
										}
									} else {
										(v193, v194, v195) = (v188, v189, v190);
										break 'b59;
									}
								}
								v196 = bic_r(v128, v193);
								v197 = any(&v196);
								if v197 {
									'b83: {
										v277 = cne_r(v145, splat(4294967295u32 as u32));
										v278 = and_r(v196, v277);
										v279 = bic_r(v196, v277);
										v280 = any(&v278);
										if v280 {
											v283 = i26276206971c6258(cx, fp.wrapping_add(37376), v278, a0, a1, a2, v145, a3, a4, a5, v194);
											v286 = v283;
											break 'b83;
										} else {
											v286 = splat(v15 as u32);
											break 'b83;
										}
									}
									v288 = bsl_r(v196, bsl_r(v279, v194, v286), v195);
									v289 = orr_r(v193, v196);
									(v85, v86, v87) = (v289, v288, v194);
									break 'b8;
								} else {
									(v85, v86, v87) = (v193, v195, v194);
									break 'b8;
								}
							}
						} else {
							(v85, v86, v87) = (v127, v126, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v85, v86, v87) = (v98, v99, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v85, v86, v87) = (v45, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v88 = bic_r(v46, v85);
			v89 = any(&v88);
			if v89 {
				'b23: {
					v291 = a0.wrapping_add(200u64);
					v292 = i88608ad1ad721209(cx, fp.wrapping_add(37376), v88, v33, v291, v42);
					v294 = cne_r(v292, splat(4294967295u32 as u32));
					v295 = and_r(v88, v294);
					v296 = any(&v295);
					if v296 {
						v299 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v299 as u64) as *mut u8, 56);
						v301 = (fp as u64).wrapping_add(37384);
						v302 = (((v301 as u64)) as *const u64).read_unaligned();
						v304 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v292));
						v307 = ldg_u32_o((0u64.wrapping_add((v302 as u64))) as *const u8, ix_on(v295, v304), 1);
						v308 = if04048f01abe6001(cx, fp.wrapping_add(37376), v295, v291, v292);
						v310 = cge_r(v307, v308);
						v311 = and_r(v295, v310);
						v312 = bsl_r(v311, splat(0u32 as u32), v86);
						v313 = orr_r(v85, v311);
						v314 = bic_r(v295, v313);
						v315 = any(&v314);
						if v315 {
							v324 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v291 as u64) as *const u8, (v324 as u64) as *mut u8, 56);
							v326 = (((v324 as u64)) as *const u64).read_unaligned();
							v327 = (fp as u64).wrapping_add(43040);
							v328 = (((v327 as u64)) as *const u32).read_unaligned();
							v329 = add_r(splat(v328 as u32), v292);
							v333 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v326 as u64))) as *const u32, v329.0[r], v314.0[r])));
							v334 = i26aa269383ae28bc(cx, fp.wrapping_add(45568), v314, a0, v333);
							(v337, v338, v339, v340, v341) = (v314, v307, v313, v87, v312);
							'l26: loop {
								'b40: {
									v342 = any(&v337);
									if v342 {
										v352 = clt_r(v338, v308);
										v353 = and_r(v337, v352);
										v354 = any(&v353);
										if v354 {
											'b48: {
												v357 = i103b8b3bce299b15(cx, fp.wrapping_add(37376), v353, a0);
												if ((v357 != 0u64)) {
													{ let b = bits(&v353); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v357.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v365 = i5231f6502814951f(cx, fp.wrapping_add(37376), v353, splat64(a0 as u64), a1, a2, v334, v338);
												v367 = ceq_r(v365, R([vdupq_n_u32(0); 1]));
												v368 = and_r(v353, v367);
												v369 = bic_r(v353, v368);
												v370 = bic_r(v369, v339);
												v371 = any(&v370);
												if v371 {
													v374 = lda_u64(add64(v334, splat64(600u64 as u64)), v370);
													v380 = lda_u32(add64(v334, add64(v374, cat_w(mul_r(splat(4u32 as u32), v338), R([vdupq_n_u32(0); 1])))), v370);
													v381 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v370, a0, a1, a2, v338, v380, a4, a5, v340);
													v382 = bsl_r(v370, v381, v340);
													if a3 {
														v391 = bsl_r(v370, v381, v341);
														v392 = orr_r(v339, v370);
														(v385, v386, v387) = (v392, v382, v391);
														break 'b62;
													} else {
														(v385, v386, v387) = (v339, v382, v341);
														break 'b62;
													}
												} else {
													(v385, v386, v387) = (v339, v340, v341);
													break 'b62;
												}
											}
											v388 = bic_r(v353, v385);
											v389 = any(&v388);
											if v389 {
												v395 = add_r(v338, splat(1u32 as u32));
												(v337, v338, v339, v340, v341) = (v388, v395, v385, v386, v387);
												continue 'l26;
											} else {
												(v344, v345, v346) = (v385, v386, v387);
												break 'b40;
											}
										} else {
											(v344, v345, v346) = (v339, v340, v341);
											break 'b40;
										}
									} else {
										(v344, v345, v346) = (v339, v340, v341);
										break 'b40;
									}
								}
								v347 = bic_r(v314, v344);
								v348 = bsl_r(v347, v345, v346);
								v349 = orr_r(v344, v347);
								(v318, v319, v320) = (v349, v348, v345);
								break 'b23;
							}
						} else {
							(v318, v319, v320) = (v313, v312, v87);
							break 'b23;
						}
					} else {
						(v318, v319, v320) = (v85, v86, v87);
						break 'b23;
					}
				}
				v321 = bic_r(v88, v318);
				v322 = any(&v321);
				if v322 {
					'b41: {
						v398 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v398 as u64) as *mut u8, 56);
						v400 = (fp as u64).wrapping_add(37416);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = (v401 <= 1u32);
						if v402 {
							v410 = v402;
							break 'b41;
						} else {
							v406 = (fp as u64).wrapping_add(37420);
							v407 = (((v406 as u64)) as *const u32).read_unaligned();
							v408 = (v407 == 2u32);
							v410 = v408;
							break 'b41;
						}
					}
					if ((!v410)) {
						v413 = bsl_r(v321, splat(0u32 as u32), v319);
						v61 = v413;
						break 'b5;
					} else {
						if v322 {
							'b63: {
								v416 = mul_r(splat(8u32 as u32), v42);
								v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
								v422 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v419), 1);
								v425 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
								v428 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v425), 1);
								v429 = ceq_r(v422, splat(4294967295u32 as u32));
								v430 = v429;
								v431 = bic_r(v321, v430);
								v432 = any(&v431);
								if v432 {
									v435 = fla((fp as u64).wrapping_add(43264), 80);
									iab01d58d32b19110(cx, fp.wrapping_add(46592), v431, a0, v422);
									v437 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v431, 80);
									v440 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v441 = bsl_r(v431, v440, splat(0u32 as u32));
									v444 = v441;
									break 'b63;
								} else {
									v444 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v445 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v321, v49), 1);
								v449 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v450 = bic_r(v321, v449);
								v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v453 = i89642616d496e10e(cx, fp.wrapping_add(37376), v321, a0, a1);
								v454 = v452;
								v455 = i06f53402dd01b713(cx, fp.wrapping_add(37376), v321, v291, v454, v453);
								v456 = sub_r(R([vdupq_n_u32(0); 1]), v454);
								v457 = i06f53402dd01b713(cx, fp.wrapping_add(37376), v321, v291, v456, v453);
								v459 = ceq_r(v428, splat(4294967295u32 as u32));
								v460 = and_r(v321, v459);
								v461 = any(&v460);
								if v461 {
									v465 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 1])));
									v466 = and_r(v460, v465);
									v467 = bsl_r(v466, splat(0u32 as u32), v319);
									v468 = orr_r(v318, v466);
									v469 = bic_r(v460, v468);
									v470 = any(&v469);
									if v470 {
										v479 = fla((fp as u64).wrapping_add(12800), 368);
										v480 = fla((fp as u64).wrapping_add(24576), 368);
										i2038aa69780055a3(cx, fp.wrapping_add(37376), v469, a0, v422);
										v482 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v469, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(55296), &v469, 368);
										v485 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v469, v479);
										(v488, v489, v490, v491, v492) = (v469, v485, v468, v320, v467);
										'l84: loop {
											'b100: {
												v493 = any(&v488);
												if v493 {
													v503 = cne_r(v489, splat(4294967295u32 as u32));
													v504 = and_r(v488, v503);
													v505 = any(&v504);
													if v505 {
														'b110: {
															v508 = ie7074ab97c3f16d1(cx, fp.wrapping_add(37376), v504, a0, a1, a2, v42, v422, v489);
															v509 = ceq_r(v508, R([vdupq_n_u32(0); 1]));
															v510 = v509;
															v511 = bic_r(v504, v510);
															v512 = any(&v511);
															if v512 {
																v515 = i3073ac352c26eb69(cx, fp.wrapping_add(37376), v511, a0, a1, a2, v42, v489, (-1i64 as i32));
																v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 1])), v509);
																v520 = v517;
																break 'b110;
															} else {
																v520 = v509;
																break 'b110;
															}
														}
														'b122: {
															v521 = v520;
															v522 = and_r(v504, v521);
															v523 = bic_r(v504, v522);
															v524 = bic_r(v523, v490);
															v525 = any(&v524);
															if v525 {
																v527 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v524, a0, a1, a2, v489, v456, a4, a5, v491);
																v528 = bsl_r(v524, v527, v491);
																if a3 {
																	v537 = bsl_r(v524, v527, v492);
																	v538 = orr_r(v490, v524);
																	(v531, v532, v533) = (v538, v528, v537);
																	break 'b122;
																} else {
																	(v531, v532, v533) = (v490, v528, v492);
																	break 'b122;
																}
															} else {
																(v531, v532, v533) = (v490, v491, v492);
																break 'b122;
															}
														}
														v534 = bic_r(v504, v531);
														v535 = any(&v534);
														if v535 {
															v541 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v534, v479);
															(v488, v489, v490, v491, v492) = (v534, v541, v531, v532, v533);
															continue 'l84;
														} else {
															(v495, v496, v497) = (v531, v532, v533);
															break 'b100;
														}
													} else {
														(v495, v496, v497) = (v490, v491, v492);
														break 'b100;
													}
												} else {
													(v495, v496, v497) = (v490, v491, v492);
													break 'b100;
												}
											}
											v498 = bic_r(v469, v495);
											v499 = bsl_r(v498, v496, v497);
											v500 = orr_r(v495, v498);
											(v473, v474, v475) = (v500, v496, v499);
											break 'b79;
										}
									} else {
										(v473, v474, v475) = (v468, v320, v467);
										break 'b79;
									}
								} else {
									(v473, v474, v475) = (v318, v320, v319);
									break 'b79;
								}
							}
							v476 = bic_r(v321, v473);
							v477 = any(&v476);
							if v477 {
								'b103: {
									v544 = i103b8b3bce299b15(cx, fp.wrapping_add(37376), v476, a0);
									v545 = v455;
									v546 = and_r(v476, v545);
									v547 = bic_r(v476, v545);
									v548 = any(&v546);
									if v548 {
										v551 = bic_r(v546, v459);
										v552 = any(&v551);
										if v552 {
											v558 = fla((fp as u64).wrapping_add(43264), 80);
											iab01d58d32b19110(cx, fp.wrapping_add(46592), v551, a0, v428);
											v560 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v551, 80);
											v563 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v564 = bsl_r(v551, v563, splat(0u32 as u32));
											v555 = v564;
											break 'b103;
										} else {
											v555 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v555 = splat(v15 as u32);
										break 'b103;
									}
								}
								v556 = bsl_r(v547, v444, v555);
								(v567, v568, v569, v570, v571) = (v476, v444, v473, v474, v475);
								'l107: loop {
									'b119: {
										v572 = any(&v567);
										if v572 {
											v581 = clt_r(v568, v556);
											v582 = and_r(v567, v581);
											v583 = any(&v582);
											if v583 {
												'b129: {
													if ((v544 != 0u64)) {
														{ let b = bits(&v582); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v593 = i223efbc75402336a(cx, fp.wrapping_add(37376), v582, a0, v428, v568);
													v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
													v595 = v594;
													v596 = bic_r(v582, v595);
													v597 = any(&v596);
													if v597 {
														v599 = ie7074ab97c3f16d1(cx, fp.wrapping_add(37376), v596, a0, a1, a2, v42, v428, v568);
														v601 = bsl_r(v596, ceq_r(v599, R([vdupq_n_u32(0); 1])), v594);
														v604 = v601;
														break 'b135;
													} else {
														v604 = v594;
														break 'b135;
													}
												}
												'b143: {
													v605 = v604;
													v606 = bic_r(v582, v605);
													v607 = any(&v606);
													if v607 {
														v609 = i3073ac352c26eb69(cx, fp.wrapping_add(37376), v606, a0, a1, a2, v42, v568, (1i64 as i32));
														v611 = bsl_r(v606, ceq_r(v609, R([vdupq_n_u32(0); 1])), v604);
														v614 = v611;
														break 'b143;
													} else {
														v614 = v604;
														break 'b143;
													}
												}
												'b152: {
													v615 = v614;
													v616 = and_r(v582, v615);
													v617 = bic_r(v582, v616);
													v618 = bic_r(v617, v569);
													v619 = any(&v618);
													if v619 {
														v621 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v618, a0, a1, a2, v568, v454, a4, a5, v570);
														v622 = bsl_r(v618, v621, v570);
														if a3 {
															v631 = bsl_r(v618, v621, v571);
															v632 = orr_r(v569, v618);
															(v625, v626, v627) = (v632, v622, v631);
															break 'b152;
														} else {
															(v625, v626, v627) = (v569, v622, v571);
															break 'b152;
														}
													} else {
														(v625, v626, v627) = (v569, v570, v571);
														break 'b152;
													}
												}
												v628 = bic_r(v582, v625);
												v629 = any(&v628);
												if v629 {
													v635 = add_r(v568, splat(1u32 as u32));
													(v567, v568, v569, v570, v571) = (v628, v635, v625, v626, v627);
													continue 'l107;
												} else {
													(v574, v575, v576) = (v625, v626, v627);
													break 'b119;
												}
											} else {
												(v574, v575, v576) = (v569, v570, v571);
												break 'b119;
											}
										} else {
											(v574, v575, v576) = (v569, v570, v571);
											break 'b119;
										}
									}
									v577 = bic_r(v476, v574);
									v578 = any(&v577);
									if v578 {
										v640 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 1])));
										v641 = and_r(v577, v640);
										v642 = bsl_r(v641, v575, v576);
										v643 = orr_r(v574, v641);
										v644 = bic_r(v577, v643);
										v645 = any(&v644);
										if v645 {
											(v650, v651) = (v644, v428);
											'l134: loop {
												'b142: {
													v652 = any(&v650);
													if v652 {
														v659 = cne_r(v651, splat(4294967295u32 as u32));
														v662 = and_r(v659, cne_r(v651, v422));
														v663 = and_r(v650, v662);
														v664 = any(&v663);
														if v664 {
															v667 = fla((fp as u64).wrapping_add(13312), 80);
															iab01d58d32b19110(cx, fp.wrapping_add(37376), v663, a0, v651);
															v669 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v663, 80);
															v672 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v673 = bsl_r(v663, v672, v651);
															v674 = bic_r(v663, v643);
															(v650, v651) = (v674, v673);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v655 = ceq_r(v651, v422);
													v656 = and_r(v644, v655);
													v657 = any(&v656);
													if v657 {
														v677 = bsl_r(v656, v428, v651);
														(v686, v687, v688, v689, v690, v691) = (v656, v677, splat(v15 as u32), v643, v575, v642);
														'l148: loop {
															'b161: {
																v692 = any(&v686);
																if v692 {
																	v699 = cne_r(v687, v422);
																	v700 = and_r(v686, v699);
																	v701 = any(&v700);
																	if v701 {
																		v704 = fla((fp as u64).wrapping_add(13312), 80);
																		v705 = fla((fp as u64).wrapping_add(15872), 80);
																		iab01d58d32b19110(cx, fp.wrapping_add(37376), v700, a0, v687);
																		v707 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v700, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v700, 80);
																		v711 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v712 = bsl_r(v700, v711, v688);
																		v713 = i13888049e247ea3d(cx, fp.wrapping_add(37376), v700, v704);
																		(v716, v717, v718, v719, v720) = (v700, 0u32, v689, v690, v691);
																		'l163: loop {
																			'b173: {
																				v721 = any(&v716);
																				if v721 {
																					v730 = clt_r(splat(v717 as u32), v713);
																					v731 = and_r(v716, v730);
																					v732 = any(&v731);
																					if v732 {
																						'b179: {
																							if ((v544 != 0u64)) {
																								{ let b = bits(&v731); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v742 = ief010d28fc9dfa22(cx, fp.wrapping_add(37376), v731, splat64(a0 as u64), v704, splat(v717 as u32));
																							v743 = ceq_r(v742, splat(4294967295u32 as u32));
																							v745 = orr_r(v743, cge_r(v742, v444));
																							v746 = v745;
																							v747 = bic_r(v731, v746);
																							v748 = any(&v747);
																							if v748 {
																								v750 = i223efbc75402336a(cx, fp.wrapping_add(37376), v747, a0, v712, v742);
																								v752 = bsl_r(v747, ceq_r(v750, R([vdupq_n_u32(0); 1])), v745);
																								v755 = v752;
																								break 'b185;
																							} else {
																								v755 = v745;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v756 = v755;
																							v757 = bic_r(v731, v756);
																							v758 = any(&v757);
																							if v758 {
																								v760 = ie7074ab97c3f16d1(cx, fp.wrapping_add(37376), v757, a0, a1, a2, v42, v422, v742);
																								v762 = bsl_r(v757, ceq_r(v760, R([vdupq_n_u32(0); 1])), v755);
																								v765 = v762;
																								break 'b191;
																							} else {
																								v765 = v755;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v766 = v765;
																							v767 = bic_r(v731, v766);
																							v768 = any(&v767);
																							if v768 {
																								v770 = i3073ac352c26eb69(cx, fp.wrapping_add(37376), v767, a0, a1, a2, v42, v742, (-1i64 as i32));
																								v772 = bsl_r(v767, ceq_r(v770, R([vdupq_n_u32(0); 1])), v765);
																								v775 = v772;
																								break 'b197;
																							} else {
																								v775 = v765;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v776 = v775;
																							v777 = and_r(v731, v776);
																							v778 = bic_r(v731, v777);
																							v779 = bic_r(v778, v718);
																							v780 = any(&v779);
																							if v780 {
																								v782 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v779, a0, a1, a2, v742, v456, a4, a5, v719);
																								v783 = bsl_r(v779, v782, v719);
																								if a3 {
																									v792 = bsl_r(v779, v782, v720);
																									v793 = orr_r(v718, v779);
																									(v786, v787, v788) = (v793, v783, v792);
																									break 'b207;
																								} else {
																									(v786, v787, v788) = (v718, v783, v720);
																									break 'b207;
																								}
																							} else {
																								(v786, v787, v788) = (v718, v719, v720);
																								break 'b207;
																							}
																						}
																						v789 = bic_r(v731, v786);
																						v790 = any(&v789);
																						if v790 {
																							v796 = v717.wrapping_add(1u32);
																							(v716, v717, v718, v719, v720) = (v789, v796, v786, v787, v788);
																							continue 'l163;
																						} else {
																							(v723, v724, v725) = (v786, v787, v788);
																							break 'b173;
																						}
																					} else {
																						(v723, v724, v725) = (v718, v719, v720);
																						break 'b173;
																					}
																				} else {
																					(v723, v724, v725) = (v718, v719, v720);
																					break 'b173;
																				}
																			}
																			v726 = bic_r(v700, v723);
																			v727 = bsl_r(v726, v712, v687);
																			(v686, v687, v688, v689, v690, v691) = (v726, v727, v712, v723, v724, v725);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v694 = bic_r(v656, v689);
															v695 = bsl_r(v694, v690, v691);
															v696 = orr_r(v689, v694);
															(v680, v681, v682) = (v696, v690, v695);
															break 'b149;
														}
													} else {
														(v680, v681, v682) = (v643, v575, v642);
														break 'b149;
													}
												}
												v683 = bic_r(v644, v680);
												v684 = any(&v683);
												if v684 {
													(v801, v802, v803, v804, v805) = (v683, 0u32, v680, v681, v682);
													'l162: loop {
														'b170: {
															v806 = any(&v801);
															if v806 {
																v815 = clt_r(splat(v802 as u32), v444);
																v816 = and_r(v801, v815);
																v817 = any(&v816);
																if v817 {
																	'b178: {
																		if ((v544 != 0u64)) {
																			{ let b = bits(&v816); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v827 = i984550b530f2202b(cx, fp.wrapping_add(37376), v816, a0, v422, v802);
																		v828 = ceq_r(v827, R([vdupq_n_u32(0); 1]));
																		v829 = v828;
																		v830 = bic_r(v816, v829);
																		v831 = any(&v830);
																		if v831 {
																			v833 = i984550b530f2202b(cx, fp.wrapping_add(37376), v830, a0, v428, v802);
																			v834 = bsl_r(v830, v833, v828);
																			v837 = v834;
																			break 'b184;
																		} else {
																			v837 = v828;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v838 = v837;
																		v839 = bic_r(v816, v838);
																		v840 = any(&v839);
																		if v840 {
																			v842 = i147d8f83b51841cb(cx, fp.wrapping_add(37376), v839, a0, a1, a2, v42, v422, v802);
																			v844 = bsl_r(v839, ceq_r(v842, R([vdupq_n_u32(0); 1])), v837);
																			v847 = v844;
																			break 'b190;
																		} else {
																			v847 = v837;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v848 = v847;
																		v849 = bic_r(v816, v848);
																		v850 = any(&v849);
																		if v850 {
																			v852 = i5e84c56e7cf29b13(cx, fp.wrapping_add(37376), v849, a0, a1, a2, v42, v802, (-1i64 as i32));
																			v854 = bsl_r(v849, ceq_r(v852, R([vdupq_n_u32(0); 1])), v847);
																			v857 = v854;
																			break 'b196;
																		} else {
																			v857 = v847;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v858 = v857;
																		v859 = and_r(v816, v858);
																		v860 = bic_r(v816, v859);
																		v861 = bic_r(v860, v803);
																		v862 = any(&v861);
																		if v862 {
																			v864 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v861, a0, a1, a2, splat(v802 as u32), v456, a4, a5, v804);
																			v865 = bsl_r(v861, v864, v804);
																			if a3 {
																				v874 = bsl_r(v861, v864, v805);
																				v875 = orr_r(v803, v861);
																				(v868, v869, v870) = (v875, v865, v874);
																				break 'b204;
																			} else {
																				(v868, v869, v870) = (v803, v865, v805);
																				break 'b204;
																			}
																		} else {
																			(v868, v869, v870) = (v803, v804, v805);
																			break 'b204;
																		}
																	}
																	v871 = bic_r(v816, v868);
																	v872 = any(&v871);
																	if v872 {
																		v878 = v802.wrapping_add(1u32);
																		(v801, v802, v803, v804, v805) = (v871, v878, v868, v869, v870);
																		continue 'l162;
																	} else {
																		(v808, v809, v810) = (v868, v869, v870);
																		break 'b170;
																	}
																} else {
																	(v808, v809, v810) = (v803, v804, v805);
																	break 'b170;
																}
															} else {
																(v808, v809, v810) = (v803, v804, v805);
																break 'b170;
															}
														}
														v811 = bic_r(v683, v808);
														v812 = bsl_r(v811, v809, v810);
														v61 = v812;
														break 'b5;
													}
												} else {
													v61 = v682;
													break 'b5;
												}
											}
										} else {
											v61 = v642;
											break 'b5;
										}
									} else {
										v61 = v576;
										break 'b5;
									}
								}
							} else {
								v61 = v475;
								break 'b5;
							}
						} else {
							v61 = v319;
							break 'b5;
						}
					}
				} else {
					v61 = v319;
					break 'b5;
				}
			} else {
				v61 = v86;
				break 'b5;
			}
		} else {
			v61 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v61;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i935a3591db2a4e9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937c3b6e478ed294(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i938c9181b47bee70(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v26: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = i357a1d577a365933(cx, fp.wrapping_add(10752), v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<1, 2>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93b53796f203b5e1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9414fed5bfea8d98(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943ef61cd2956183(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ibd0ad996606ab094(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = iac98dd85630c7184(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i96cf57ecfb5f896a(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94401c3c556f6cc9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = fla((fp as u64).wrapping_add(39680), 368);
			v20 = (fp as u64).wrapping_add(51456);
			i5b811087219a0c20(cx, fp.wrapping_add(75264), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v22 as u64); 8], &v1, 368);
			v25 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(63488), 4);
			v35 = fla((fp as u64).wrapping_add(19968), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v1, 368);
			v38 = i16ba363be5b10c8e(cx, fp.wrapping_add(32768), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i16ba363be5b10c8e(cx, fp.wrapping_add(32768), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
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

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9469ec54c943008a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i4d4e008a0b4b1234(cx, fp.wrapping_add(10240), v1, a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i946f02e9af8da297(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v21: bool;
	let mut v22: u32;
	let mut v39: bool;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: u8;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u64;
	let mut v54: u8;
	let mut v66: u32;
	let mut v60: u8;
	let mut v50: u32;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: bool;
	let mut v82: u8;
	let mut v84: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v98: u64;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: bool;
	let mut v105: u64;
	let mut v125: i64;
	let mut v129: i64;
	let mut v127: i64;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v131: bool;
	let mut v114: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v22 = ifad974beac024767(cx, fp.wrapping_add(5120), v5, a0, a1);
		if ((((v22 & 65535u32)) != 44u32)) {
			v39 = false;
			break 'b3;
		} else {
			'b6: {
				v27 = (fp as u64).wrapping_add(1536);
				ic9a1c84b0bea8351(cx, fp.wrapping_add(4096), v5, a0, a1);
				v29 = (fp as u64).wrapping_add(5632);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 24);
				v32 = (((v27.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v34 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v36 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v37 = (v34 < v36);
				if v37 {
					v43 = (((v32.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
					v45 = (((v43 as i32)) == (45i64 as i32));
					v48 = v45;
					break 'b6;
				} else {
					v48 = v37;
					break 'b6;
				}
			}
			'b11: {
				if v37 {
					'b12: {
						v53 = v32.wrapping_add(((v34 as u64)));
						v54 = (((v53 as u64)) as *const u8).read_unaligned();
						if ((((v54 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v60 = (((v53 as u64)) as *const u8).read_unaligned();
							if ((((v60 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v66 = v34;
								break 'b11;
							}
						}
					}
					v50 = v34.wrapping_add(1u32);
					v66 = v50;
					break 'b11;
				} else {
					v66 = v34;
					break 'b11;
				}
			}
			if ((v66 == v36)) {
				v39 = false;
				break 'b3;
			} else {
				'b19: {
					if v48 {
						v73 = 9223372036854775808u64;
						break 'b19;
					} else {
						v73 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v66 < v36)) {
						(v76, v77, v78, v79) = (v66, 0u64, v9, v21);
						'l22: loop {
							'b33: {
								'b28: {
									v82 = (((v32.wrapping_add(((v76 as u64))) as u64)) as *const u8).read_unaligned();
									v84 = ((v82 as u32)).wrapping_sub(48u32);
									if ((v84 > 9u32)) {
										break 'b28;
									} else {
										v98 = (v84 as u64);
										if ((v77 > v73.wrapping_sub(v98).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v105 = v77.wrapping_mul(10u64).wrapping_add(v98);
											(v107, v108, v109) = (v78, v105, v79);
											break 'b33;
										}
									}
								}
								v95 = orr_r(v78, v5);
								(v107, v108, v109) = (v95, v77, false);
								break 'b33;
							}
							v110 = bic_r(v5, v107);
							v111 = any(&v110);
							if v111 {
								v114 = if any(&v110) { v76.wrapping_add(1u32) } else { v76 };
								if v111 {
									if ((v114 < v36)) {
										(v76, v77, v78, v79) = (v114, v108, v107, v109);
										continue 'l22;
									} else {
										(v87, v88, v89) = (v107, v108, v109);
										break 'b23;
									}
								} else {
									(v87, v88, v89) = (v107, v108, v109);
									break 'b23;
								}
							} else {
								(v87, v88, v89) = (v107, v108, v109);
								break 'b23;
							}
						}
					} else {
						(v87, v88, v89) = (v9, 0u64, v21);
						break 'b23;
					}
				}
				v90 = bic_r(v5, v87);
				v91 = any(&v90);
				if v91 {
					'b34: {
						if v48 {
							v125 = (0u64.wrapping_sub(v88) as i64);
							v129 = v125;
							break 'b34;
						} else {
							v127 = (v88 as i64);
							v129 = v127;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v129);
					v131 = if any(&v90) { true } else { v89 };
					v39 = v131;
					break 'b3;
				} else {
					v39 = v89;
					break 'b3;
				}
			}
		}
	}
	return v39;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94852b9bbc277fbc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = i3da52405010071fc(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = i3da52405010071fc(cx, fp.wrapping_add(20480), v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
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
						} else {
							break 'b16;
						}
					}
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = i3da52405010071fc(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9497396e7ecca245(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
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
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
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

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i949cf866e6030abe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i01667877b2b53005(cx, fp.wrapping_add(2048), v1, a0, v17, a3, 1u32);
		v19 = lo::<1, 2>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words1(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words1(a3)[first(&v52) & 7] as u32);
					v54 = i75292d8800a24250(cx, fp.wrapping_add(2048), v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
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

