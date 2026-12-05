//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1c93497b91bf333(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v130 = i861d7e7d8bb1c15a(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1dc3c2f69d2760f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v1 = k;
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(v10, a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v22 = add_r(splat(48u32 as u32), v10);
					v25 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
					v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
					v31 = bsl_w(v18, orr_r(v11, shlv64(v26, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v10), R([vdupq_n_u32(0); 1]))), splat(63)))), v11);
					if v19 {
						v35 = bsl_r(v18, add_r(v10, splat(1u32 as u32)), v10);
						(v9, v10, v11) = (v18, v35, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1e16c08a3989fda(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ia7a532697c0c6a0e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = ic788c18f47903a19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	{ let i = words1(v89); stj_u32(v2, bsl_r(v93, splat(4294967295u32 as u32), v36), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1ea1a5cfee894fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i87967a047026487a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25c4e65c3a33c9a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v57: u32;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v102: bool;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v156: R<2>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v131: R<2>;
	let mut v163: bool;
	let mut v157: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v252: R<1>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v207: R<2>;
	let mut v195: R<2>;
	let mut v213: bool;
	let mut v208: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: R<2>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a4)[first(&v4) & 7] as u64);
		v21 = eq64(a4, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = fla((cx.fp as u64).wrapping_add(1280), 24);
			{ let i = words1(iota(0)); stj_u64(v4, a0, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v28 = fla((cx.fp as u64).wrapping_add(1288), 24);
			{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64).wrapping_add(1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(1292), 24);
			{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64).wrapping_add(1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(1296), 24);
			{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v34 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v26);
			v37 = cne_r(v34, splat(1u32 as u32));
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				'b9: {
					v46 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v39, v26);
					v47 = v46;
					v48 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v39, v26);
					if v40 {
						v51 = 0u32;
						'l8: loop {
							v52 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v39, v26);
							if v40 {
								v57 = v51.wrapping_add(1u32);
								if v40 {
									if ((v57 < 256u32)) {
										v51 = v57;
										continue 'l8;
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
					} else {
						break 'b9;
					}
				}
				'b17: {
					if v40 {
						v65 = 0u32;
						'l16: loop {
							v66 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v39, v26);
							if v40 {
								v79 = v65.wrapping_add(1u32);
								if v40 {
									if ((v79 < 256u32)) {
										v65 = v79;
										continue 'l16;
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
					} else {
						break 'b17;
					}
				}
				v68 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v39, v26);
				v69 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v39, v71);
				v73 = orr_r(v38, v72);
				v74 = bic_r(v39, v73);
				v75 = any(&v74);
				if v75 {
					'b31: {
						v88 = ceq_r(v47, splat(0u32 as u32));
						v89 = and_r(v74, v88);
						v90 = bic_r(v74, v88);
						v91 = any(&v89);
						if v91 {
							(v99, v100, v101) = (v89, splat64(0u64 as u64), splat64(0u64 as u64));
							'l30: loop {
								v102 = any(&v99);
								if v102 {
									v104 = lt64(v100, v68);
									v105 = v104;
									v106 = and_r(v99, v105);
									v107 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v109 = and_r(v104, v107);
									v110 = and_r(v99, v109);
									v111 = any(&v110);
									if v111 {
										v114 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, v26);
										v116 = shr64(v114, (1u64 as u32) % 64);
										v120 = eor_r(v116, sub64(R([vdupq_n_u32(0); 2]), and_r(v114, splat64(1u64 as u64))));
										v121 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, v26);
										v123 = eq64(v120, a3);
										v124 = and_r(v110, v123);
										v125 = bsl_w(v124, v121, v101);
										v126 = bic_r(v110, v73);
										v127 = any(&v126);
										if v127 {
											v131 = bsl_w(v126, add64(v100, splat64(1u64 as u64)), v100);
											(v99, v100, v101) = (v126, v131, v125);
											continue 'l30;
										} else {
											v96 = v125;
											break 'b31;
										}
									} else {
										v96 = v101;
										break 'b31;
									}
								} else {
									v96 = v101;
									break 'b31;
								}
							}
						} else {
							v96 = splat64(0u64 as u64);
							break 'b31;
						}
					}
					'b40: {
						v97 = any(&v90);
						if v97 {
							'b44: {
								v135 = ceq_r(v47, splat(1u32 as u32));
								v136 = and_r(v90, v135);
								v137 = bic_r(v90, v135);
								v138 = any(&v136);
								if v138 {
									v146 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v136, v26);
									v148 = shr64(v146, (1u64 as u32) % 64);
									v153 = eor_r(v148, sub64(R([vdupq_n_u32(0); 2]), and_r(v146, splat64(1u64 as u64))));
									(v159, v160, v161, v162) = (v136, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v96);
									'l43: loop {
										v163 = any(&v159);
										if v163 {
											v165 = lt64(v160, v68);
											v166 = v165;
											v167 = and_r(v159, v166);
											v168 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v170 = and_r(v165, v168);
											v171 = and_r(v159, v170);
											v172 = any(&v171);
											if v172 {
												v175 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, v26);
												v179 = bsl_w(v171, add64(v161, v175), v161);
												v180 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, v26);
												v182 = v153;
												v187 = eq64(add64(v182, v179), a3);
												v188 = and_r(v171, v187);
												v189 = bsl_w(v188, v180, v162);
												v190 = bic_r(v171, v73);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_w(v190, add64(v160, splat64(1u64 as u64)), v160);
													(v159, v160, v161, v162) = (v190, v195, v179, v189);
													continue 'l43;
												} else {
													v156 = v189;
													break 'b44;
												}
											} else {
												v156 = v162;
												break 'b44;
											}
										} else {
											v156 = v162;
											break 'b44;
										}
									}
								} else {
									v156 = v96;
									break 'b44;
								}
							}
							v157 = any(&v137);
							if v157 {
								'b60: {
									v199 = ceq_r(v47, splat(2u32 as u32));
									v200 = and_r(v137, v199);
									v201 = bic_r(v137, v199);
									v202 = any(&v200);
									if v202 {
										(v210, v211, v212) = (v200, splat64(0u64 as u64), v156);
										'l59: loop {
											v213 = any(&v210);
											if v213 {
												v215 = lt64(v211, v68);
												v216 = v215;
												v217 = and_r(v210, v216);
												v218 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v220 = and_r(v215, v218);
												v221 = and_r(v210, v220);
												v222 = any(&v221);
												if v222 {
													v225 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v221, v26);
													v226 = v225;
													v227 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v221, v26);
													v231 = eq64(v226, a3);
													v232 = and_r(v221, v231);
													v233 = bsl_w(v232, v227, v212);
													v234 = bic_r(v221, v73);
													v235 = any(&v234);
													if v235 {
														v239 = bsl_w(v234, add64(v211, splat64(1u64 as u64)), v211);
														(v210, v211, v212) = (v234, v239, v233);
														continue 'l59;
													} else {
														v207 = v233;
														break 'b60;
													}
												} else {
													v207 = v212;
													break 'b60;
												}
											} else {
												v207 = v212;
												break 'b60;
											}
										}
									} else {
										v207 = v156;
										break 'b60;
									}
								}
								v208 = orr_r(v73, v201);
								(v141, v142) = (v208, v207);
								break 'b40;
							} else {
								(v141, v142) = (v73, v156);
								break 'b40;
							}
						} else {
							(v141, v142) = (v73, v96);
							break 'b40;
						}
					}
					v143 = bic_r(v74, v141);
					v144 = any(&v143);
					if v144 {
						v242 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v244 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
						v245 = and_r(v143, v244);
						v246 = orr_r(v141, v245);
						v247 = bic_r(v143, v246);
						v248 = any(&v247);
						if v248 {
							sta_u64(a4, v247, v142);
							v252 = bsl_r(v247, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
							v44 = v252;
							break 'b5;
						} else {
							v44 = splat(if false { u32::MAX } else { 0 });
							break 'b5;
						}
					} else {
						v44 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v44 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v44 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v42 = i795f7c03d6d93a20(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, a3, v19);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie26dd7d1eb53d9ea(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ie071c19671407830(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i20173d7e6929ab06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie29eb2d78d71bea6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ibb6da809758cb343(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a218b98d7c0402(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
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
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2aaa09841fb0879(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f8bbc2adb13f5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u32;
	let mut v116: u32;
	let mut v119: i64;
	let mut v122: i32;
	let mut v126: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: i64;
	let mut v134: i32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v141: i64;
	let mut v144: i32;
	let mut v148: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v153: bool;
	let mut v245: bool;
	let mut v100: u32;
	let mut v108: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v247: R<1>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v258: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v179: bool;
	let mut v262: R<1>;
	let mut v263: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: R<1>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v283: u32;
	let mut v284: u32;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: u64;
	let mut v296: u32;
	let mut v298: u64;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v181: R<1>;
	let mut v308: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v340: R<1>;
	let mut v341: u64;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v356: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v365: u32;
	let mut v366: u32;
	let mut v372: R<1>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: u64;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v324: R<1>;
	let mut v744: bool;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v309: u32;
	let mut v383: u64;
	let mut v384: i64;
	let mut v385: i64;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v314: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v736: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: u64;
	let mut v757: u64;
	let mut v758: u32;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v763: u64;
	let mut v764: u32;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: u64;
	let mut v774: u64;
	let mut v776: u64;
	let mut v778: u64;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v427: R<1>;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v444: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v791: R<1>;
	let mut v793: u32;
	let mut v797: u32;
	let mut v805: u64;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v818: R<1>;
	let mut v463: u64;
	let mut v456: u64;
	let mut v457: u64;
	let mut v458: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v826: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v829: u32;
	let mut v836: u32;
	let mut v844: u64;
	let mut v846: u32;
	let mut v847: u32;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v464: u64;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v694: R<1>;
	let mut v698: R<1>;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v856: R<1>;
	let mut v470: u32;
	let mut v471: bool;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v722: u32;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v481: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v483: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v522: bool;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v614: u64;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: u32;
	let mut v621: u32;
	let mut v628: u32;
	let mut v636: u64;
	let mut v639: u64;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v524: R<2>;
	let mut v585: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v648: u32;
	let mut v649: u32;
	let mut v656: u32;
	let mut v664: u64;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v547: R<1>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v550: u32;
	let mut v551: u32;
	let mut v554: u64;
	let mut v557: u64;
	let mut v561: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v672: bool;
	let mut v673: u64;
	let mut v674: u64;
	let mut v573: u64;
	let mut v566: u64;
	let mut v567: u64;
	let mut v568: u64;
	let mut v569: u64;
	let mut v571: u64;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v691: R<1>;
	let mut v576: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v581: R<1>;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(248u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v52)) {
			v72 = 0u32;
			'l3: loop {
				'b10: {
					v73 = any(&v9);
					if v73 {
						v83 = 0u32;
						'l9: loop {
							v84 = (cx.fp as u64).wrapping_add(12800);
							i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64).wrapping_add(62976);
							core::ptr::copy((v86 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
							v88 = (cx.fp as u64).wrapping_add(57856);
							core::ptr::copy((v47 as u64) as *const u8, (v88 as u64) as *mut u8, 104);
							v90 = (cx.fp as u64).wrapping_add(57904);
							v91 = (((v90 as u64)) as *const u32).read_unaligned();
							ib9fef0a108228e6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, v91.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32)));
							if v73 {
								v100 = v83.wrapping_add(1u32);
								if v73 {
									if ((v100 < 2u32)) {
										v83 = v100;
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
				if v73 {
					v108 = v72.wrapping_add(1u32);
					if v73 {
						if ((v108 < v52)) {
							v72 = v108;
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
	v76 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v77 = (v76 as u32);
	if ((v54 == 2u32)) {
		v116 = v77.wrapping_add(8u32);
		v119 = (((v116 & ((!3u32)))) as i64);
		v122 = (((a1.wrapping_add(((v116 as u64))) as u64)) as *const i32).read_unaligned();
		v126 = (v119.wrapping_add((((v122 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v150, v151, v152) = (v9, splat(0u32 as u32), v18);
		'l11: loop {
			v153 = any(&v150);
			if v153 {
				v156 = clt_r(v151, splat(v56 as u32));
				v157 = and_r(v150, v156);
				v158 = any(&v157);
				if v158 {
					v163 = add_r(add_r(splat(v126 as u32), mul_r(v151, splat(24u32 as u32))), splat(16u32 as u32));
					v166 = cat_w(and_r(v163, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v157, v163), 1);
					v173 = lo::<1, 2>(add64(v166, mul64(sx64(v169), splat64((8i64 as i64) as u64))));
					(v176, v177, v178) = (v157, splat(0u32 as u32), v152);
					'l34: loop {
						'b48: {
							v179 = any(&v176);
							if v179 {
								v186 = clt_r(v177, splat(v58 as u32));
								v187 = and_r(v176, v186);
								v188 = any(&v187);
								if v188 {
									v192 = add_r(v173, mul_r(v177, splat(64u32 as u32)));
									v193 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v193 as u64) as *mut u8, 104);
									v195 = (cx.fp as u64).wrapping_add(57896);
									v196 = (((v195 as u64)) as *const u32).read_unaligned();
									v197 = (cx.fp as u64).wrapping_add(57952);
									v198 = (((v197 as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v196 as u32), mul_r(add_r(mul_r(add_r(mul_r(v151, splat(v198 as u32)), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v205 = (cx.fp as u64).wrapping_add(68352);
									v206 = (words1(v204)[first(&v187) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
									v208 = (cx.fp as u64).wrapping_add(76800);
									core::ptr::copy((v208 as u64) as *const u8, (v205 as u64) as *mut u8, 88);
									v210 = (cx.fp as u64).wrapping_add(60416);
									i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
									v212 = (cx.fp as u64).wrapping_add(88576);
									core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 248);
									v214 = (cx.fp as u64).wrapping_add(58368);
									i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
									v216 = (cx.fp as u64).wrapping_add(86016);
									core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 64);
									v218 = (cx.fp as u64).wrapping_add(71168);
									core::ptr::copy((v214 as u64) as *const u8, (v218 as u64) as *mut u8, 64);
									v220 = (cx.fp as u64).wrapping_add(13568);
									core::ptr::copy((v218 as u64) as *const u8, (v220 as u64) as *mut u8, 64);
									v222 = (words1(v192)[first(&v187) & 7] as u32);
									v223 = (words1(v151)[first(&v187) & 7] as u32);
									v224 = (words1(v177)[first(&v187) & 7] as u32);
									v225 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, v47, v222, v220, 0u32, v223, 0u32, v224, a2);
									v227 = ceq_r(v225, R([vdupq_n_u32(0); 1]));
									v228 = and_r(v187, v227);
									v229 = orr_r(v178, v228);
									v230 = bic_r(v187, v229);
									v231 = any(&v230);
									if v231 {
										v235 = bsl_r(v230, add_r(v177, splat(1u32 as u32)), v177);
										(v176, v177, v178) = (v230, v235, v229);
										continue 'l34;
									} else {
										v181 = v229;
										break 'b48;
									}
								} else {
									v181 = v178;
									break 'b48;
								}
							} else {
								v181 = v178;
								break 'b48;
							}
						}
						v182 = bic_r(v157, v181);
						v183 = any(&v182);
						if v183 {
							v239 = bsl_r(v182, add_r(v151, splat(1u32 as u32)), v151);
							(v150, v151, v152) = (v182, v239, v181);
							continue 'l11;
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
	} else {
		v128 = v77.wrapping_add(32u32);
		v129 = (!7u32);
		v131 = (((v128 & v129)) as i64);
		v134 = (((a1.wrapping_add(((v128 as u64))) as u64)) as *const i32).read_unaligned();
		v138 = (v131.wrapping_add((((v134 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v139 = v77.wrapping_add(40u32);
		v141 = (((v139 & v129)) as i64);
		v144 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const i32).read_unaligned();
		v148 = (v141.wrapping_add((((v144 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v242, v243, v244) = (v9, splat(0u32 as u32), v18);
		'l12: loop {
			'b29: {
				v245 = any(&v242);
				if v245 {
					v252 = clt_r(v243, splat(v56 as u32));
					v253 = and_r(v242, v252);
					v254 = any(&v253);
					if v254 {
						'b52: {
							v258 = add_r(splat(v138 as u32), mul_r(v243, splat(136u32 as u32)));
							if ((v54 == 3u32)) {
								'b49: {
									v262 = add_r(splat(v52 as u32), v243);
									v263 = (cx.fp as u64).wrapping_add(13824);
									v264 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v266 = (cx.fp as u64).wrapping_add(57896);
									v267 = (((v266 as u64)) as *const u32).read_unaligned();
									v268 = (cx.fp as u64).wrapping_add(57952);
									v269 = (((v268 as u64)) as *const u32).read_unaligned();
									v275 = add_r(splat(v267 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v269 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v276 = (cx.fp as u64).wrapping_add(17920);
									v277 = (words1(v275)[first(&v253) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v277);
									v279 = (cx.fp as u64).wrapping_add(61440);
									core::ptr::copy((v279 as u64) as *const u8, (v276 as u64) as *mut u8, 88);
									v281 = add_r(splat(v56 as u32), v262);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v283 = (((v266 as u64)) as *const u32).read_unaligned();
									v284 = (((v268 as u64)) as *const u32).read_unaligned();
									v291 = add_r(add_r(splat(v283 as u32), mul_r(add_r(mul_r(add_r(mul_r(v281, splat(v284 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
									v294 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v253, v291), 1);
									v295 = (cx.fp as u64).wrapping_add(15872);
									v296 = (words1(v294)[first(&v253) & 7] as u32);
									i1f80d778df47461d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v276, v296);
									v298 = (cx.fp as u64).wrapping_add(81408);
									core::ptr::copy((v298 as u64) as *const u8, (v295 as u64) as *mut u8, 64);
									core::ptr::copy((v295 as u64) as *const u8, (v263 as u64) as *mut u8, 64);
									v301 = add_r(v258, splat(8u32 as u32));
									v302 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v302 == 5u32)) {
										v308 = 2u32;
										break 'b49;
									} else {
										v308 = 0u32;
										break 'b49;
									}
								}
								'b66: {
									v309 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v309 == 5u32)) {
										v314 = v262;
										break 'b66;
									} else {
										v314 = splat(0u32 as u32);
										break 'b66;
									}
								}
								v315 = (words1(v301)[first(&v253) & 7] as u32);
								v316 = (words1(v243)[first(&v253) & 7] as u32);
								v317 = (words1(v314)[first(&v253) & 7] as u32);
								v318 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, a1, v47, v315, v263, v308, v316, v317, 0u32, a2);
								v320 = ceq_r(v318, R([vdupq_n_u32(0); 1]));
								v321 = and_r(v253, v320);
								v322 = orr_r(v244, v321);
								v324 = v322;
								break 'b52;
							} else {
								if v254 {
									'b61: {
										v328 = (cx.fp as u64).wrapping_add(13568);
										v329 = (cx.fp as u64).wrapping_add(57856);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v331 = (cx.fp as u64).wrapping_add(57896);
										v332 = (((v331 as u64)) as *const u32).read_unaligned();
										v333 = (cx.fp as u64).wrapping_add(57952);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										v340 = add_r(splat(v332 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v334 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v341 = (cx.fp as u64).wrapping_add(68352);
										v342 = (words1(v340)[first(&v253) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v48, v342);
										v344 = (cx.fp as u64).wrapping_add(76800);
										core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
										v346 = (cx.fp as u64).wrapping_add(60416);
										i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v341, 4294967295u32);
										v348 = (cx.fp as u64).wrapping_add(88576);
										core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
										v350 = (cx.fp as u64).wrapping_add(58368);
										i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v346);
										v352 = (cx.fp as u64).wrapping_add(86016);
										core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
										v354 = (cx.fp as u64).wrapping_add(71168);
										core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
										v356 = (cx.fp as u64).wrapping_add(15616);
										core::ptr::copy((v354 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
										core::ptr::copy((v356 as u64) as *const u8, (v328 as u64) as *mut u8, 64);
										v359 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v328 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
										v361 = (cx.fp as u64).wrapping_add(19712);
										core::ptr::copy((v328 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
										v363 = (cx.fp as u64).wrapping_add(22784);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v365 = (((v331 as u64)) as *const u32).read_unaligned();
										v366 = (((v333 as u64)) as *const u32).read_unaligned();
										v372 = add_r(splat(v365 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v366 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v373 = (cx.fp as u64).wrapping_add(25600);
										v374 = (words1(v372)[first(&v253) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v374);
										v376 = (cx.fp as u64).wrapping_add(61440);
										core::ptr::copy((v376 as u64) as *const u8, (v373 as u64) as *mut u8, 88);
										core::ptr::copy((v373 as u64) as *const u8, (v363 as u64) as *mut u8, 88);
										v379 = i2d2f67535f3e3a39(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v46, v56, v243);
										v380 = (v60 > 16u32);
										if v380 {
											v383 = (cx.fp as u64).wrapping_add(22792);
											v384 = (((v383 as u64)) as *const i64).read_unaligned();
											v385 = (((v363 as u64)) as *const i64).read_unaligned();
											v387 = bsl_r(v253, splat(if ((v384 >= v385)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
											v390 = v387;
											break 'b61;
										} else {
											v390 = splat(if v380 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v391 = v390;
										v392 = and_r(v253, v391);
										v393 = (cx.fp as u64).wrapping_add(22792);
										v394 = (((base_on(&v392, (v393 as u64)) as u64)) as *const i64).read_unaligned();
										v395 = (v394 as u64);
										v396 = (((base_on(&v392, (v363 as u64)) as u64)) as *const i64).read_unaligned();
										v401 = and_r(v390, splat(if ((v395.wrapping_sub(((v396 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v402 = and_r(v253, v401);
										v403 = any(&v402);
										if v403 {
											'b77: {
												v405 = (cx.fp as u64).wrapping_add(29184);
												core::ptr::write_bytes((v405 as u64) as *mut u8, 0, 12);
												(((v405 as u64)) as *mut u32).write_unaligned(1u32);
												v408 = (cx.fp as u64).wrapping_add(29188);
												(((v408 as u64)) as *mut u32).write_unaligned(3u32);
												v410 = (cx.fp as u64).wrapping_add(29192);
												(((v410 as u64)) as *mut u32).write_unaligned(4u32);
												v412 = (cx.fp as u64).wrapping_add(29696);
												core::ptr::write_bytes((v412 as u64) as *mut u8, 0, 12);
												(((v412 as u64)) as *mut u32).write_unaligned(3u32);
												v415 = (cx.fp as u64).wrapping_add(29700);
												(((v415 as u64)) as *mut u32).write_unaligned(4u32);
												v417 = (cx.fp as u64).wrapping_add(29704);
												(((v417 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
												v420 = (((v331 as u64)) as *const u32).read_unaligned();
												v421 = (((v333 as u64)) as *const u32).read_unaligned();
												v427 = add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v428 = (cx.fp as u64).wrapping_add(40448);
												v429 = (words1(v243)[first(&v402) & 7] as u32);
												v430 = (words1(v427)[first(&v402) & 7] as u32);
												i098b251cc70f3a42(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, a0, v429, 0u32, v60, v430);
												v432 = (cx.fp as u64).wrapping_add(80896);
												core::ptr::copy((v432 as u64) as *const u8, (v428 as u64) as *mut u8, 88);
												v434 = (cx.fp as u64).wrapping_add(32512);
												i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v428, 4294967295u32);
												v436 = (cx.fp as u64).wrapping_add(73216);
												core::ptr::copy((v436 as u64) as *const u8, (v434 as u64) as *mut u8, 248);
												v438 = (cx.fp as u64).wrapping_add(30464);
												i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v434);
												v440 = (cx.fp as u64).wrapping_add(70656);
												core::ptr::copy((v440 as u64) as *const u8, (v438 as u64) as *mut u8, 64);
												v442 = (cx.fp as u64).wrapping_add(57856);
												core::ptr::copy((v438 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
												v444 = (((v442 as u64)) as *const u32).read_unaligned();
												if ((v444 == 0u32)) {
													v463 = 0u64;
													break 'b77;
												} else {
													v456 = (cx.fp as u64).wrapping_add(57904);
													v457 = (((v456 as u64)) as *const u64).read_unaligned();
													v458 = (cx.fp as u64).wrapping_add(57912);
													v459 = (((v458 as u64)) as *const u64).read_unaligned();
													v461 = 8u64.wrapping_mul(v457.wrapping_add(v459));
													v463 = v461;
													break 'b77;
												}
											}
											'b86: {
												v464 = v463.wrapping_add(128u64);
												v465 = cne_r(v379, splat(0u32 as u32));
												v466 = v465;
												v467 = and_r(v402, v466);
												v468 = any(&v467);
												if v468 {
													v470 = (words1(v243)[first(&v467) & 7] as u32);
													v471 = i1d2dbb4233aa4d2c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v467, a0, v470, v60);
													v472 = bsl_r(v467, splat(if v471 { u32::MAX } else { 0 }), v465);
													v475 = v472;
													break 'b86;
												} else {
													v475 = v465;
													break 'b86;
												}
											}
											(v477, v478, v479, v480) = (v402, splat(0u32 as u32), splat64(v464 as u64), splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v481 = any(&v477);
													if v481 {
														v488 = clt_r(v478, splat(3u32 as u32));
														v489 = and_r(v477, v488);
														v490 = any(&v489);
														if v490 {
															'b101: {
																v493 = cgt_r(v478, splat(0u32 as u32));
																v495 = and_r(v493, ceq_r(v379, splat(0u32 as u32)));
																v496 = ceq_r(v478, splat(1u32 as u32));
																v501 = orr_r(v495, and_r(and_r(v496, cne_r(v379, splat(2u32 as u32))), v475));
																v502 = and_r(v489, v501);
																v503 = bic_r(v489, v502);
																v504 = bic_r(v503, v244);
																v505 = any(&v504);
																if v505 {
																	v509 = mul64(cat_w(v478, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v511 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v504, v478), 4);
																	(v519, v520, v521) = (v504, v511, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v522 = any(&v519);
																			if v522 {
																				v532 = ld_u32((0u64.wrapping_add((v412 as u64))) as *const u8, ix_on(v519, v478), 4);
																				v534 = clt_r(v520, v532);
																				v535 = and_r(v519, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b118: {
																						core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																						v540 = (((v331 as u64)) as *const u32).read_unaligned();
																						v541 = (((v333 as u64)) as *const u32).read_unaligned();
																						v547 = add_r(splat(v540 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v541 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v520), splat(128u32 as u32)));
																						v548 = (cx.fp as u64).wrapping_add(54272);
																						v549 = (words1(v243)[first(&v535) & 7] as u32);
																						v550 = (words1(v520)[first(&v535) & 7] as u32);
																						v551 = (words1(v547)[first(&v535) & 7] as u32);
																						i098b251cc70f3a42(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, a0, v549, v550, v60, v551);
																						core::ptr::copy((v432 as u64) as *const u8, (v548 as u64) as *mut u8, 88);
																						v554 = (cx.fp as u64).wrapping_add(46336);
																						i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v548, 4294967295u32);
																						core::ptr::copy((v436 as u64) as *const u8, (v554 as u64) as *mut u8, 248);
																						v557 = (cx.fp as u64).wrapping_add(44288);
																						i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v554);
																						core::ptr::copy((v440 as u64) as *const u8, (v557 as u64) as *mut u8, 64);
																						core::ptr::copy((v557 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
																						v561 = (((v442 as u64)) as *const u32).read_unaligned();
																						if ((v561 == 0u32)) {
																							v573 = 0u64;
																							break 'b118;
																						} else {
																							v566 = (cx.fp as u64).wrapping_add(57904);
																							v567 = (((v566 as u64)) as *const u64).read_unaligned();
																							v568 = (cx.fp as u64).wrapping_add(57912);
																							v569 = (((v568 as u64)) as *const u64).read_unaligned();
																							v571 = 8u64.wrapping_mul(v567.wrapping_add(v569));
																							v573 = v571;
																							break 'b118;
																						}
																					}
																					v576 = bsl_w(v535, add64(v521, splat64(v573.wrapping_add(128u64) as u64)), v521);
																					v577 = bic_r(v535, v244);
																					v578 = any(&v577);
																					if v578 {
																						v581 = bsl_r(v577, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521) = (v577, v581, v576);
																						continue 'l100;
																					} else {
																						v524 = v576;
																						break 'b112;
																					}
																				} else {
																					v524 = v521;
																					break 'b112;
																				}
																			} else {
																				v524 = v521;
																				break 'b112;
																			}
																		}
																		v526 = lt64(v524, v479);
																		v527 = and_r(v504, v526);
																		v528 = bsl_w(v527, v524, v479);
																		v529 = bsl_r(v527, v478, v480);
																		(v514, v515) = (v528, v529);
																		break 'b101;
																	}
																} else {
																	(v514, v515) = (v479, v480);
																	break 'b101;
																}
															}
															v516 = bic_r(v489, v244);
															v517 = any(&v516);
															if v517 {
																v585 = bsl_r(v516, add_r(v478, splat(1u32 as u32)), v478);
																(v477, v478, v479, v480) = (v516, v585, v514, v515);
																continue 'l89;
															} else {
																v483 = v515;
																break 'b95;
															}
														} else {
															v483 = v480;
															break 'b95;
														}
													} else {
														v483 = v480;
														break 'b95;
													}
												}
												v484 = bic_r(v402, v244);
												v485 = any(&v484);
												if v485 {
													core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
													v589 = (((v331 as u64)) as *const u32).read_unaligned();
													v590 = (((v333 as u64)) as *const u32).read_unaligned();
													v597 = add_r(add_r(splat(v589 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v590 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32));
													v600 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v484, v597), 1);
													v601 = cne_r(v600, splat(0u32 as u32));
													v602 = clt_r(v483, splat(3u32 as u32));
													v603 = ceq_r(v483, splat(1u32 as u32));
													v609 = and_r(v602, ceq_r(and_r(and_r(v603, cne_r(v379, splat(2u32 as u32))), v601), R([vdupq_n_u32(0); 1])));
													v610 = and_r(v484, v609);
													v611 = any(&v610);
													if v611 {
														'b113: {
															v614 = (cx.fp as u64).wrapping_add(43776);
															v617 = add64(splat64(v405 as u64), mul64(cat_w(v483, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v618 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
															v620 = (((v331 as u64)) as *const u32).read_unaligned();
															v621 = (((v333 as u64)) as *const u32).read_unaligned();
															v628 = (words1(add_r(splat(v620 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v621 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v618), splat(128u32 as u32))))[first(&v610) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v48, v628);
															core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
															i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v341, 4294967295u32);
															core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
															i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v346);
															core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
															v636 = (cx.fp as u64).wrapping_add(45824);
															core::ptr::copy((v354 as u64) as *const u8, (v636 as u64) as *mut u8, 64);
															core::ptr::copy((v636 as u64) as *const u8, (v614 as u64) as *mut u8, 64);
															v639 = (cx.fp as u64).wrapping_add(47872);
															v640 = v603;
															v641 = bic_r(v610, v640);
															v642 = any(&v641);
															if v642 {
																v645 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v641, v483), 4);
																v646 = add_r(v645, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																v648 = (((v331 as u64)) as *const u32).read_unaligned();
																v649 = (((v333 as u64)) as *const u32).read_unaligned();
																v656 = (words1(add_r(splat(v648 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v649 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v646), splat(128u32 as u32))))[first(&v641) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v48, v656);
																core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
																i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v341, 4294967295u32);
																core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
																i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v346);
																core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
																v664 = (cx.fp as u64).wrapping_add(49920);
																core::ptr::copy((v354 as u64) as *const u8, (v664 as u64) as *mut u8, 64);
																v666 = bsl_w(v641, splat64(v664 as u64), splat64(v614 as u64));
																v669 = v666;
																break 'b113;
															} else {
																v669 = splat64(v614 as u64);
																break 'b113;
															}
														}
														{ let f = l64(v669); core::ptr::copy(f[first(&v610) & 7] as *const u8, (v639 as u64) as *mut u8, 64); }
														v672 = (words1(cne_r(v483, splat(1u32 as u32)))[first(&v610) & 7] != 0);
														v673 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v614, v639, v672);
														v674 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v328, v328, false);
														if ((v673 < v674)) {
															core::ptr::copy((v614 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															core::ptr::copy((v639 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
															v680 = bsl_r(v610, bsl_r(v641, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v682 = ceq_r(v483, splat(0u32 as u32));
															v683 = bic_r(v610, v682);
															v685 = bsl_r(v610, bsl_r(v683, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v686 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															v687 = bsl_r(v610, v686, splat(0u32 as u32));
															v688 = ld_u32(base_on(&v641, 0u64.wrapping_add((v405 as u64))), ix_on(v641, v483), 4);
															v691 = bsl_r(v610, bsl_r(v641, add_r(v688, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
															(v448, v449, v450, v451) = (v680, v685, v687, v691);
															break 'b73;
														} else {
															(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b73;
														}
													} else {
														(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b73;
													}
												} else {
													(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b73;
												}
											}
										} else {
											(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b73;
										}
									}
									v452 = bic_r(v253, v244);
									v453 = any(&v452);
									if v453 {
										v694 = add_r(v258, splat(0u32 as u32));
										{ let i = words1(v694); stj_u32(v452, v448, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v698 = add_r(v258, splat(4u32 as u32));
										{ let i = words1(v698); stj_u32(v452, v449, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v703 = (words1(add_r(v258, splat(8u32 as u32)))[first(&v452) & 7] as u32);
										v704 = (words1(v243)[first(&v452) & 7] as u32);
										v705 = (words1(v450)[first(&v452) & 7] as u32);
										v706 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v452, a1, v47, v703, v359, 0u32, v704, v705, 0u32, a2);
										v708 = ceq_r(v706, R([vdupq_n_u32(0); 1]));
										v709 = and_r(v452, v708);
										v710 = orr_r(v244, v709);
										v711 = bic_r(v452, v710);
										v712 = any(&v711);
										if v712 {
											'b90: {
												v715 = cne_r(v448, splat(0u32 as u32));
												v716 = v715;
												v717 = and_r(v711, v716);
												v718 = any(&v717);
												if v718 {
													v722 = (words1(add_r(v258, splat(72u32 as u32)))[first(&v717) & 7] as u32);
													v723 = (words1(v243)[first(&v717) & 7] as u32);
													v724 = (words1(v451)[first(&v717) & 7] as u32);
													v725 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v717, a1, v47, v722, v361, 0u32, v723, v724, 0u32, a2);
													v727 = bsl_r(v717, ceq_r(v725, R([vdupq_n_u32(0); 1])), v715);
													v730 = v727;
													break 'b90;
												} else {
													v730 = v715;
													break 'b90;
												}
											}
											v731 = v730;
											v732 = and_r(v711, v731);
											v733 = orr_r(v710, v732);
											v324 = v733;
											break 'b52;
										} else {
											v324 = v710;
											break 'b52;
										}
									} else {
										v324 = v244;
										break 'b52;
									}
								} else {
									v324 = v244;
									break 'b52;
								}
							}
						}
						v325 = bic_r(v253, v324);
						v326 = any(&v325);
						if v326 {
							v736 = bsl_r(v325, add_r(v243, splat(1u32 as u32)), v243);
							(v242, v243, v244) = (v325, v736, v324);
							continue 'l12;
						} else {
							v247 = v324;
							break 'b29;
						}
					} else {
						v247 = v244;
						break 'b29;
					}
				} else {
					v247 = v244;
					break 'b29;
				}
			}
			v248 = bic_r(v9, v247);
			v249 = any(&v248);
			if v249 {
				(v741, v742, v743) = (v248, splat(0u32 as u32), v247);
				'l45: loop {
					v744 = any(&v741);
					if v744 {
						v747 = clt_r(v742, splat(v52 as u32));
						v748 = and_r(v741, v747);
						v749 = any(&v748);
						if v749 {
							'b76: {
								v753 = add_r(splat(v148 as u32), mul_r(v742, splat(200u32 as u32)));
								v754 = add_r(v753, splat(8u32 as u32));
								v755 = (cx.fp as u64).wrapping_add(57856);
								core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
								v757 = (cx.fp as u64).wrapping_add(57904);
								v758 = (((v757 as u64)) as *const u32).read_unaligned();
								v759 = mul_r(splat(2u32 as u32), v742);
								v762 = add_r(splat(v758 as u32), mul_r(add_r(v759, splat(0u32 as u32)), splat(128u32 as u32)));
								v763 = (cx.fp as u64).wrapping_add(68352);
								v764 = (words1(v762)[first(&v748) & 7] as u32);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v48, v764);
								v766 = (cx.fp as u64).wrapping_add(76800);
								core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
								v768 = (cx.fp as u64).wrapping_add(60416);
								i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v763, 4294967295u32);
								v770 = (cx.fp as u64).wrapping_add(88576);
								core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
								v772 = (cx.fp as u64).wrapping_add(58368);
								i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v768);
								v774 = (cx.fp as u64).wrapping_add(86016);
								core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
								v776 = (cx.fp as u64).wrapping_add(71168);
								core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
								v778 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v776 as u64) as *const u8, (v778 as u64) as *mut u8, 64);
								v780 = (words1(v754)[first(&v748) & 7] as u32);
								v781 = (words1(v742)[first(&v748) & 7] as u32);
								v782 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v748, a1, v47, v780, v778, 1u32, v781, 0u32, 0u32, a2);
								v784 = ceq_r(v782, R([vdupq_n_u32(0); 1]));
								v785 = and_r(v748, v784);
								v786 = orr_r(v743, v785);
								v787 = bic_r(v748, v786);
								v788 = any(&v787);
								if v788 {
									v791 = add_r(v753, splat(72u32 as u32));
									core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
									v793 = (((v757 as u64)) as *const u32).read_unaligned();
									v797 = (words1(add_r(splat(v793 as u32), mul_r(add_r(v759, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v787) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v48, v797);
									core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
									i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v763, 4294967295u32);
									core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
									i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v768);
									core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
									core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
									v805 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v776 as u64) as *const u8, (v805 as u64) as *mut u8, 64);
									v807 = (words1(v791)[first(&v787) & 7] as u32);
									v808 = (words1(v742)[first(&v787) & 7] as u32);
									v809 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v787, a1, v47, v807, v805, 1u32, v808, 1u32, 0u32, a2);
									v811 = ceq_r(v809, R([vdupq_n_u32(0); 1]));
									v812 = and_r(v787, v811);
									v813 = orr_r(v786, v812);
									v814 = bic_r(v787, v813);
									v815 = any(&v814);
									if v815 {
										v822 = add_r(v753, splat(136u32 as u32));
										v824 = add_r(splat(v56.wrapping_add(v62) as u32), v742);
										core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
										v826 = (cx.fp as u64).wrapping_add(57896);
										v827 = (((v826 as u64)) as *const u32).read_unaligned();
										v828 = (cx.fp as u64).wrapping_add(57952);
										v829 = (((v828 as u64)) as *const u32).read_unaligned();
										v836 = (words1(add_r(splat(v827 as u32), mul_r(add_r(mul_r(add_r(mul_r(v824, splat(v829 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v814) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v48, v836);
										core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
										i175d3a475b5ea721(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v763, 4294967295u32);
										core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
										i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v768);
										core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
										core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
										v844 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v776 as u64) as *const u8, (v844 as u64) as *mut u8, 64);
										v846 = (words1(v822)[first(&v814) & 7] as u32);
										v847 = (words1(v824)[first(&v814) & 7] as u32);
										v848 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v814, a1, v47, v846, v844, 0u32, v847, 0u32, 0u32, a2);
										v850 = ceq_r(v848, R([vdupq_n_u32(0); 1]));
										v851 = and_r(v814, v850);
										v852 = orr_r(v813, v851);
										v818 = v852;
										break 'b76;
									} else {
										v818 = v813;
										break 'b76;
									}
								} else {
									v818 = v786;
									break 'b76;
								}
							}
							v819 = bic_r(v748, v818);
							v820 = any(&v819);
							if v820 {
								v856 = bsl_r(v819, add_r(v742, splat(1u32 as u32)), v742);
								(v741, v742, v743) = (v819, v856, v818);
								continue 'l45;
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
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie354262465c08638(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3a053cb0516126a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i1c557c925d9b2fe9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i391ab7cfffdb17e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3bb0a52dd84dcdd(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d071f89d4b4c28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3e1833746244dce(cx: Cx) {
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
	iec643dcdd0ca4194(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f82eb6d8cd273a(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v14: i32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = R([vdupq_n_u32(0); 1]);
			v14 = 0i32;
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = iecfb71a919e1592b(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v8, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v14);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v14);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

