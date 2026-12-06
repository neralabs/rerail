//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094d97af1cec4e0d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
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
						v117 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v105, v54, v119);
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
					v138 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib78334173cac7cf7(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `item_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0964d17361582cba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v22: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = i058e207226ad5922(cx, fp.wrapping_add(8192), v2, a0, a1, v16);
				v19 = i7d7bc2a1d02d01ae(cx, fp.wrapping_add(8192), v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = idfa46b7559906581(cx, fp.wrapping_add(8192), v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i099831d88995c3da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<2>) {
	let mut v2: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	v2 = k;
	v128 = fla((fp as u64).wrapping_add(0), 4);
	v129 = (fp as u64).wrapping_add(0);
	v130 = a2.wrapping_sub(v129);
	v131 = add64(v128, splat64(v130 as u64));
	v12 = 0u32;
	v14 = R([vdupq_n_u32(0); 1]);
	v17 = 0i64;
	v19 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v22 = fla((fp as u64).wrapping_add(7424), 80);
	v23 = (fp as u64).wrapping_add(9984);
	i54b53900a77b4d42(cx, fp.wrapping_add(18432), v2, a0, v19);
	v25 = (fp as u64).wrapping_add(27136);
	core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(7424), iota(0), 80), [(v23 as u64); 8], &v2, 80);
	v29 = (((v23.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v23.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v23.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v35 = (((v23.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v2, splat(v33 as u32), splat(v31 as u32), a1, 0u32, splat64(v29 as u64), splat(v12 as u32), splat64(v17 as u64), splat(v12 as u32), v14, splat(v35 as u32));
	'l1: loop {
		'b6: {
			v48 = sub_r(v38, v39);
			v49 = i99da1fb202198b6d(cx, fp.wrapping_add(18432), v37, v22);
			v50 = add_r(v48, v49);
			v51 = clt_r(v40, v50);
			v52 = v41.wrapping_add(1u32);
			v55 = orr_r(v51, splat(if ((v52 == v21)) { u32::MAX } else { 0 }));
			v56 = and_r(v37, v55);
			v57 = any(&v56);
			if v57 {
				'b7: {
					sta_u8(a3, v56, and_r(cge_r(v40, v48), splat(1)));
					v61 = cne_r(lda_u8(a3, v56), R([vdupq_n_u32(0); 1]));
					v62 = v61;
					v63 = and_r(v56, v62);
					v64 = bic_r(v56, v62);
					v65 = any(&v63);
					if v65 {
						v76 = lda_u32(add64(v42, splat64(8u64 as u64)), v63);
						v77 = bsl_r(v63, v76, v43);
						v80 = i15b1498c3964b0ec(cx, fp.wrapping_add(19968), v63, v42, 0u32, sub_r(add_r(v77, v40), v48), splat(1u32 as u32), 0u64);
						v82 = bsl_w(v63, v80, v44);
						v84 = bsl_r(v63, (lo::<1, 2>(v82)), v45);
						(v87, v88, v89) = (v84, v77, v82);
						break 'b7;
					} else {
						(v87, v88, v89) = (v45, v43, v44);
						break 'b7;
					}
				}
				v91 = bsl_r(v64, add_r(v39, v40), v87);
				{ let v = v91; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v56, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v93 = fla((fp as u64).wrapping_add(15872), 80);
				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(7424), &v56, 80);
				v95 = orr_r(v46, v56);
				(v68, v69, v70, v71) = (v95, v88, v89, v91);
				break 'b6;
			} else {
				(v68, v69, v70, v71) = (v46, v43, v44, v45);
				break 'b6;
			}
		}
		'b10: {
			v72 = bic_r(v37, v68);
			v73 = any(&v72);
			if v73 {
				v98 = bsl_r(v72, sub_r(v40, v50), v40);
				v99 = fla((fp as u64).wrapping_add(13312), 80);
				i7de1537e5475e705(cx, fp.wrapping_add(18432), v72, splat64(a0 as u64), v47);
				v101 = fla((fp as u64).wrapping_add(27136), 80);
				cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(27136), &v72, 80);
				cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(13312), &v72, 80);
				v105 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v107 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v109 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v111 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v112 = bsl_w(v72, v105, v42);
				v113 = bsl_r(v72, v107, v39);
				v114 = bsl_r(v72, v109, v38);
				v115 = bsl_r(v72, v111, v47);
				(v118, v119, v120, v121, v122) = (v114, v113, v98, v112, v115);
				break 'b10;
			} else {
				(v118, v119, v120, v121, v122) = (v38, v39, v40, v42, v47);
				break 'b10;
			}
		}
		if v73 {
			if v73 {
				(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v72, v118, v119, v120, v52, v121, v69, v70, v71, v68, v122);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c83c17cbab2c44(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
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
	(v25, v26, v27) = (v23, v16, v7);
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
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09e7c3aaf348ac70(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v25);
	v27 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v0, splat(a3 as u32));
	return ;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09f2383f1835f7bb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(38400), v5);
	v53 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(38400), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(38400), v5, v56);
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
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(26624);
				ic274448fc5f9cce2(cx, fp.wrapping_add(38400), v99, v50, v64, v67, false);
				v105 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v105 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				v109 = (((v103.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i66e97e4abdc83e73(cx, fp.wrapping_add(38400), v99, v50, v111);
				v113 = (fp as u64).wrapping_add(35328);
				i2aad52c6f8475174(cx, fp.wrapping_add(38400), v99, v112, v109);
				v115 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				v118 = (((v113.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v120 = (((v113.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = i66e97e4abdc83e73(cx, fp.wrapping_add(38400), v99, v50, v121);
				v123 = i22d6b2c1913f45ee(cx, fp.wrapping_add(38400), v99, v102, v109, v90);
				v125 = add_r(splat(v120 as u32), mul_r(splat(4u32 as u32), v123));
				stg_u32_o((0u64.wrapping_add((v118 as u64))) as *mut u8, v125, 1, v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a28a240d717ae6e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(39424), v6);
	v54 = (fp as u64).wrapping_add(56320);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(39424), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(39424), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (fp as u64).wrapping_add(20992);
			v121 = (fp as u64).wrapping_add(27648);
			ic274448fc5f9cce2(cx, fp.wrapping_add(39424), v6, v51, v65, v68, true);
			v123 = (fp as u64).wrapping_add(58880);
			core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			core::ptr::copy((v121 as u64) as *const u8, (v120 as u64) as *mut u8, 208);
			v127 = (((v121.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v128 = (fp as u64).wrapping_add(34304);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v6, v51, v130);
			v132 = (fp as u64).wrapping_add(36352);
			i2aad52c6f8475174(cx, fp.wrapping_add(39424), v6, v131, v127);
			v134 = (fp as u64).wrapping_add(42496);
			core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
			core::ptr::copy((v132 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v6, v51, v137);
			i313eb292bbb11cf7(cx, fp.wrapping_add(39424), v6, v120, v128, v138, v77, a30, a31, a27);
			return ;
		}
	}
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a621a7e74983611(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v119: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v238: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v195: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v298: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v758: u64;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v377: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v801: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v379: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v803: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v815: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v877: bool;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v640: R<1>;
	let mut v657: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v853: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v879: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v676: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v539: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v678: R<2>;
	let mut v896: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v492: bool;
	let mut v748: R<1>;
	let mut v937: R<1>;
	let mut v941: R<2>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v898: R<1>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v903: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v953: R<1>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v536: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(a2, splat(0u32 as u32));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v45), 1);
		v49 = add_r(a2, splat(4u32 as u32));
		v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(8u32 as u32));
		v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(12u32 as u32));
		v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(16u32 as u32));
		v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(24u32 as u32));
		v68 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(32u32 as u32));
		v72 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(40u32 as u32));
		v76 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = ceq_r(v48, splat(1u32 as u32));
		v78 = ceq_r(v48, splat(3u32 as u32));
		v80 = orr_r(v77, v78);
		v81 = and_r(v7, v80);
		v82 = any(&v81);
		if v82 {
			v85 = ceq_r(v52, splat(0u32 as u32));
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v86);
			v88 = any(&v87);
			if v88 {
				v98 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v99 = cat_w(v52, R([vdupq_n_u32(0); 1]));
				v101 = lo::<1, 2>(bsl_w(v87, { let w0 = l64(v98); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v102 = add64(v98, splat64(63u64 as u64));
				v104 = add64(bsl_w(v87, { let w0 = l64(v102); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v107 = lt64(v104, cat_w(v56, R([vdupq_n_u32(0); 1])));
				v108 = bic_r(v87, v107);
				v110 = bsl_r(v108, v56, (lo::<1, 2>(v104)));
				(v113, v114, v115, v116, v117, v118) = (v87, v101, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v113);
						if v119 {
							v126 = clt_r(v114, v110);
							v127 = and_r(v113, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i1260fca8b0f087d0(cx, fp.wrapping_add(20480), v127, splat64(a0 as u64), a3, v114);
									v132 = v131;
									v134 = sub64(v132, v68);
									v135 = v78;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v72)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v72, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v154 = bsl_w(v136, add64(v150, shr64(v143, (16u64 as u32) % 64)), v115);
										v156 = sub64(v134, v154);
										v159 = bsl_w(v136, sub64(v156, v76), v134);
										(v162, v163) = (v159, v154);
										break 'b25;
									} else {
										(v162, v163) = (v134, v115);
										break 'b25;
									}
								}
								v165 = mul64(cat_w(v114, R([vdupq_n_u32(0); 1])), v99);
								v167 = ge64(v165, add64(v98, splat64(64u64 as u64)));
								v171 = orr_r(v167, ge64(v98, add64(v165, v99)));
								v172 = and_r(v127, v171);
								v173 = bsl_w(v172, splat64(0u64 as u64), v116);
								v174 = bic_r(v127, v172);
								v176 = ge64(v165, v98);
								v177 = and_r(v174, v176);
								v178 = bic_r(v174, v176);
								v183 = bsl_w(v177, shlv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v165, v98))), R([vdupq_n_u32(0); 1]))), splat(63))), v117);
								v188 = bsl_w(v178, shrv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v98, v165))), R([vdupq_n_u32(0); 1]))), splat(63))), v183);
								v189 = bsl_w(v174, v188, v173);
								v191 = bsl_w(v127, orr_r(v118, v189), v118);
								v192 = bic_r(v127, v86);
								v193 = any(&v192);
								if v193 {
									v195 = add_r(v114, splat(1u32 as u32));
									(v113, v114, v115, v116, v117, v118) = (v192, v195, v163, v189, v188, v191);
									continue 'l6;
								} else {
									v121 = v191;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v87, v121, splat64(0u64 as u64));
					v123 = orr_r(v86, v87);
					(v91, v92, v93) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v91, v92, v93) = (v86, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v94 = bic_r(v7, v91);
		v95 = any(&v94);
		if v95 {
			'b18: {
				v199 = ceq_r(v48, splat(2u32 as u32));
				v200 = and_r(v94, v199);
				v201 = any(&v200);
				if v201 {
					v207 = ceq_r(a4, splat(0u32 as u32));
					v208 = bic_r(v200, v207);
					v209 = bsl_r(v208, v60, v52);
					v211 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v212 = cat_w(v209, R([vdupq_n_u32(0); 1]));
					v214 = lo::<1, 2>(bsl_w(v200, { let w0 = l64(v211); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v215 = add64(v211, splat64(63u64 as u64));
					v217 = add64(bsl_w(v200, { let w0 = l64(v215); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v220 = lt64(v217, cat_w(v64, R([vdupq_n_u32(0); 1])));
					v221 = bic_r(v200, v220);
					v223 = bsl_r(v221, v64, (lo::<1, 2>(v217)));
					(v232, v233, v234, v235, v236, v237) = (v200, v214, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v92);
					'l17: loop {
						'b28: {
							v238 = any(&v232);
							if v238 {
								v246 = clt_r(v233, v223);
								v247 = and_r(v232, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = i68998c5045d44733(cx, fp.wrapping_add(20480), v247, splat64(a0 as u64), a3, v233);
										v252 = and_r(v247, v207);
										v253 = bic_r(v247, v207);
										v254 = any(&v252);
										if v254 {
											v257 = i2e509071fa4b4bf1(cx, fp.wrapping_add(20480), v252, a0, a3, v251);
											v258 = v257;
											v261 = bsl_w(v252, sub64(v258, v68), v234);
											v264 = v261;
											break 'b38;
										} else {
											v264 = v234;
											break 'b38;
										}
									}
									v266 = bsl_w(v253, cat_w(v251, R([vdupq_n_u32(0); 1])), v264);
									v268 = mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), v212);
									v270 = ge64(v268, add64(v211, splat64(64u64 as u64)));
									v274 = orr_r(v270, ge64(v211, add64(v268, v212)));
									v275 = and_r(v247, v274);
									v276 = bsl_w(v275, splat64(0u64 as u64), v235);
									v277 = bic_r(v247, v275);
									v279 = ge64(v268, v211);
									v280 = and_r(v277, v279);
									v281 = bic_r(v277, v279);
									v286 = bsl_w(v280, shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v211))), R([vdupq_n_u32(0); 1]))), splat(63))), v236);
									v291 = bsl_w(v281, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v211, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v286);
									v292 = bsl_w(v277, v291, v276);
									v294 = bsl_w(v247, orr_r(v237, v292), v237);
									v295 = bic_r(v247, v91);
									v296 = any(&v295);
									if v296 {
										v298 = add_r(v233, splat(1u32 as u32));
										(v232, v233, v234, v235, v236, v237) = (v295, v298, v266, v292, v291, v294);
										continue 'l17;
									} else {
										v240 = v294;
										break 'b28;
									}
								} else {
									v240 = v237;
									break 'b28;
								}
							} else {
								v240 = v237;
								break 'b28;
							}
						}
						v241 = bic_r(v200, v91);
						v242 = bsl_w(v241, v240, v93);
						v243 = orr_r(v91, v241);
						(v226, v227, v228) = (v243, v240, v242);
						break 'b18;
					}
				} else {
					(v226, v227, v228) = (v91, v92, v93);
					break 'b18;
				}
			}
			v229 = bic_r(v94, v226);
			v230 = any(&v229);
			if v230 {
				'b37: {
					v302 = ceq_r(v48, splat(4u32 as u32));
					v303 = and_r(v229, v302);
					v304 = any(&v303);
					if v304 {
						'b40: {
							v308 = ceq_r(a4, splat(0u32 as u32));
							v309 = and_r(v303, v308);
							v310 = any(&v309);
							if v310 {
								v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v329, v330, v331) = (v309, v64, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v332 = any(&v329);
										if v332 {
											v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
											v339 = and_r(v329, v338);
											v340 = any(&v339);
											if v340 {
												v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
												v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
												v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
												v351 = add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32));
												v354 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v339, v351), 1);
												v356 = ge64(v320, v354);
												v357 = and_r(v339, v356);
												v358 = bic_r(v339, v356);
												v359 = bsl_r(v357, v344, v331);
												v360 = bsl_r(v358, v344, v330);
												v361 = bic_r(v339, v226);
												(v329, v330, v331) = (v361, v360, v359);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v334 = bic_r(v309, v226);
									(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v334, v331, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v227);
									'l59: loop {
										'b76: {
											v377 = any(&v364);
											if v377 {
												v384 = clt_r(v365, v64);
												v385 = and_r(v364, v384);
												v386 = any(&v385);
												if v386 {
													'b96: {
														v390 = lda_u32(add64(a3, splat64(24u64 as u64)), v385);
														v392 = lda_u32(add64(a3, splat64(28u64 as u64)), v385);
														v394 = add_r(v390, mul_r(v365, v392));
														v395 = add_r(v394, splat(48u32 as u32));
														v398 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v385, v395), 1);
														v399 = add64(v320, splat64(64u64 as u64));
														v401 = ge64(v398, v399);
														v402 = and_r(v385, v401);
														v403 = orr_r(v366, v402);
														v404 = bic_r(v385, v403);
														v405 = bic_r(v404, v226);
														v406 = any(&v405);
														if v406 {
															v411 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v394), 1);
															v412 = add_r(v394, splat(8u32 as u32));
															v415 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v412), 1);
															v416 = v415;
															v417 = v411;
															v418 = sub64(v416, v417);
															v419 = { let w0 = l64(v418); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v421 = bsl_r(v405, (lo::<1, 2>(v419)), v367);
															v423 = bsl_r(v405, sub_r(splat(64u32 as u32), v421), v368);
															v424 = mul_r(v365, splat(128u32 as u32));
															v425 = sub_r(v56, v424);
															v427 = clt_r(splat(128u32 as u32), v425);
															v428 = and_r(v405, v427);
															v429 = bic_r(v405, v427);
															v431 = bsl_r(v429, v425, bsl_r(v428, splat(128u32 as u32), v369));
															v432 = bsl_r(v405, v431, v370);
															v434 = ceq_r(v423, splat(0u32 as u32));
															v435 = and_r(v405, v434);
															v436 = bic_r(v405, v403);
															v437 = bic_r(v436, v435);
															v438 = bic_r(v437, v226);
															v439 = any(&v438);
															if v439 {
																'b108: {
																	v454 = ge64(v398, v320);
																	v455 = and_r(v438, v454);
																	v456 = bic_r(v438, v454);
																	v457 = bsl_r(v455, splat(0u32 as u32), v371);
																	v458 = any(&v456);
																	if v458 {
																		v461 = sub64(v320, v398);
																		v462 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																		v465 = bsl_r(v456, (lo::<1, 2>(bsl_w(v456, { let w0 = l64(v461); let w1 = l64(v462); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v457);
																		v468 = v465;
																		break 'b108;
																	} else {
																		v468 = v457;
																		break 'b108;
																	}
																}
																v469 = add64(v320, splat64(63u64 as u64));
																v470 = sub64(v469, v398);
																v471 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																v474 = add_r((lo::<1, 2>(bsl_w(v438, { let w0 = l64(v470); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v476 = clt_r(v432, v474);
																v477 = and_r(v438, v476);
																v478 = bic_r(v438, v476);
																v480 = bsl_r(v478, v474, bsl_r(v477, v432, v372));
																v481 = bsl_r(v438, v480, v373);
																v483 = lt64(v469, v398);
																v484 = and_r(v438, v483);
																v485 = bsl_r(v484, splat(0u32 as u32), v481);
																(v487, v488, v489, v490, v491) = (v438, v468, v374, v375, v376);
																'l114: loop {
																	v492 = any(&v487);
																	if v492 {
																		v495 = clt_r(v488, v485);
																		v496 = and_r(v487, v495);
																		v497 = any(&v496);
																		if v497 {
																			v501 = i1260fca8b0f087d0(cx, fp.wrapping_add(20480), v496, splat64(a0 as u64), a3, add_r(v424, v488));
																			v503 = sub64(v501, v417);
																			v506 = add64(v398, mul64(cat_w(v488, R([vdupq_n_u32(0); 1])), v471));
																			v507 = ge64(v506, v399);
																			v511 = orr_r(v507, ge64(v320, add64(v506, v471)));
																			v512 = and_r(v496, v511);
																			v513 = bsl_w(v512, splat64(0u64 as u64), v489);
																			v514 = bic_r(v496, v512);
																			v516 = ge64(v506, v320);
																			v517 = and_r(v514, v516);
																			v518 = bic_r(v514, v516);
																			v523 = bsl_w(v517, shlv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v506, v320))), R([vdupq_n_u32(0); 1]))), splat(63))), v490);
																			v528 = bsl_w(v518, shrv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v506))), R([vdupq_n_u32(0); 1]))), splat(63))), v523);
																			v529 = bsl_w(v514, v528, v513);
																			v531 = bsl_w(v496, orr_r(v491, v529), v491);
																			v532 = bic_r(v496, v226);
																			v533 = any(&v532);
																			if v533 {
																				v536 = add_r(v488, splat(1u32 as u32));
																				(v487, v488, v489, v490, v491) = (v532, v536, v529, v528, v531);
																				continue 'l114;
																			} else {
																				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v529, v528, v531);
																				break 'b96;
																			}
																		} else {
																			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																			break 'b96;
																		}
																	} else {
																		(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																		break 'b96;
																	}
																}
															} else {
																(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v371, v372, v373, v374, v375, v376);
																break 'b96;
															}
														} else {
															(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v367, v368, v369, v370, v371, v372, v373, v374, v375, v376);
															break 'b96;
														}
													}
													if v406 {
														v539 = add_r(v365, splat(1u32 as u32));
														(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v405, v539, v403, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451);
														continue 'l59;
													} else {
														v379 = v451;
														break 'b76;
													}
												} else {
													v379 = v376;
													break 'b76;
												}
											} else {
												v379 = v376;
												break 'b76;
											}
										}
										v380 = bsl_w(v334, v379, v228);
										v381 = orr_r(v226, v334);
										(v323, v324, v325) = (v381, v379, v380);
										break 'b40;
									}
								}
							} else {
								(v323, v324, v325) = (v226, v227, v228);
								break 'b40;
							}
						}
						v326 = bic_r(v303, v323);
						v327 = any(&v326);
						if v327 {
							'b61: {
								v543 = cgt_r(v52, splat(0u32 as u32));
								v544 = and_r(v326, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v64, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v324);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v603 = add_r(v599, mul_r(v584, v601));
												v606 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v603), 1);
												v607 = v606;
												v609 = sub64(v607, v68);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v323);
												v637 = any(&v636);
												if v637 {
													v640 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v636, v640, v633, v632, v635);
													continue 'l60;
												} else {
													v564 = v635;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v324;
									break 'b61;
								}
							}
							v565 = cat_w(v64, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v52, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v326, v576);
							v578 = bsl_w(v577, v564, v325);
							v579 = orr_r(v323, v577);
							v580 = bic_r(v326, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v644 = lt64(v571, v573);
									v645 = and_r(v580, v644);
									v646 = bic_r(v580, v644);
									v647 = any(&v645);
									if v647 {
										v650 = sub64(v573, v571);
										v651 = cat_w(v60, R([vdupq_n_u32(0); 1]));
										v653 = lo::<1, 2>(bsl_w(v645, { let w0 = l64(v650); let w1 = l64(v651); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v656 = v653;
										break 'b89;
									} else {
										v656 = splat(v16 as u32);
										break 'b89;
									}
								}
								v657 = bsl_r(v646, splat(0u32 as u32), v656);
								v659 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v660 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v663 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v659); let w1 = l64(v660); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v665 = clt_r(v64, v663);
								v666 = bic_r(v580, v665);
								v667 = bsl_r(v666, v663, v64);
								(v669, v670, v671, v672, v673, v674, v675) = (v580, v657, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v676 = any(&v669);
										if v676 {
											v683 = clt_r(v670, v667);
											v684 = and_r(v669, v683);
											v685 = any(&v684);
											if v685 {
												v689 = lda_u32(add64(a3, splat64(24u64 as u64)), v684);
												v691 = lda_u32(add64(a3, splat64(28u64 as u64)), v684);
												v693 = add_r(v689, mul_r(v670, v691));
												v694 = add_r(v693, splat(8u32 as u32));
												v697 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v694), 1);
												v698 = v697;
												v701 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v693), 1);
												v703 = sub64(v698, v701);
												v704 = { let w0 = l64(v703); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v706 = bsl_r(v684, (lo::<1, 2>(v704)), v671);
												v708 = bsl_r(v684, sub_r(splat(64u32 as u32), v706), v672);
												v709 = add_r(v693, splat(48u32 as u32));
												v712 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v709), 1);
												v713 = shl64(v712, (7u64 as u32) % 64);
												v715 = orr_r(v713, cat_w(v708, R([vdupq_n_u32(0); 1])));
												v718 = add64(v571, mul64(cat_w(v670, R([vdupq_n_u32(0); 1])), v660));
												v719 = ge64(v718, v574);
												v723 = orr_r(v719, ge64(v573, add64(v718, v660)));
												v724 = and_r(v684, v723);
												v725 = bsl_w(v724, splat64(0u64 as u64), v673);
												v726 = bic_r(v684, v724);
												v728 = ge64(v718, v573);
												v729 = and_r(v726, v728);
												v730 = bic_r(v726, v728);
												v735 = bsl_w(v729, shlv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v718, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v674);
												v740 = bsl_w(v730, shrv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v718))), R([vdupq_n_u32(0); 1]))), splat(63))), v735);
												v741 = bsl_w(v726, v740, v725);
												v743 = bsl_w(v684, orr_r(v675, v741), v675);
												v744 = bic_r(v684, v579);
												v745 = any(&v744);
												if v745 {
													v748 = add_r(v670, splat(1u32 as u32));
													(v669, v670, v671, v672, v673, v674, v675) = (v744, v748, v706, v708, v741, v740, v743);
													continue 'l97;
												} else {
													v678 = v743;
													break 'b111;
												}
											} else {
												v678 = v675;
												break 'b111;
											}
										} else {
											v678 = v675;
											break 'b111;
										}
									}
									v679 = bsl_w(v580, v678, v578);
									v680 = orr_r(v579, v580);
									(v313, v314, v315) = (v680, v678, v679);
									break 'b37;
								}
							} else {
								(v313, v314, v315) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v313, v314, v315) = (v323, v324, v325);
							break 'b37;
						}
					} else {
						(v313, v314, v315) = (v226, v227, v228);
						break 'b37;
					}
				}
				v316 = bic_r(v229, v313);
				v317 = any(&v316);
				if v317 {
					'b58: {
						v752 = ceq_r(v48, splat(5u32 as u32));
						v753 = and_r(v316, v752);
						v754 = any(&v753);
						if v754 {
							'b63: {
								v758 = v40.wrapping_add(((v42 as u64)));
								v762 = add64(splat64(v758 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v44 as u32)), R([vdupq_n_u32(0); 1])));
								v764 = ceq_r(a4, splat(1u32 as u32));
								v765 = and_r(v753, v764);
								v766 = any(&v765);
								if v766 {
									v775 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v776 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v778 = lo::<1, 2>(bsl_w(v765, { let w0 = l64(v775); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v779 = add64(v775, splat64(63u64 as u64));
									v781 = add64(bsl_w(v765, { let w0 = l64(v779); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v784 = lt64(v781, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v785 = bic_r(v765, v784);
									v787 = bsl_r(v785, v64, (lo::<1, 2>(v781)));
									(v796, v797, v798, v799, v800) = (v765, v778, splat64(v25 as u64), splat64(v25 as u64), v314);
									'l62: loop {
										'b83: {
											v801 = any(&v796);
											if v801 {
												v809 = clt_r(v797, v787);
												v810 = and_r(v796, v809);
												v811 = any(&v810);
												if v811 {
													v815 = mul64(cat_w(v797, R([vdupq_n_u32(0); 1])), v776);
													v819 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v797), R([vdupq_n_u32(0); 1]))), v810);
													v820 = v819;
													v822 = sub64(v820, v68);
													v824 = ge64(v815, add64(v775, splat64(64u64 as u64)));
													v828 = orr_r(v824, ge64(v775, add64(v815, v776)));
													v829 = and_r(v810, v828);
													v830 = bsl_w(v829, splat64(0u64 as u64), v798);
													v831 = bic_r(v810, v829);
													v833 = ge64(v815, v775);
													v834 = and_r(v831, v833);
													v835 = bic_r(v831, v833);
													v840 = bsl_w(v834, shlv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v815, v775))), R([vdupq_n_u32(0); 1]))), splat(63))), v799);
													v845 = bsl_w(v835, shrv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v775, v815))), R([vdupq_n_u32(0); 1]))), splat(63))), v840);
													v846 = bsl_w(v831, v845, v830);
													v848 = bsl_w(v810, orr_r(v800, v846), v800);
													v849 = bic_r(v810, v313);
													v850 = any(&v849);
													if v850 {
														v853 = add_r(v797, splat(1u32 as u32));
														(v796, v797, v798, v799, v800) = (v849, v853, v846, v845, v848);
														continue 'l62;
													} else {
														v803 = v848;
														break 'b83;
													}
												} else {
													v803 = v800;
													break 'b83;
												}
											} else {
												v803 = v800;
												break 'b83;
											}
										}
										v804 = bic_r(v765, v313);
										v805 = bsl_w(v804, v803, v315);
										v806 = orr_r(v313, v804);
										(v790, v791, v792) = (v806, v803, v805);
										break 'b63;
									}
								} else {
									(v790, v791, v792) = (v313, v314, v315);
									break 'b63;
								}
							}
							v793 = bic_r(v753, v790);
							v794 = any(&v793);
							if v794 {
								v857 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v858 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v860 = lo::<1, 2>(bsl_w(v793, { let w0 = l64(v857); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v861 = add64(v857, splat64(63u64 as u64));
								v863 = add64(bsl_w(v793, { let w0 = l64(v861); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v866 = lt64(v863, cat_w(v56, R([vdupq_n_u32(0); 1])));
								v867 = bic_r(v793, v866);
								v869 = bsl_r(v867, v56, (lo::<1, 2>(v863)));
								(v872, v873, v874, v875, v876) = (v793, v860, splat64(v25 as u64), splat64(v25 as u64), v791);
								'l84: loop {
									'b100: {
										v877 = any(&v872);
										if v877 {
											v884 = clt_r(v873, v869);
											v885 = and_r(v872, v884);
											v886 = any(&v885);
											if v886 {
												v889 = i1260fca8b0f087d0(cx, fp.wrapping_add(20480), v885, splat64(a0 as u64), a3, v873);
												v890 = v889;
												(v893, v894, v895) = (v885, splat(0u32 as u32), v64);
												'l107: loop {
													'b119: {
														v896 = any(&v893);
														if v896 {
															v931 = clt_r(v894, v895);
															v932 = and_r(v893, v931);
															v933 = any(&v932);
															if v933 {
																v937 = R(core::array::from_fn(|r| vshlq_u32(add_r(v894, v895).0[r], vdupq_n_s32(-1))));
																v941 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v937), R([vdupq_n_u32(0); 1]))), v932);
																v944 = lt64s(v941, v890);
																v945 = and_r(v932, v944);
																v946 = bic_r(v932, v944);
																v948 = bsl_r(v945, add_r(v937, splat(1u32 as u32)), v894);
																v949 = bsl_r(v946, v937, v895);
																v950 = bic_r(v932, v790);
																(v893, v894, v895) = (v950, v948, v949);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v898 = bic_r(v885, v790);
													v900 = mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), v858);
													v901 = cat_w(v894, R([vdupq_n_u32(0); 1]));
													v903 = ge64(v900, add64(v857, splat64(64u64 as u64)));
													v907 = orr_r(v903, ge64(v857, add64(v900, v858)));
													v908 = and_r(v898, v907);
													v909 = bsl_w(v908, splat64(0u64 as u64), v874);
													v910 = bic_r(v898, v908);
													v912 = ge64(v900, v857);
													v913 = and_r(v910, v912);
													v914 = bic_r(v910, v912);
													v919 = bsl_w(v913, shlv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v900, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v875);
													v924 = bsl_w(v914, shrv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v900))), R([vdupq_n_u32(0); 1]))), splat(63))), v919);
													v925 = bsl_w(v910, v924, v909);
													v927 = bsl_w(v898, orr_r(v876, v925), v876);
													v928 = any(&v898);
													if v928 {
														v953 = add_r(v873, splat(1u32 as u32));
														(v872, v873, v874, v875, v876) = (v898, v953, v925, v924, v927);
														continue 'l84;
													} else {
														v879 = v927;
														break 'b100;
													}
												}
											} else {
												v879 = v876;
												break 'b100;
											}
										} else {
											v879 = v876;
											break 'b100;
										}
									}
									v880 = bsl_w(v793, v879, v792);
									v881 = orr_r(v790, v793);
									(v769, v770) = (v881, v880);
									break 'b58;
								}
							} else {
								(v769, v770) = (v790, v792);
								break 'b58;
							}
						} else {
							(v769, v770) = (v313, v315);
							break 'b58;
						}
					}
					v771 = bic_r(v316, v769);
					v772 = bsl_w(v771, splat64(0u64 as u64), v770);
					v204 = v772;
					break 'b13;
				} else {
					v204 = v315;
					break 'b13;
				}
			} else {
				v204 = v228;
				break 'b13;
			}
		} else {
			v204 = v93;
			break 'b13;
		}
	}
	return v204;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7cf4e841b96985(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = if603afc3fb24a7ca(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v86, v149);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aaeb77e487c1293(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v58: i64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v193: R<1>;
	let mut v195: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v228: R<2>;
	let mut v230: u64;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v257: u64;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	v8 = k;
	v58 = 0i64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(31232), v8);
	v68 = (fp as u64).wrapping_add(48128);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i1589d6829c219f01(cx, fp.wrapping_add(31232), v8, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i31c96e1c255d59d3(cx, fp.wrapping_add(31232), v8, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v8, v112);
			v114 = bic_r(v8, v113);
			v115 = any(&v114);
			if v115 {
				v118 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i66e97e4abdc83e73(cx, fp.wrapping_add(31232), v114, v65, v118);
				v121 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v122 = i66e97e4abdc83e73(cx, fp.wrapping_add(31232), v114, v65, v121);
				v124 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v126 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = i70319ef0a8819274(cx, fp.wrapping_add(31232), v114, v119, v122, v105, v124, v126);
				v128 = mul_r(splat(8u32 as u32), v105);
				v131 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(3u32 as u32))));
				v134 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v114, v131), 1);
				v135 = ceq_r(v127, splat(4294967295u32 as u32));
				v138 = orr_r(v135, ceq_r(v134, splat(268435455u32 as u32)));
				v139 = and_r(v114, v138);
				v140 = orr_r(v113, v139);
				v141 = bic_r(v114, v140);
				v142 = any(&v141);
				if v142 {
					v147 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(5u32 as u32))));
					v149 = add64(splat64(v122 as u64), cat_w(v147, R([vdupq_n_u32(0); 1])));
					v150 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v147), 1);
					v153 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(0u32 as u32))));
					v156 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v153), 1);
					v157 = mul_r(splat(8u32 as u32), v156);
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v157, splat(2u32 as u32))));
					v163 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v141, v160), 1);
					v166 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(1u32 as u32))));
					v169 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v166), 1);
					v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v157, splat(1u32 as u32))));
					v175 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v141, v172), 1);
					v177 = ceq_r(v150, splat(6u32 as u32));
					v178 = bic_r(v141, v177);
					v179 = bsl_r(v178, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
					v180 = add_r(splat(2u32 as u32), v127);
					v184 = ldg_u32_o((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v141, v180), 4);
					v185 = i02b4556c8eeca10f(cx, fp.wrapping_add(31232), v141, v65, v184);
					(v188, v189, v190) = (v141, 0u32, splat64(v58 as u64));
					'l12: loop {
						'b17: {
							v191 = any(&v188);
							if v191 {
								v207 = clt_r(splat(v189 as u32), v175);
								v208 = and_r(v188, v207);
								v209 = any(&v208);
								if v209 {
									'b22: {
										v212 = (fp as u64).wrapping_add(31232);
										core::ptr::copy((v65 as u64) as *const u8, (v212 as u64) as *mut u8, 176);
										v214 = i195719816d06ee6a(cx, fp.wrapping_add(40960), v208, v212, v163, v169);
										v215 = fla((fp as u64).wrapping_add(37632), 80);
										i3291427a7694ae4b(cx, fp.wrapping_add(40960), v208, v212, v214);
										v217 = fla((fp as u64).wrapping_add(49664), 80);
										cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v208, 80);
										v219 = i151aedc7069fe6e7(cx, fp.wrapping_add(40960), v208, v215, v169, splat(v189 as u32));
										v220 = bsl_w(v208, v219, v190);
										v221 = v189.wrapping_add(1u32);
										v223 = clt_r(splat(v221 as u32), v175);
										v224 = and_r(v208, v223);
										v225 = any(&v224);
										if v225 {
											v228 = fla((fp as u64).wrapping_add(23296), 128);
											v230 = ((v189 as u64)).wrapping_mul(8u64);
											stj_u64(v224, v220, |j| (((fp as u64).wrapping_add(23296).wrapping_add((v230 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
											break 'b22;
										} else {
											break 'b22;
										}
									}
									v235 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v179.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v238 = and_r(v235, ceq_r(splat(v221 as u32), v175));
									v239 = and_r(v208, v238);
									v242 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(2u32 as u32))));
									v245 = ld_u32(base_on(&v239, 0u64.wrapping_add((v122 as u64))), ix_on(v239, v242), 1);
									i85863e8d580394d4(cx, fp.wrapping_add(31232), v208, v185, v134, splat(v189 as u32), bsl_w(v239, cat_w(sub_r(splat(4294967295u32 as u32), v245), R([vdupq_n_u32(0); 1])), v220));
									v250 = bic_r(v208, v140);
									v251 = any(&v250);
									if v251 {
										(v188, v189, v190) = (v250, v221, v220);
										continue 'l12;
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
						v193 = v179;
						v195 = lda_u64_o(add64(v185, splat64(600u64 as u64)), v141);
						v200 = add64(v185, add64(v195, cat_w(mul_r(splat(4u32 as u32), v134), R([vdupq_n_u32(0); 1]))));
						v201 = v193;
						sta_u32_o(v200, v141, v201);
						ief6b1e4552bde523(cx, fp.wrapping_add(32768), v141, v185, v134, v201);
						if ((v126 != 4u32)) {
							return ;
						} else {
							if v142 {
								v257 = (fp as u64).wrapping_add(27392);
								v258 = v79.wrapping_add(40u64);
								v259 = (((v258 as u64)) as *const u32).read_unaligned();
								v260 = i66e97e4abdc83e73(cx, fp.wrapping_add(31232), v141, v65, v259);
								v261 = (fp as u64).wrapping_add(28928);
								i084f30362d0bc79a(cx, fp.wrapping_add(31232), v141, v79, v122, v260, 2u32, v124, v126);
								v263 = (fp as u64).wrapping_add(34304);
								core::ptr::copy((v263 as u64) as *const u8, (v261 as u64) as *mut u8, 48);
								core::ptr::copy((v261 as u64) as *const u8, (v257 as u64) as *mut u8, 48);
								v266 = (((v258 as u64)) as *const u32).read_unaligned();
								v267 = i66e97e4abdc83e73(cx, fp.wrapping_add(31232), v141, v65, v266);
								v268 = fla((fp as u64).wrapping_add(23296), 128);
								v269 = sub_r(v175, splat(1u32 as u32));
								v270 = R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								ia157b3babc509420(cx, fp.wrapping_add(31232), v141, v65, v119, v257, v267, v127, v268, v269, splat(if true { u32::MAX } else { 0 }), orr_r(v270, add_r(v134, splat(1u32 as u32))));
								v275 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v179.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v276 = bic_r(v141, v275);
								{ let i = words1(v147); stj_u32(v141, bsl_r(v276, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v280 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v179.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v281 = and_r(v141, v280);
								v282 = any(&v281);
								if v282 {
									v285 = (((v258 as u64)) as *const u32).read_unaligned();
									v286 = i66e97e4abdc83e73(cx, fp.wrapping_add(31232), v281, v65, v285);
									v288 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									i25ad592ee0eb10be(cx, fp.wrapping_add(31232), v281, splat64(v286 as u64), splat(v288 as u32), v127, v185, v134);
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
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
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0abb29984ba40174(cx: Cx) {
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
	i837161fae22afbf8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0abed34770718b71(cx: Cx) {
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
	i04aca37c97a15a18(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ac7fc0817496d3d(cx: Cx) {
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
	i5b48045749349da6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

