//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b53630b6aac581d(cx: Cx) {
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
	if47a134fc1fd15e1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b5392769b9e14d0(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b77583a537568f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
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
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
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
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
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
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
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
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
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
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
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
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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

/// `cand_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b7c8aa3d14abfbe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i26d09a571e0ead81(cx, fp.wrapping_add(8192), v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = iedd6f80cf9d9fa99(cx, fp.wrapping_add(8192), v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `pl_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b861e7f12807f34(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v0: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(8192), 216);
	cpy(at((fp as u64).wrapping_add(8192), iota(0), 216), l64(a0), &v0, 176);
	v26 = lda_u64(a1, v0);
	v28 = eq64(v26, splat64(18446744073709551615u64 as u64));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, (lo::<1, 2>(v26)), splat(4294967295u32 as u32));
	v33 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	v38 = bsl_r(v36, (lo::<1, 2>(v33)), splat(4294967295u32 as u32));
	v40 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v42 = eq64(v40, splat64(18446744073709551615u64 as u64));
	v43 = bic_r(v0, v42);
	v45 = bsl_r(v43, (lo::<1, 2>(v40)), splat(4294967295u32 as u32));
	v47 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v49 = eq64(v47, splat64(18446744073709551615u64 as u64));
	v50 = bic_r(v0, v49);
	v52 = bsl_r(v50, (lo::<1, 2>(v47)), splat(4294967295u32 as u32));
	v54 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v56 = eq64(v54, splat64(18446744073709551615u64 as u64));
	v57 = bic_r(v0, v56);
	v59 = bsl_r(v57, (lo::<1, 2>(v54)), splat(4294967295u32 as u32));
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	v66 = bsl_r(v64, (lo::<1, 2>(v61)), splat(4294967295u32 as u32));
	v68 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v70 = eq64(v68, splat64(18446744073709551615u64 as u64));
	v71 = bic_r(v0, v70);
	v73 = bsl_r(v71, (lo::<1, 2>(v68)), splat(4294967295u32 as u32));
	v75 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v77 = eq64(v75, splat64(18446744073709551615u64 as u64));
	v78 = bic_r(v0, v77);
	v80 = bsl_r(v78, (lo::<1, 2>(v75)), splat(4294967295u32 as u32));
	v82 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v84 = eq64(v82, splat64(18446744073709551615u64 as u64));
	v85 = bic_r(v0, v84);
	v87 = bsl_r(v85, (lo::<1, 2>(v82)), splat(4294967295u32 as u32));
	v88 = fla((fp as u64).wrapping_add(15360), 216);
	v89 = add64(splat64(a2 as u64), v88);
	v90 = add64(v89, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(8192).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, v31, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v38, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v45, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v59, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v66, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v73, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v80, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v87, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bbc003d5d7bc7bb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i73e4cf5adc7a590f(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ic43f8030f35ccf52(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bc7d036814ac328(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: i64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v86: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: i64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: i64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v155: u64;
	v1 = k;
	v10 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 248);
	v12 = (fp as u64).wrapping_add(88);
	v13 = ((((v12 as u64)) as *const u8).read_unaligned() != 0);
	if v13 {
		v15 = v10.wrapping_add(96u64);
		v16 = (fp as u64).wrapping_add(12800);
		v17 = a1.wrapping_add(v16);
		core::ptr::copy((v15 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v20 = (fp as u64).wrapping_add(84);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (((v10 as u64)) as *const i64).read_unaligned();
			v23 = (fp as u64).wrapping_add(7936);
			v24 = (fp as u64).wrapping_add(17408);
			i1e8dd18ce32e7a9d(cx, fp.wrapping_add(14848), v1, v21, v22, v23.wrapping_sub(v24));
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v23 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v20 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					v82 = a1.wrapping_add(v81);
					core::ptr::copy((v23 as u64) as *const u8, (v82 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v86 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v86 == v31)) {
			(((v23 as u64)) as *mut u32).write_unaligned(2u32);
			v90 = (fp as u64).wrapping_add(7940);
			v91 = (fp as u64).wrapping_add(160);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			(((v90 as u64)) as *mut u32).write_unaligned(v92);
			v94 = (fp as u64).wrapping_add(7944);
			v95 = (fp as u64).wrapping_add(164);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			(((v94 as u64)) as *mut u32).write_unaligned(v96);
			v98 = (fp as u64).wrapping_add(7948);
			v99 = (fp as u64).wrapping_add(80);
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			(((v98 as u64)) as *mut u32).write_unaligned(v100);
			v102 = (fp as u64).wrapping_add(7984);
			v103 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v102 as u64)) as *mut u64).write_unaligned(v103);
			v105 = (fp as u64).wrapping_add(7992);
			v106 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (fp as u64).wrapping_add(12800);
			v109 = a1.wrapping_add(v108);
			core::ptr::copy((v23 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v112 = (((v52 as u64)) as *const u64).read_unaligned();
				v113 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v112 == v113)) {
					v116 = (((v44 as u64)) as *const u64).read_unaligned();
					v117 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v116 < v117)) {
						(((v23 as u64)) as *mut u32).write_unaligned(3u32);
						v122 = (fp as u64).wrapping_add(7940);
						v123 = (fp as u64).wrapping_add(176);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						(((v122 as u64)) as *mut u32).write_unaligned(v124);
						v126 = (fp as u64).wrapping_add(7960);
						v127 = (fp as u64).wrapping_add(24);
						v128 = (((v127 as u64)) as *const i64).read_unaligned();
						(((v126 as u64)) as *mut i64).write_unaligned(v128);
						v130 = (fp as u64).wrapping_add(7968);
						v131 = (fp as u64).wrapping_add(32);
						v132 = (((v131 as u64)) as *const i64).read_unaligned();
						(((v130 as u64)) as *mut i64).write_unaligned(v132);
						v134 = (fp as u64).wrapping_add(7976);
						v135 = (fp as u64).wrapping_add(184);
						v136 = (((v135 as u64)) as *const i64).read_unaligned();
						(((v134 as u64)) as *mut i64).write_unaligned(v136);
						v138 = (fp as u64).wrapping_add(7984);
						v139 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v138 as u64)) as *mut u64).write_unaligned(v139);
						v141 = (fp as u64).wrapping_add(12800);
						v142 = a1.wrapping_add(v141);
						core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v23 as u64)) as *mut u32).write_unaligned(1u32);
			v147 = (fp as u64).wrapping_add(7940);
			v148 = (fp as u64).wrapping_add(160);
			v149 = (((v148 as u64)) as *const u32).read_unaligned();
			(((v147 as u64)) as *mut u32).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(7984);
			v152 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v151 as u64)) as *mut u64).write_unaligned(v152);
			v154 = (fp as u64).wrapping_add(12800);
			v155 = a1.wrapping_add(v154);
			core::ptr::copy((v23 as u64) as *const u8, (v155 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c56f6ea698dfd6e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i141ad6184d17b940(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				ic432955322547fbd(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				i05b3574c0e725b62(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i26ed04e7a9f3373e(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c6bf4a3ea637444(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i1a24eaf414c40895(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cad702fbca140eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v52: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v57: bool;
	let mut v73: u64;
	let mut v74: u32;
	let mut v170: bool;
	let mut v58: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v156: u32;
	let mut v92: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: bool;
	let mut v189: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v204: bool;
	let mut v205: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v210: u32;
	let mut v103: bool;
	let mut v136: u32;
	let mut v148: u32;
	let mut v105: bool;
	let mut v144: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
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
	'l4: loop {
		'b12: {
			if v16 {
				(v42, v43) = (0u32, false);
				'l11: loop {
					'b19: {
						v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v42));
						v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v50 = (v49 == 0u32);
						if v50 {
							v63 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = (v63 > 0u32);
							v67 = v64;
							break 'b19;
						} else {
							v67 = v50;
							break 'b19;
						}
					}
					'b27: {
						if ((!v67)) {
							v57 = v43;
							break 'b27;
						} else {
							v73 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
							v74 = (((v73 as u64)) as *const u32).read_unaligned();
							if ((((v74 & 4u32)) != 0u32)) {
								v57 = v43;
								break 'b27;
							} else {
								v81 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v86 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as *const u32).read_unaligned();
								v90 = (((a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v16 {
									v92 = 0u32;
									'l41: loop {
										'b49: {
											v94 = 2784u32.wrapping_add(16u32.wrapping_mul(v92));
											v98 = (((a0.wrapping_add(((v94.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v99 = (v98 == 0u32);
											if v99 {
												v111 = (((a0.wrapping_add(((v94.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v112 = (v111 > 0u32);
												v115 = v112;
												break 'b49;
											} else {
												v115 = v99;
												break 'b49;
											}
										}
										'b57: {
											if ((!v115)) {
												break 'b57;
											} else {
												'b66: {
													v121 = (((a0.wrapping_add(((v94 as u64))) as u64)) as *const u32).read_unaligned();
													v126 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v121)) as u64))) as u64)) as *const u32).read_unaligned();
													v130 = (((a0.wrapping_add(((v126.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 != a3)) {
														v136 = (((a0.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v136 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v105 = id4500dfbe5c13ec8(cx, fp.wrapping_add(3072), v2, a0, a2, v92, v90);
												if ((!v105)) {
													break 'b57;
												} else {
													v144 = (((v73 as u64)) as *const u32).read_unaligned();
													(((v73 as u64)) as *mut u32).write_unaligned(((v144 | 4u32)));
													v57 = true;
													break 'b27;
												}
											}
										}
										v103 = any(&v2);
										if v103 {
											v148 = v92.wrapping_add(1u32);
											if v103 {
												if ((v148 < a1)) {
													v92 = v148;
													continue 'l41;
												} else {
													v57 = v43;
													break 'b27;
												}
											} else {
												v57 = v43;
												break 'b27;
											}
										} else {
											v57 = v43;
											break 'b27;
										}
									}
								} else {
									v57 = v43;
									break 'b27;
								}
							}
						}
					}
					v58 = any(&v2);
					if v58 {
						v156 = v42.wrapping_add(1u32);
						if v58 {
							if ((v156 < a1)) {
								(v42, v43) = (v156, v57);
								continue 'l11;
							} else {
								v52 = v57;
								break 'b12;
							}
						} else {
							v52 = v57;
							break 'b12;
						}
					} else {
						v52 = v57;
						break 'b12;
					}
				}
			} else {
				v52 = false;
				break 'b12;
			}
		}
		'b22: {
			v53 = any(&v2);
			if v53 {
				if v52 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v53 {
				if v53 {
					if v16 {
						(v172, v173) = (0u32, false);
						'l42: loop {
							'b52: {
								v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
								v178 = a0.wrapping_add(((v175.wrapping_add(8u32) as u64)));
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								if ((((v179 & 4u32)) != 0u32)) {
									v189 = (((a0.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v189)) as u64))) as u64)) as *const u32).read_unaligned();
									v198 = (((a0.wrapping_add(((v194.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v198 == a4)) {
										v204 = true;
										break 'b52;
									} else {
										v204 = v173;
										break 'b52;
									}
								} else {
									v204 = v173;
									break 'b52;
								}
							}
							v205 = (((v178 as u64)) as *const u32).read_unaligned();
							(((v178 as u64)) as *mut u32).write_unaligned(((v205 & ((!4u32)))));
							if v53 {
								v210 = v172.wrapping_add(1u32);
								if v53 {
									if ((v210 < a1)) {
										(v172, v173) = (v210, v204);
										continue 'l42;
									} else {
										v170 = v204;
										break 'b32;
									}
								} else {
									v170 = v204;
									break 'b32;
								}
							} else {
								v170 = v204;
								break 'b32;
							}
						}
					} else {
						v170 = false;
						break 'b32;
					}
				} else {
					v170 = false;
					break 'b32;
				}
			} else {
				v170 = v15;
				break 'b32;
			}
		}
		return v170;
	}
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cc26aed70b2e789(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v65: R<1>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a2)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cdd93588a3d5a8b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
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
		v18 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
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

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d257710c2df28ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = (fp as u64).wrapping_add(38912);
			v52 = (fp as u64).wrapping_add(76288);
			i1ad986be3ef3ea2c(cx, fp.wrapping_add(57344), v48, a0, a1, a4, a6, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v51.wrapping_sub(v52));
			v55 = fla((fp as u64).wrapping_add(38912), 280);
			v56 = (l64(v55)[first(&v48) & 7] as u64);
			core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 280);
			v58 = (fp as u64).wrapping_add(48128);
			v60 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v51 as u64) as *const u8, (v60 as u64) as *mut u8, 280);
			v66 = i9eb28990b857f33b(cx, fp.wrapping_add(30720), v48, v60, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v69, v70) = (v48, v66);
			break 'b3;
		} else {
			(v69, v70) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v71 = bic_r(v2, v69);
		v72 = any(&v71);
		if v72 {
			v74 = (((v26 as u64)) as *const u32).read_unaligned();
			v78 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v74 as u32), a7), splat(1u32 as u32))));
			v81 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v71, v78), 1);
			v82 = fla((fp as u64).wrapping_add(18688), 176);
			v83 = fla((fp as u64).wrapping_add(24320), 176);
			v84 = (fp as u64).wrapping_add(24320);
			v85 = (fp as u64).wrapping_add(48640);
			i3959b3b1f2ef42e8(cx, fp.wrapping_add(30720), v71, a0, a2, v81, a3, v25, v84.wrapping_sub(v85));
			cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v71, 176);
			v92 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v81), splat(0u32 as u32))));
			v95 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v71, v92), 1);
			v96 = v95;
			v101 = i4656ce22fd0184e3(cx, fp.wrapping_add(30720), v71, splat64(a1 as u64), v82, v96, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v102 = bsl_w(v71, v101, v70);
			v105 = v102;
			break 'b6;
		} else {
			v105 = v70;
			break 'b6;
		}
	}
	return v105;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d6c040f147dd6f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = ie356d700214043d6(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dbd44ffb7156cf1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ddf67892e86e69e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v48: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v135: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v285: bool;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v202: R<1>;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v189: R<2>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v205: bool;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v314: u32;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: R<1>;
	let mut v280: u32;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v346: R<2>;
	let mut v569: u64;
	let mut v347: R<2>;
	let mut v570: u64;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v344: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v427: R<1>;
	let mut v245: u32;
	let mut v266: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v370: bool;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v372: R<1>;
	let mut v459: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: u32;
	let mut v558: R<2>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v416: R<1>;
	let mut v564: R<1>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = (l64(a0)[first(&v89) & 7] as u64);
			v95 = eq64(a0, splat64(v93 as u64));
			v96 = bic_r(v89, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (fp as u64).wrapping_add(9472);
				v101 = (fp as u64).wrapping_add(28672);
				ie716564e3b3f5738(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55, v100.wrapping_sub(v101));
				break 'b5;
			} else {
				v105 = (fp as u64).wrapping_add(9472);
				v106 = (fp as u64).wrapping_add(28672);
				ie1a9c6555e7f62c6(cx, fp.wrapping_add(17920), v89, v93, a1, a2, a3, a4, v55, v105.wrapping_sub(v106));
				break 'b5;
			}
		}
		v111 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 1]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 1]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v169 = add64(v131, add64(v155, v162));
								v171 = lt64(v169, v131);
								v172 = bic_r(v165, v171);
								v174 = bsl_w(v165, bsl_w(v172, v169, splat64(18446744073709551615u64 as u64)), v131);
								v175 = add_r(v132, splat(16u32 as u32));
								v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v175), 1);
								v180 = sx64(v178);
								v181 = add_r(v132, splat(20u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v181), 1);
								v186 = sx64(v184);
								(v202, v203, v204) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v205 = any(&v202);
										if v205 {
											v214 = clt_r(splat(v203 as u32), v115);
											v217 = and_r(v214, ceq_r(v204, splat(4294967295u32 as u32)));
											v218 = and_r(v202, v217);
											v219 = any(&v218);
											if v219 {
												'b46: {
													v222 = ic588802e38dbb1e8(cx, fp.wrapping_add(17920), v218, a0, v111, v113, splat(v203 as u32));
													v223 = add64(a0, splat64(180u64 as u64));
													v224 = lda_u32(v223, v218);
													v225 = id8d8d095ff8afe34(cx, fp.wrapping_add(25600), v218, a0, v224, v222, splat(2u32 as u32));
													v226 = eq64(v225, v180);
													v227 = v226;
													v228 = and_r(v218, v227);
													v229 = any(&v228);
													if v229 {
														v232 = lda_u32(v223, v228);
														v233 = id8d8d095ff8afe34(cx, fp.wrapping_add(25600), v228, a0, v232, v222, splat(3u32 as u32));
														v235 = bsl_r(v228, eq64(v233, v186), v226);
														v238 = v235;
														break 'b46;
													} else {
														v238 = v226;
														break 'b46;
													}
												}
												v239 = v238;
												v240 = and_r(v218, v239);
												v241 = bsl_r(v240, splat(v203 as u32), v204);
												v242 = bic_r(v218, v88);
												v243 = any(&v242);
												if v243 {
													v245 = v203.wrapping_add(1u32);
													(v202, v203, v204) = (v242, v245, v241);
													continue 'l23;
												} else {
													v207 = v241;
													break 'b36;
												}
											} else {
												v207 = v204;
												break 'b36;
											}
										} else {
											v207 = v204;
											break 'b36;
										}
									}
									v208 = bic_r(v165, v88);
									v210 = cne_r(v207, splat(4294967295u32 as u32));
									v211 = and_r(v208, v210);
									v212 = any(&v211);
									if v212 {
										'b54: {
											v248 = add_r(v48, splat(936u32 as u32));
											v250 = add_r(v248, mul_r(splat(8u32 as u32), v207));
											v252 = add64(splat64(a3 as u64), cat_w(v250, R([vdupq_n_u32(0); 1])));
											v253 = v130.wrapping_add(1u32);
											if ((v253 < 64u32)) {
												v257 = 4u32.wrapping_mul(v253);
												v258 = add_r(v116, splat(v257 as u32));
												v261 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v258), 1);
												v262 = cat_w(v261, R([vdupq_n_u32(0); 1]));
												v265 = v262;
												break 'b54;
											} else {
												v265 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v266 = i83e385296a72f8ab(cx, fp.wrapping_add(17920), v211, v265, 65536u64);
										{ let i = words1(v250); stj_u64(v211, bsl_w(v211, { let w0 = l64(v266); let w1 = l64(v155); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v269 = add_r(v48, splat(1448u32 as u32));
										v271 = add_r(v269, mul_r(splat(4u32 as u32), v207));
										v273 = add64(splat64(a3 as u64), cat_w(v271, R([vdupq_n_u32(0); 1])));
										v274 = add_r(v132, splat(28u32 as u32));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v211, v274), 1);
										{ let i = words1(v271); stj_u32(v211, v277, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v189 = v174;
										break 'b24;
									} else {
										v189 = v174;
										break 'b24;
									}
								}
							} else {
								v189 = v131;
								break 'b24;
							}
						}
						v190 = add_r(v132, splat(8u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v190), 1);
						v198 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v193)))), v132);
						v199 = bic_r(v141, v88);
						v200 = any(&v199);
						if v200 {
							v280 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v199, v280, v189, v198);
							continue 'l6;
						} else {
							v135 = v189;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v283, v284) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v285 = any(&v283);
					if v285 {
						v292 = clt_r(splat(v284 as u32), add_r(v75, splat(1u32 as u32)));
						v295 = and_r(v292, splat(if ((v284 < 64u32)) { u32::MAX } else { 0 }));
						v296 = and_r(v283, v295);
						v297 = any(&v296);
						if v297 {
							v300 = 4u32.wrapping_mul(v284);
							v301 = add_r(v116, splat(v300 as u32));
							{ let i = words1(v301); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v306 = add_r(add_r(v48, splat(680u32 as u32)), splat(v300 as u32));
							{ let i = words1(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v310 = bic_r(v296, v88);
							v311 = any(&v310);
							if v311 {
								v314 = v284.wrapping_add(1u32);
								(v283, v284) = (v310, v314);
								continue 'l14;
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
				'b33: {
					v287 = v122;
					v288 = and_r(v89, v287);
					v289 = any(&v288);
					if v289 {
						v317 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v317, 1, v288, v126);
						v321 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v321, 1, v288, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v327 = add_r(v48, splat(16u32 as u32));
					v330 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v327), 1);
					v332 = ceq_r(v330, splat(0u32 as u32));
					v333 = and_r(v89, v332);
					v334 = bic_r(v89, v332);
					v335 = any(&v333);
					if v335 {
						'b49: {
							v338 = cne_r(v63, splat(4294967295u32 as u32));
							v339 = and_r(v333, v338);
							v340 = any(&v339);
							if v340 {
								v346 = fla((fp as u64).wrapping_add(15360), 4);
								v569 = (fp as u64).wrapping_add(15360);
								v347 = fla((fp as u64).wrapping_add(15616), 4);
								v570 = (fp as u64).wrapping_add(15616);
								v348 = ib56c758dc436fdbb(cx, fp.wrapping_add(17920), v339, a0, v92, v63, v569, v570);
								v349 = cne_r(v348, splat(4294967295u32 as u32));
								v350 = v349;
								v351 = and_r(v339, v350);
								v352 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v354 = and_r(v349, cne_r(v352, splat(4294967295u32 as u32)));
								v355 = v354;
								v356 = and_r(v339, v355);
								v357 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v358 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v361 = bsl_r(v339, and_r(v354, cne_r(v357, v358)), splat(if false { u32::MAX } else { 0 }));
								v364 = v361;
								break 'b49;
							} else {
								v364 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v365 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v333, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						(v368, v369) = (v333, v364);
						'l55: loop {
							'b66: {
								v370 = any(&v368);
								if v370 {
									v378 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v379 = clt_r(v378, v115);
									v382 = and_r(v379, ceq_r(v369, R([vdupq_n_u32(0); 1])));
									v383 = and_r(v368, v382);
									v384 = any(&v383);
									if v384 {
										'b74: {
											v387 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v388 = cne_r(v387, v63);
											v389 = v388;
											v390 = and_r(v383, v389);
											v391 = any(&v390);
											if v391 {
												v394 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v395 = i592c348af5638413(cx, fp.wrapping_add(17920), v390, a0, v92, v394);
												v396 = bsl_r(v390, v395, v388);
												v399 = v396;
												break 'b74;
											} else {
												v399 = v388;
												break 'b74;
											}
										}
										'b86: {
											v400 = v399;
											v401 = and_r(v383, v400);
											v402 = any(&v401);
											if v402 {
												v404 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v405 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v401) as u64 * 4)) as *const u32).read_unaligned();
												v406 = ie202c9d21a26b305(cx, fp.wrapping_add(17920), v401, a0, v92, v405);
												v408 = bsl_r(v401, lt64(splat64(0u64 as u64), v406), v399);
												v411 = v408;
												break 'b86;
											} else {
												v411 = v399;
												break 'b86;
											}
										}
										v412 = bsl_r(v383, v411, v369);
										v413 = bic_r(v383, v88);
										v414 = any(&v413);
										if v414 {
											v416 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											{ let v = add_r(v416, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v413, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											(v368, v369) = (v413, v412);
											continue 'l55;
										} else {
											v372 = v412;
											break 'b66;
										}
									} else {
										v372 = v369;
										break 'b66;
									}
								} else {
									v372 = v369;
									break 'b66;
								}
							}
							v373 = bic_r(v333, v88);
							v374 = v372;
							v375 = and_r(v373, v374);
							v376 = bsl_r(v375, splat(1u32 as u32), splat(0u32 as u32));
							v343 = v376;
							break 'b45;
						}
					} else {
						v343 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v344 = any(&v334);
					if v344 {
						v422 = cne_r(v330, splat(4u32 as u32));
						v423 = and_r(v334, v422);
						v424 = any(&v423);
						if v424 {
							v429 = add_r(v48, splat(408u32 as u32));
							v432 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v429), 1);
							v433 = add_r(v48, splat(0u32 as u32));
							v436 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v433), 1);
							v437 = v436;
							v438 = add_r(v48, splat(420u32 as u32));
							v441 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v438), 1);
							v442 = cat_w(v441, R([vdupq_n_u32(0); 1]));
							v443 = v437;
							v445 = lt64(splat64(1u64 as u64), v442);
							v446 = bic_r(v423, v445);
							v448 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v423, v443, bsl_w(v446, splat64(1u64 as u64), v442));
							v450 = lt64(splat64(1u64 as u64), v432);
							v451 = bic_r(v423, v450);
							v452 = bsl_w(v451, splat64(1u64 as u64), v432);
							(v455, v456, v457, v458) = (v423, 0u32, v452, splat(if false { u32::MAX } else { 0 }));
							'l61: loop {
								'b73: {
									v459 = any(&v455);
									if v459 {
										v467 = clt_r(splat(v456 as u32), v115);
										v468 = and_r(v455, v467);
										v469 = any(&v468);
										if v469 {
											'b83: {
												v472 = i592c348af5638413(cx, fp.wrapping_add(17920), v468, a0, v92, splat(v456 as u32));
												v474 = ceq_r(v472, R([vdupq_n_u32(0); 1]));
												v475 = and_r(v468, v474);
												v476 = bic_r(v468, v475);
												v477 = bic_r(v476, v88);
												v478 = any(&v477);
												if v478 {
													'b87: {
														v481 = add_r(v48, splat(152u32 as u32));
														v482 = 4u32.wrapping_mul(v456);
														v483 = add_r(v481, splat(v482 as u32));
														v486 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v477, v483), 1);
														v487 = cat_w(v486, R([vdupq_n_u32(0); 1]));
														v488 = ie202c9d21a26b305(cx, fp.wrapping_add(17920), v477, a0, v92, v456);
														v489 = lt64(splat64(0u64 as u64), v487);
														v492 = and_r(v489, lt64(v487, v488));
														v493 = and_r(v477, v492);
														v494 = any(&v493);
														if v494 {
															v502 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v493, v457, v488);
															v504 = bsl_w(v493, bsl_w(v493, { let w0 = l64(v502); let w1 = l64(v487); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v457);
															v507 = v504;
															break 'b87;
														} else {
															v507 = v457;
															break 'b87;
														}
													}
													v508 = eq64(v432, splat64(0u64 as u64));
													v509 = v508;
													v510 = and_r(v477, v509);
													v512 = add_r(add_r(v48, splat(88u32 as u32)), splat(v456 as u32));
													v515 = ld_u8(base_on(&v510, 0u64.wrapping_add((a3 as u64))), ix_on(v510, v512), 1);
													v518 = and_r(v508, cne_r(v515, splat(0u32 as u32)));
													v519 = v518;
													v520 = and_r(v477, v519);
													v522 = lt64(splat64(1u64 as u64), v487);
													v523 = bic_r(v520, v522);
													v528 = and_r(v518, ge64(v488, mul64(splat64(2u64 as u64), bsl_w(v523, splat64(1u64 as u64), v487))));
													v529 = and_r(v477, v528);
													v530 = bsl_r(v529, splat(if true { u32::MAX } else { 0 }), v458);
													(v497, v498) = (v507, v530);
													break 'b83;
												} else {
													(v497, v498) = (v457, v458);
													break 'b83;
												}
											}
											v499 = bic_r(v468, v88);
											v500 = any(&v499);
											if v500 {
												v532 = v456.wrapping_add(1u32);
												(v455, v456, v457, v458) = (v499, v532, v497, v498);
												continue 'l61;
											} else {
												(v461, v462) = (v497, v498);
												break 'b73;
											}
										} else {
											(v461, v462) = (v457, v458);
											break 'b73;
										}
									} else {
										(v461, v462) = (v457, v458);
										break 'b73;
									}
								}
								v463 = bic_r(v423, v88);
								v464 = any(&v463);
								if v464 {
									'b92: {
										v535 = and_r(v463, v287);
										v536 = any(&v535);
										if v536 {
											'b95: {
												v539 = lt64(v448, splat64(250u64 as u64));
												v541 = and_r(v539, ge64(v432, splat64(250u64 as u64)));
												v542 = v541;
												v543 = bic_r(v535, v542);
												v544 = any(&v543);
												if v544 {
													v558 = i734da80121c0f068(cx, fp.wrapping_add(17920), v543, 8u64, v448);
													v560 = bsl_r(v543, lt64(v558, v432), v541);
													v563 = v560;
													break 'b95;
												} else {
													v563 = v541;
													break 'b95;
												}
											}
											v564 = bsl_r(v535, v563, v122);
											v547 = v564;
											break 'b92;
										} else {
											v547 = v122;
											break 'b92;
										}
									}
									v548 = v547;
									v549 = and_r(v463, v548);
									v550 = bic_r(v463, v548);
									v551 = bsl_r(v549, splat(2u32 as u32), v343);
									v554 = orr_r(ge64(v461, splat64(250u64 as u64)), v462);
									v555 = and_r(v550, v554);
									v556 = bsl_r(v555, splat(1u32 as u32), v551);
									v427 = v556;
									break 'b58;
								} else {
									v427 = v343;
									break 'b58;
								}
							}
						} else {
							v427 = v343;
							break 'b58;
						}
					} else {
						v427 = v343;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v427, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8de94bd2a21beb26(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = ia0459935ea52d69b(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<2> = v24; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v21, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v21, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e18e4e019d17e89(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v97: u64;
	let mut v98: u64;
	let mut v106: bool;
	let mut v111: bool;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v173: u32;
	'b3: {
		v0 = k;
		v176 = fla((fp as u64).wrapping_add(0), 4);
		v177 = (fp as u64).wrapping_add(0);
		v178 = a3.wrapping_sub(v177);
		v179 = add64(v176, splat64(v178 as u64));
		v20 = i7e9fa46978d5ee09(cx, fp.wrapping_add(29696), v0, a0, a1, a2);
		{ let v = v20; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v178 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v178 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		sta_u32(a4, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32_o(add64(v24, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v30 = R([{ let r = 0usize; vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))) }]);
		v31 = lda_u64(v23, v0);
		v34 = lda_u32_o(add64(v31, cat_w(a2, R([vdupq_n_u32(0); 1]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i6e0e2e15b80268d9(cx, fp.wrapping_add(29696), v39, a0, a1, a2);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = lda_u64(v23, v49);
				v54 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v56 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v57 = add64(a0, splat64(200u64 as u64));
				v58 = lda_u64(v23, v49);
				v62 = lda_u32_o(add64(v58, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
				v63 = (l64(a0)[first(&v49) & 7] as u64);
				v65 = eq64(a0, splat64(v63 as u64));
				v66 = bic_r(v49, v65);
				v67 = (l64(v52)[first(&v49) & 7] as u64);
				v69 = eq64(v52, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = orr_r(v66, v70);
				v72 = (l64(v54)[first(&v49) & 7] as u64);
				v74 = eq64(v54, splat64(v72 as u64));
				v75 = bic_r(v49, v74);
				v76 = orr_r(v71, v75);
				v77 = (l64(v56)[first(&v49) & 7] as u64);
				v79 = eq64(v56, splat64(v77 as u64));
				v80 = bic_r(v49, v79);
				v81 = orr_r(v76, v80);
				v82 = (l64(v57)[first(&v49) & 7] as u64);
				v84 = eq64(v57, splat64(v82 as u64));
				v85 = bic_r(v49, v84);
				v86 = orr_r(v81, v85);
				v87 = any(&v86);
				if v87 {
					v92 = (fp as u64).wrapping_add(10752);
					v93 = (fp as u64).wrapping_add(48640);
					i290747b49306b5ba(cx, fp.wrapping_add(29696), v49, a0, v52, v54, v56, v57, v62, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v92.wrapping_sub(v93));
					(v102, v103, v104, v105) = (v49, 0u32, a2, splat(4294967295u32 as u32));
					break 'b9;
				} else {
					v97 = (fp as u64).wrapping_add(10752);
					v98 = (fp as u64).wrapping_add(48640);
					i0528760188488a08(cx, fp.wrapping_add(29696), v49, v63, v67, v72, v77, v82, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v97.wrapping_sub(v98));
					(v102, v103, v104, v105) = (v49, 0u32, a2, splat(4294967295u32 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v106 = any(&v102);
					if v106 {
						'b15: {
							v111 = (v103 < 8u32);
							if v111 {
								v116 = bsl_r(v102, cne_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v103 as u32) % 32) as i32))) }]), splat(0u32 as u32)), splat(if v111 { u32::MAX } else { 0 }));
								v119 = v116;
								break 'b15;
							} else {
								v119 = splat(if v111 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v120 = v119;
						v121 = and_r(v102, v120);
						v122 = any(&v121);
						if v122 {
							'b20: {
								v124 = lda_u64(v23, v121);
								v128 = lda_u32(add64(v124, cat_w(add_r(v104, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
								v133 = bsl_r(v121, add_r(v104, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v128)))), v104);
								v136 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v103 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v137 = v136;
								v138 = bic_r(v121, v137);
								v139 = any(&v138);
								if v139 {
									v142 = i6e0e2e15b80268d9(cx, fp.wrapping_add(29696), v138, a0, a1, v133);
									v143 = bsl_r(v138, v142, v136);
									v146 = v143;
									break 'b20;
								} else {
									v146 = v136;
									break 'b20;
								}
							}
							'b25: {
								v147 = v146;
								v148 = and_r(v121, v147);
								v149 = bic_r(v121, v148);
								v150 = bic_r(v149, v48);
								v151 = any(&v150);
								if v151 {
									v153 = lda_u32(a4, v150);
									sta_u32(a4, v150, add_r(v153, splat(1u32 as u32)));
									v156 = fla((fp as u64).wrapping_add(10752), 280);
									v157 = i7e9fa46978d5ee09(cx, fp.wrapping_add(29696), v150, v156, a1, v133);
									v158 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v178 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v160 = clt_r(v157, v158);
									v161 = and_r(v150, v160);
									v162 = any(&v161);
									if v162 {
										{ let v = v157; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v178 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v161, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v178 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v170 = bsl_r(v161, v133, v105);
										v165 = v170;
										break 'b25;
									} else {
										v165 = v105;
										break 'b25;
									}
								} else {
									v165 = v105;
									break 'b25;
								}
							}
							v166 = bic_r(v121, v48);
							v167 = any(&v166);
							if v167 {
								v173 = v103.wrapping_add(1u32);
								(v102, v103, v104, v105) = (v166, v173, v133, v165);
								continue 'l9;
							} else {
								v108 = v165;
								break 'b14;
							}
						} else {
							v108 = v105;
							break 'b14;
						}
					} else {
						v108 = v105;
						break 'b14;
					}
				}
				v109 = bsl_r(v49, v108, splat(4294967295u32 as u32));
				v90 = v109;
				break 'b8;
			}
		} else {
			v90 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v90;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e40625a592b06d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v37: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v38: u32;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-3)) }]);
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v10, 4, v19, splat(v16 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v33.0[r], v43.0[r]) }]);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words1(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5a24ed11d3b0f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i3a8df730d8cbaf24(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = i3a8df730d8cbaf24(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = id54fa0aab13113c0(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = id54fa0aab13113c0(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5d638dc4f94e58(cx: Cx) {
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
	i71b321c85306d44d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_stats_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ec897ac699e263d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v120: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(72704);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(55808), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(55808), v7, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(55808), v7, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words1(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(75776);
			i141ad6184d17b940(cx, fp.wrapping_add(55808), v7, v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i3da52405010071fc(cx, fp.wrapping_add(55808), v7, v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(58880);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(55808), v7, v132, v129, v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(55808), v7, v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i3da52405010071fc(cx, fp.wrapping_add(55808), v7, v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(81920);
			ic432955322547fbd(cx, fp.wrapping_add(55808), v7, splat64(v141 as u64), v123, v147, v148.wrapping_sub(v149));
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			v153 = fla((fp as u64).wrapping_add(45824), 288);
			v154 = (fp as u64).wrapping_add(45824);
			v155 = (fp as u64).wrapping_add(80896);
			i11f1b6b2eb70997d(cx, fp.wrapping_add(55808), v7, v123, splat64(v138 as u64), v154.wrapping_sub(v155));
			i33f8d7b413710e61(cx, fp.wrapping_add(55808), v7, splat64(v138 as u64), v152, v153, v80, a30, a31, a28);
			return ;
		}
	}
}

