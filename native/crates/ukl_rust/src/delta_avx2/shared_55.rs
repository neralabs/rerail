//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia70f4ee9b8ae9f6c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v120: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(56832);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(39936), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(39936), v7, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(39936), v7, v60);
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
			v125 = (fp as u64).wrapping_add(59904);
			ied5c6e6c618b82ff(cx, fp.wrapping_add(39936), v7, v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i3da52405010071fc(cx, fp.wrapping_add(39936), v7, v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(43008);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(39936), v7, v132, v129, v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(39936), v7, v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i3da52405010071fc(cx, fp.wrapping_add(39936), v7, v53, v140);
			i1d01e0cbbcc42c53(cx, fp.wrapping_add(39936), v7, v123, v138, v141, v80, a30, a31, a27, a28, v79);
			return ;
		}
	}
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia710e6fba233d645(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7216020d4b81409(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v26: bool;
	let mut v33: u32;
	let mut v35: u32;
	let mut v42: u32;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = id4db7cafcfdc378e(cx, fp.wrapping_add(2560), v1, a0, v20, a4);
		v22 = id03a031f9bd9c383(cx, fp.wrapping_add(2560), v1, a0, v20);
		if ((v22 == 0u32)) {
			v28 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v26 = ida988ace0bc172d4(cx, fp.wrapping_add(2560), v1, a0, v21);
				if v26 {
					v33 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v35 = v33.wrapping_sub(1u32).wrapping_add(0u32);
					v42 = v35;
					break 'b6;
				} else {
					v40 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = v40;
					break 'b6;
				}
			}
			v43 = i13287178e88f596d(cx, fp.wrapping_add(2560), v1, a1, v42);
			v28 = v43;
			break 'b3;
		}
	}
	return v28;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7228a4ba03e75be(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7436bd275c50a63(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v152: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v161: R<2>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: i64;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v254: R<2>;
	let mut v259: R<2>;
	let mut v264: R<2>;
	let mut v269: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v386: bool;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v388: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u64;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: u64;
	let mut v349: u64;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v374: R<1>;
	v6 = k;
	v20 = 0i64;
	v33 = 0u64;
	v34 = add64(a0, splat64(336u64 as u64));
	v35 = lda_u32(v34, v6);
	v36 = { let w0 = words1(a1); let w1 = words1(v35); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v37 = lda_u32(v34, v6);
	v38 = { let w0 = words1(a1); let w1 = words1(v37); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v39 = add64(a0, splat64(248u64 as u64));
	v41 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v42 = i2f5668afb1ce3602(cx, fp.wrapping_add(25088), v6, v39, v41, v36);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v50 = lda_u32(add64(a0, splat64(320u64 as u64)), v46);
			v52 = ceq_r(v50, splat(2u32 as u32));
			v53 = bic_r(v46, v52);
			v54 = mul_r(v38, splat(128u32 as u32));
			v56 = bsl_r(v53, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(v54.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
			v57 = fla((fp as u64).wrapping_add(12544), 32);
			v58 = (l64(v39)[first(&v46) & 7] as u64);
			v60 = eq64(v39, splat64(v58 as u64));
			v61 = bic_r(v46, v60);
			v62 = any(&v61);
			if v62 {
				v65 = (fp as u64).wrapping_add(12544);
				v66 = (fp as u64).wrapping_add(30208);
				i743e075e3447cc28(cx, fp.wrapping_add(25088), v46, v39, v36, splat(0u32 as u32), v56, v65.wrapping_sub(v66));
				break 'b5;
			} else {
				v70 = (fp as u64).wrapping_add(12544);
				v71 = (fp as u64).wrapping_add(30208);
				i46c0c13225ba7022(cx, fp.wrapping_add(25088), v46, v58, v36, 0u32, v56, v70.wrapping_sub(v71));
				break 'b5;
			}
		}
		'b8: {
			v76 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v78 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v79 = sub_r(v54, v76);
			v80 = add_r(v79, splat(128u32 as u32));
			v82 = clt_r(v78, v80);
			v83 = bic_r(v46, v82);
			v84 = bsl_r(v83, v80, v78);
			v85 = ceq_r(v42, splat(6u32 as u32));
			v86 = ic7f6483d3150e433(cx, fp.wrapping_add(25088), v46, a0, v57, splat(0u32 as u32));
			v87 = fla((fp as u64).wrapping_add(36608), 32);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v89 = v85;
			v90 = and_r(v46, v89);
			v91 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v94 = and_r(v85, ceq_r(v91, splat(0u32 as u32)));
			v95 = and_r(v46, v94);
			v96 = bic_r(v46, v94);
			v97 = any(&v95);
			if v97 {
				v99 = fla((fp as u64).wrapping_add(36624), 32);
				v100 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v102 = i4380eb1bdbefac2a(cx, fp.wrapping_add(38912), v95, a0, add_r(v100, splat(0u32 as u32)), splat(0u32 as u32));
				v105 = v102;
				break 'b8;
			} else {
				v105 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v106 = bsl_w(v96, splat64((0i64 as i64) as u64), v105);
			v107 = sub_r(v78, splat(1u32 as u32));
			v108 = ic7f6483d3150e433(cx, fp.wrapping_add(25088), v46, a0, v57, v107);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v110 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v113 = and_r(v85, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v46, v113);
			v115 = bic_r(v46, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((fp as u64).wrapping_add(36624), 32);
				v119 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v121 = i4380eb1bdbefac2a(cx, fp.wrapping_add(38912), v114, a0, add_r(v119, v107), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v79, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v46, v127);
			v129 = bic_r(v46, v127);
			v130 = any(&v128);
			if v130 {
				v133 = ic7f6483d3150e433(cx, fp.wrapping_add(25088), v128, a0, v57, sub_r(v79, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v79, splat(1u32 as u32));
					cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v128, 32);
					v141 = and_r(v128, v89);
					v142 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
					v145 = and_r(v85, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((fp as u64).wrapping_add(36624), 32);
						v155 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
						v157 = i4380eb1bdbefac2a(cx, fp.wrapping_add(38912), v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v46, 0u32, splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat(if false { u32::MAX } else { 0 }));
		'l21: loop {
			v172 = any(&v163);
			if v172 {
				v175 = clt_r(splat(v164 as u32), v42);
				v176 = and_r(v163, v175);
				v177 = any(&v176);
				if v177 {
					v180 = ibf6580e0c5fcbb01(cx, fp.wrapping_add(25088), v176, v164, v86, v106);
					v181 = ibf6580e0c5fcbb01(cx, fp.wrapping_add(25088), v176, v164, v108, v125);
					v182 = i8b7febb1a4a96583(cx, fp.wrapping_add(25088), v176, v180, v181, v78);
					v183 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
					v184 = ibf6580e0c5fcbb01(cx, fp.wrapping_add(25088), v176, v164, v137, v152);
					v186 = bsl_w(v176, splat64(((!0u64)) as u64), v165);
					v187 = bsl_w(v176, splat64((9223372036854775807i64 as i64) as u64), v166);
					v188 = fla((fp as u64).wrapping_add(18944), 16);
					v189 = add64(v188, splat64(0u64 as u64));
					stj_u64(v176, v186, |j| (((fp as u64).wrapping_add(18944).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v191 = add64(v188, splat64(8u64 as u64));
					stj_u64(v176, v187, |j| (((fp as u64).wrapping_add(18944).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v193 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v194 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v195 = bsl_w(v176, v193, v167);
					v196 = bsl_w(v176, v194, v168);
					v197 = bsl_w(v176, splat64(0u64 as u64), v165);
					v198 = bsl_w(v176, splat64(v183 as u64), v166);
					v199 = fla((fp as u64).wrapping_add(19968), 16);
					v200 = add64(v199, splat64(0u64 as u64));
					stj_u64(v176, v197, |j| (((fp as u64).wrapping_add(19968).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v202 = add64(v199, splat64(8u64 as u64));
					stj_u64(v176, v198, |j| (((fp as u64).wrapping_add(19968).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v204 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v205 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v206 = bsl_w(v176, v204, v169);
					v207 = bsl_w(v176, v205, v170);
					(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v176, v79, v171, splat64((9223372036854775807i64 as i64) as u64), splat64(v183 as u64), v126, v184, splat(0u32 as u32), v195, v196, v206, v207);
					'l26: loop {
						'b31: {
							v222 = any(&v210);
							if v222 {
								v281 = clt_r(v211, v84);
								v282 = and_r(v210, v281);
								v283 = any(&v282);
								if v283 {
									'b36: {
										v286 = ic7f6483d3150e433(cx, fp.wrapping_add(25088), v282, a0, v57, v211);
										cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v282, 32);
										v288 = and_r(v282, v89);
										v289 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
										v292 = and_r(v85, ceq_r(v289, splat(0u32 as u32)));
										v293 = and_r(v282, v292);
										v294 = bic_r(v282, v292);
										v295 = any(&v293);
										if v295 {
											v298 = fla((fp as u64).wrapping_add(36624), 32);
											v299 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
											v301 = i4380eb1bdbefac2a(cx, fp.wrapping_add(38912), v293, a0, add_r(v299, v211), splat(0u32 as u32));
											v304 = v301;
											break 'b36;
										} else {
											v304 = splat64(v20 as u64);
											break 'b36;
										}
									}
									'b42: {
										v305 = bsl_w(v294, splat64((0i64 as i64) as u64), v304);
										v306 = ibf6580e0c5fcbb01(cx, fp.wrapping_add(25088), v282, v164, v286, v305);
										if ((v164 == 0u32)) {
											v309 = v286;
											v312 = sub64(v309, v305);
											v313 = eor_r(v286, v305);
											v319 = bsl_r(v282, orr_r(v212, and_r(v85, lt64s(and_r(v313, eor_r(v286, v312)), splat64((0i64 as i64) as u64)))), v212);
											v322 = v319;
											break 'b42;
										} else {
											v322 = v212;
											break 'b42;
										}
									}
									v324 = lt64s(v306, v213);
									v325 = bic_r(v282, v324);
									v327 = bsl_w(v282, bsl_w(v325, v213, v306), v213);
									v329 = lt64s(v214, v306);
									v330 = bic_r(v282, v329);
									v332 = bsl_w(v282, bsl_w(v330, v214, v306), v214);
									v333 = ceq_r(v215, R([vdupq_n_u32(0); 1]));
									v336 = orr_r(v333, ne64(v306, v216));
									v337 = bic_r(v282, v336);
									v340 = bsl_r(v282, add_r(v217, bsl_r(v337, splat(0u32 as u32), splat(1u32 as u32))), v217);
									v341 = bsl_w(v282, v306, v216);
									v342 = (fp as u64).wrapping_add(22528);
									v343 = (fp as u64).wrapping_add(29696);
									i15d70e1201d92f2f(cx, fp.wrapping_add(25088), v282, v306, v180, v211, v182, v342.wrapping_sub(v343));
									v346 = fla((fp as u64).wrapping_add(22528), 16);
									v347 = fla((fp as u64).wrapping_add(23552), 16);
									v348 = (fp as u64).wrapping_add(23552);
									v349 = (fp as u64).wrapping_add(26624);
									ic77ba1b40c21dbd3(cx, fp.wrapping_add(25088), v282, v188, v346, v348.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(23552), &v282, 16);
									v354 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v356 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v357 = bsl_w(v282, v354, v218);
									v358 = bsl_w(v282, v356, v219);
									v359 = fla((fp as u64).wrapping_add(24064), 16);
									v360 = (fp as u64).wrapping_add(24064);
									i541d447ad8f98b9b(cx, fp.wrapping_add(25088), v282, v199, v346, v360.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(24064), &v282, 16);
									v365 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v367 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v368 = bsl_w(v282, v365, v220);
									v369 = bsl_w(v282, v367, v221);
									v370 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v215);
									v371 = bic_r(v282, v45);
									v372 = any(&v371);
									if v372 {
										v374 = add_r(v211, splat(1u32 as u32));
										(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v371, v374, v322, v327, v332, v370, v341, v340, v357, v358, v368, v369);
										continue 'l26;
									} else {
										(v224, v225, v226, v227, v228, v229, v230, v231) = (v327, v332, v357, v358, v368, v369, v340, v322);
										break 'b31;
									}
								} else {
									(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
									break 'b31;
								}
							} else {
								(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
								break 'b31;
							}
						}
						'b37: {
							v232 = bic_r(v176, v45);
							v233 = fla((fp as u64).wrapping_add(25088), 104);
							cpy(at((fp as u64).wrapping_add(25088), iota(0), 104), l64(v39), &v232, 104);
							v235 = fla((fp as u64).wrapping_add(25124), 104);
							v236 = ld_u32(((fp as u64).wrapping_add(25124)) as *const u8, iota(0), 104);
							v237 = fla((fp as u64).wrapping_add(25176), 104);
							v238 = ld_u32(((fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
							v244 = add_r(v236, mul_r(add_r(mul_r(add_r(mul_r(v36, v238), v38), splat(6u32 as u32)), splat(v164 as u32)), splat(64u32 as u32)));
							v245 = lda_u64(v39, v232);
							sta_u64(add64(v245, cat_w(v244, R([vdupq_n_u32(0); 1]))), v232, v224);
							v249 = lda_u64(v39, v232);
							sta_u64(add64(v249, cat_w(add_r(v244, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v225);
							v254 = lda_u64(v39, v232);
							sta_u64(add64(v254, cat_w(add_r(v244, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v226);
							v259 = lda_u64(v39, v232);
							sta_u64(add64(v259, cat_w(add_r(v244, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v227);
							v264 = lda_u64(v39, v232);
							sta_u64(add64(v264, cat_w(add_r(v244, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v228);
							v269 = lda_u64(v39, v232);
							sta_u64(add64(v269, cat_w(add_r(v244, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v229);
							v274 = lda_u64(v39, v232);
							v277 = add64(v274, cat_w(add_r(v244, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v278 = (v164 == 0u32);
							if v278 {
								v377 = bsl_r(v232, v231, splat(if v278 { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b37;
							} else {
								v380 = splat(if v278 { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v381 = v380;
						v382 = bic_r(v232, v381);
						sta_u32(v277, v232, orr_r(v230, bsl_r(v382, splat(0u32 as u32), splat(65536u32 as u32))));
						v386 = any(&v232);
						if v386 {
							v388 = v164.wrapping_add(1u32);
							(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v232, v388, v197, v198, v226, v227, v228, v229, v231);
							continue 'l21;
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
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia75a015542f9c898(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>, a4: u64) {
	let mut v2: R<1>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v9: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b3: {
		v2 = k;
		v138 = fla((fp as u64).wrapping_add(0), 4);
		v139 = (fp as u64).wrapping_add(0);
		v140 = a2.wrapping_sub(v139);
		v141 = add64(v138, splat64(v140 as u64));
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(7680), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			v27 = (fp as u64).wrapping_add(7680);
			v28 = (fp as u64).wrapping_add(27648);
			i84ce7911960dc407(cx, fp.wrapping_add(18944), v2, a0, v19, v27.wrapping_sub(v28));
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(7680);
			v33 = (fp as u64).wrapping_add(27648);
			ib98c7d81f1ec0611(cx, fp.wrapping_add(18944), v2, v21, v19, v32.wrapping_sub(v33));
			break 'b3;
		}
	}
	v37 = add64(v20, splat64(16u64 as u64));
	v38 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = add64(v20, splat64(44u64 as u64));
	v40 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = add64(v20, splat64(48u64 as u64));
	v42 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = add64(v20, splat64(52u64 as u64));
	v44 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v46, v47, v48, v49, v50, v51, v52, v53) = (v2, v42, v40, a1, 0u32, v38, v9, v44);
	'l4: loop {
		'b9: {
			v54 = sub_r(v47, v48);
			v55 = i8af10b2a71f3417e(cx, fp.wrapping_add(18944), v46, v20);
			v56 = add_r(v54, v55);
			v57 = clt_r(v49, v56);
			v58 = v57;
			v59 = bic_r(v46, v58);
			v60 = v50.wrapping_add(1u32);
			v62 = lda_u32(add64(a0, splat64(204u64 as u64)), v59);
			v65 = orr_r(v57, ceq_r(splat(v60 as u32), v62));
			v66 = and_r(v46, v65);
			v67 = any(&v66);
			if v67 {
				'b10: {
					sta_u8(a3, v66, and_r(cge_r(v49, v54), splat(1)));
					v71 = cne_r(lda_u8(a3, v66), R([vdupq_n_u32(0); 1]));
					v72 = v71;
					v73 = and_r(v66, v72);
					v74 = bic_r(v66, v72);
					v75 = any(&v73);
					if v75 {
						v83 = lda_u32(add64(v51, splat64(8u64 as u64)), v73);
						v86 = i35979185d866a8a7(cx, fp.wrapping_add(20480), v73, v51, 0u32, sub_r(add_r(v83, v49), v54), splat(1u32 as u32), 0u64);
						v88 = lo::<1, 2>(v86);
						v91 = v88;
						break 'b10;
					} else {
						v91 = splat(v17 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v74, add_r(v48, v49), v91); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v66, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v95 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(7680), &v66, 80);
				v98 = orr_r(v52, v66);
				v78 = v98;
				break 'b9;
			} else {
				v78 = v52;
				break 'b9;
			}
		}
		'b15: {
			v79 = bic_r(v46, v78);
			v80 = any(&v79);
			if v80 {
				'b16: {
					v101 = bsl_r(v79, sub_r(v49, v56), v49);
					v102 = (l64(a0)[first(&v79) & 7] as u64);
					v104 = eq64(a0, splat64(v102 as u64));
					v105 = bic_r(v79, v104);
					v106 = any(&v105);
					if v106 {
						v115 = (fp as u64).wrapping_add(7680);
						v116 = (fp as u64).wrapping_add(27648);
						i84ce7911960dc407(cx, fp.wrapping_add(18944), v79, a0, v53, v115.wrapping_sub(v116));
						break 'b16;
					} else {
						v120 = (fp as u64).wrapping_add(7680);
						v121 = (fp as u64).wrapping_add(27648);
						ib98c7d81f1ec0611(cx, fp.wrapping_add(18944), v79, v102, v53, v120.wrapping_sub(v121));
						break 'b16;
					}
				}
				v125 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v127 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v129 = bsl_w(v79, v125, v51);
				v130 = bsl_r(v79, v126, v48);
				v131 = bsl_r(v79, v127, v47);
				v132 = bsl_r(v79, v128, v53);
				(v109, v110, v111, v112, v113) = (v131, v130, v101, v129, v132);
				break 'b15;
			} else {
				(v109, v110, v111, v112, v113) = (v47, v48, v49, v51, v53);
				break 'b15;
			}
		}
		if v80 {
			if v80 {
				(v46, v47, v48, v49, v50, v51, v52, v53) = (v79, v109, v110, v111, v60, v112, v78, v113);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76c14e2e39e6c4a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v30: R<1>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v175: u32;
	let mut v183: u32;
	let mut v195: R<1>;
	let mut v229: u32;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: u64;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: u32;
	let mut v247: u64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v206: u32;
	let mut v210: u32;
	let mut v208: u32;
	let mut v221: u32;
	let mut v298: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v299: u32;
	let mut v303: u64;
	let mut v305: u32;
	let mut v306: u32;
	let mut v308: u32;
	let mut v310: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v327: u32;
	let mut v332: u32;
	let mut v340: u32;
	v30 = k;
	v78 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(7936);
	v81 = (fp as u64).wrapping_add(41472);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(24576), v30, v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(7936), 176);
	v85 = (l64(v84)[first(&v30) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v30, a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v30, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v78) as u64)).wrapping_mul(4u64)));
			v101 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v30, v125);
			v127 = bic_r(v30, v126);
			v128 = any(&v127);
			if v128 {
				'b13: {
					v131 = (((v95.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v132 = i3da52405010071fc(cx, fp.wrapping_add(24576), v127, v80, v131);
					v134 = (((v95.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v135 = i3da52405010071fc(cx, fp.wrapping_add(24576), v127, v80, v134);
					v137 = (((v95.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v138 = i3da52405010071fc(cx, fp.wrapping_add(24576), v127, v80, v137);
					v139 = (fp as u64).wrapping_add(20480);
					core::ptr::write_bytes((v139 as u64) as *mut u8, 0, 16);
					(((v139 as u64)) as *mut u64).write_unaligned(v138);
					v142 = (fp as u64).wrapping_add(20488);
					v144 = (((v138.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v142 as u64)) as *mut u32).write_unaligned(v144);
					if v128 {
						v148 = 0u32;
						'l12: loop {
							v150 = (((v135.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v152 = v150.wrapping_sub(33u32).wrapping_add(v148);
							v153 = (fp as u64).wrapping_add(21760);
							v154 = (fp as u64).wrapping_add(27136);
							ied9faaa5b015968c(cx, fp.wrapping_add(24576), v127, v135, v152, v153.wrapping_sub(v154));
							v157 = fla((fp as u64).wrapping_add(21760), 24);
							v158 = (l64(v157)[first(&v127) & 7] as u64);
							core::ptr::copy((v158 as u64) as *const u8, (v153 as u64) as *mut u8, 24);
							v160 = i534b297211da3db4(cx, fp.wrapping_add(24576), v127, v153);
							v161 = i1b981265469fcd28(cx, fp.wrapping_add(24576), v127, v139, v153, v160);
							v165 = v132.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v148)) as u64)));
							v167 = ceq_r(v161, splat(4294967295u32 as u32));
							v168 = bic_r(v127, v167);
							(((v165 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v168, v161, splat(0u32 as u32)))[last(&v127)] as u32));
							if v128 {
								v175 = v148.wrapping_add(1u32);
								if v128 {
									if ((v175 < 33u32)) {
										v148 = v175;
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
				'b21: {
					if v128 {
						v183 = 0u32;
						'l20: loop {
							'b30: {
								if ((v183 != 0u32)) {
									if ((v183 != 111u32)) {
										'b39: {
											if ((v183 < 111u32)) {
												v206 = v183.wrapping_sub(1u32);
												v210 = v206;
												break 'b39;
											} else {
												v208 = v183.wrapping_sub(2u32);
												v210 = v208;
												break 'b39;
											}
										}
										v211 = (fp as u64).wrapping_add(22016);
										v212 = (fp as u64).wrapping_add(27136);
										ied9faaa5b015968c(cx, fp.wrapping_add(24576), v127, v135, v210, v211.wrapping_sub(v212));
										v215 = fla((fp as u64).wrapping_add(22016), 24);
										v216 = (l64(v215)[first(&v127) & 7] as u64);
										core::ptr::copy((v216 as u64) as *const u8, (v211 as u64) as *mut u8, 24);
										v218 = i534b297211da3db4(cx, fp.wrapping_add(24576), v127, v211);
										v219 = i1b981265469fcd28(cx, fp.wrapping_add(24576), v127, v139, v211, v218);
										v195 = v219;
										break 'b30;
									} else {
										v195 = splat(4294967295u32 as u32);
										break 'b30;
									}
								} else {
									v195 = splat(4294967295u32 as u32);
									break 'b30;
								}
							}
							v199 = v132.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(v183)) as u64)));
							v201 = ceq_r(v195, splat(4294967295u32 as u32));
							v202 = bic_r(v127, v201);
							(((v199 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v202, v195, splat(0u32 as u32)))[last(&v127)] as u32));
							if v128 {
								v221 = v183.wrapping_add(1u32);
								if v128 {
									if ((v221 < 156u32)) {
										v183 = v221;
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				'b32: {
					if v128 {
						v229 = 0u32;
						'l31: loop {
							'b43: {
								v230 = v135.wrapping_add(332u64);
								v231 = (((v230 as u64)) as *const u32).read_unaligned();
								v234 = v231.wrapping_sub(33u32).wrapping_sub(83u32).wrapping_add(v229);
								v235 = (fp as u64).wrapping_add(21760);
								v236 = (fp as u64).wrapping_add(27136);
								ied9faaa5b015968c(cx, fp.wrapping_add(24576), v127, v135, v234, v235.wrapping_sub(v236));
								v239 = fla((fp as u64).wrapping_add(21760), 24);
								v240 = (l64(v239)[first(&v127) & 7] as u64);
								core::ptr::copy((v240 as u64) as *const u8, (v235 as u64) as *mut u8, 24);
								v242 = i534b297211da3db4(cx, fp.wrapping_add(24576), v127, v235);
								v243 = i1b981265469fcd28(cx, fp.wrapping_add(24576), v127, v139, v235, v242);
								v245 = 1232u32.wrapping_add(16u32.wrapping_mul(v229));
								v247 = v132.wrapping_add(((v245 as u64)));
								v249 = ceq_r(v243, splat(4294967295u32 as u32));
								v250 = bic_r(v127, v249);
								(((v247 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v250, v243, splat(0u32 as u32)))[last(&v127)] as u32));
								if v128 {
									v298 = 0u32;
									'l42: loop {
										v299 = v245.wrapping_add(4u32);
										v303 = v132.wrapping_add(((v299.wrapping_add(4u32.wrapping_mul(v298)) as u64)));
										v305 = (((v135.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v306 = (((v230 as u64)) as *const u32).read_unaligned();
										v308 = 336u32.wrapping_add(4u32.wrapping_mul(v305));
										v310 = v308.wrapping_add(4u32.wrapping_mul(v306));
										v316 = (((v135.wrapping_add(((v308.wrapping_add(4u32.wrapping_mul(v306.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = v310.wrapping_add(v316).wrapping_add(3u32);
										v320 = (v318 & ((!3u32)));
										v327 = (((v135.wrapping_add(((v320.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v229).wrapping_add(v298))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v303 as u64)) as *mut u32).write_unaligned(v327);
										if v128 {
											v332 = v298.wrapping_add(1u32);
											if v128 {
												if ((v332 < 3u32)) {
													v298 = v332;
													continue 'l42;
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								} else {
									break 'b43;
								}
							}
							if v128 {
								v340 = v229.wrapping_add(1u32);
								if v128 {
									if ((v340 < 83u32)) {
										v229 = v340;
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(576u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(588u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(592u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia785dece079b7405(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b8100b692291d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	v1 = k;
	v8 = i4f285b5e2ed3700e(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = if6eb9dcf8696f13b(cx, fp.wrapping_add(12800), v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7fc9ad82a6a7a4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i0057f6743e0fcda8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i792ed05b71a43481(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia810888d36fce914(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v0 = k;
		v9 = i5797b6043808caff(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v10 = (words1(v9)[first(&v0) & 7] as u32);
		v14 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v10 < v15)) {
			v20 = v10;
			break 'b3;
		} else {
			v20 = v15;
			break 'b3;
		}
	}
	'b6: {
		v21 = i5797b6043808caff(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v22 = (words1(v21)[first(&v0) & 7] as u32);
		v23 = i4803f31364109912(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
		v25 = (words1((lo::<1, 2>(v23)))[first(&v0) & 7] as u32);
		v26 = v22.wrapping_add(v25);
		if ((v26 < v20)) {
			v31 = v20;
			break 'b6;
		} else {
			v31 = v26;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v31 < v32)) {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v32;
			break 'b9;
		}
	}
	return v37;
}

/// `scan_gather`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia810d1039a6e8cc9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v102: u32;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v134: bool;
	let mut v137: bool;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = i1dd00651d4da558d(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = v65;
					v67 = bic_r(v2, v66);
					v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
					v69 = (fp as u64).wrapping_add(3584);
					v70 = (fp as u64).wrapping_add(8192);
					icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v2, v68, a6, a7, a8, v69.wrapping_sub(v70));
					v73 = and_r(v2, v66);
					v74 = fla((fp as u64).wrapping_add(3584), 8);
					v75 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v79 = and_r(v65, clt_r(add_r(splat(v39 as u32), v75), splat(a7 as u32)));
					v80 = and_r(v2, v79);
					v81 = any(&v80);
					if v81 {
						v83 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v84 = add_r(splat(v39 as u32), v83);
						{ let i = words1(v84); stj_u32(v80, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v91 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v95 = and_r(v65, cge_r(add_r(splat(v39 as u32), v91), splat(a7 as u32)));
					v96 = bic_r(v2, v95);
					v98 = i943a3875a0a760bb(cx, fp.wrapping_add(5120), v2, bsl_r(v96, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v98 != 4294967295u32)) {
						v105 = v98;
						break 'b22;
					} else {
						v102 = v38.wrapping_add(a7);
						if ((v102 < v34)) {
							v105 = v102;
							break 'b22;
						} else {
							v105 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v105);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v113 = (((v26 as u64)) as *const u32).read_unaligned();
					v115 = fla((fp as u64).wrapping_add(3588), 8);
					v116 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v119 = clt_r(add_r(splat(v39 as u32), v116), splat(a7 as u32));
					v120 = and_r(v2, v119);
					v121 = bic_r(v2, v119);
					v122 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v124 = bsl_r(v121, splat(a7 as u32), add_r(splat(v39 as u32), v122));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v124)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v130 = (((v26 as u64)) as *const u32).read_unaligned();
				v132 = any(&v2);
				if v132 {
					'b35: {
						v134 = (v130 < a7);
						if v134 {
							v137 = (v113 < v34);
							v140 = v137;
							break 'b35;
						} else {
							v140 = v134;
							break 'b35;
						}
					}
					if v140 {
						(v38, v39) = (v113, v130);
						continue 'l12;
					} else {
						(v46, v47) = (v113, v130);
						break 'b13;
					}
				} else {
					(v46, v47) = (v113, v130);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia832ef476e1c3c63(cx: Cx) {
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
	i4cf7bb0eeeaabca8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

