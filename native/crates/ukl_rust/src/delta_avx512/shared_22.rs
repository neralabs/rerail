//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i692cc19565bfb624(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i328004bd387bf448(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 15] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69768390328ee372(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = i19291c2415fd4271(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i0b98bd34ad63d466(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6984b7bcb214ba0a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	if2ba272eb9ff867c(cx, fp.wrapping_add(22528), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ibe6d247a837ab50d(cx, fp.wrapping_add(22528), v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = iac6657bd4d719089(cx, fp.wrapping_add(22528), v6, a5, a3, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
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
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ifb8ac3a607b61b54(cx, fp.wrapping_add(22528), v6, v51, v123);
			v125 = (fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ifb8ac3a607b61b54(cx, fp.wrapping_add(22528), v6, v51, v130);
			ie4d2efd253b113c4(cx, fp.wrapping_add(22528), v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69891663f603e1ce(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = ifb8ac3a607b61b54(cx, fp.wrapping_add(13824), v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = ifb8ac3a607b61b54(cx, fp.wrapping_add(13824), v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	i42c16a3f1aa183e0(cx, fp.wrapping_add(13824), v8, a0, v30, v33, v55);
	v58 = (fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69adda762a76aaaf(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i88ea1e39dc79d668(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69cbd7a85c69a89f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i2a061908c7010e39(cx, fp.wrapping_add(11776), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i2dae21bad9d5a594(cx, fp.wrapping_add(11776), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i2d34457fe18b1ecb(cx, fp.wrapping_add(11776), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i2d34457fe18b1ecb(cx, fp.wrapping_add(11776), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i2a061908c7010e39(cx, fp.wrapping_add(11776), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i2dae21bad9d5a594(cx, fp.wrapping_add(11776), v198, a0, a2, v207);
									v211 = i799332520f463e16(cx, fp.wrapping_add(11776), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i7b2a346331084323(cx, fp.wrapping_add(11776), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = ibf807c0611de5ad9(cx, fp.wrapping_add(11776), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = i2a061908c7010e39(cx, fp.wrapping_add(11776), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a0b783d137dd935(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: i64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: u64;
	let mut v82: i64;
	let mut v83: R<2>;
	let mut v84: i64;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v109: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v179: R<1>;
	let mut v120: bool;
	let mut v142: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i5f97b0cd2e68171c(cx, fp.wrapping_add(12288), v7, a1);
	if ((0u32 < v25)) {
		(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (0u32, splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
		'l3: loop {
			'b6: {
				v37 = add_r(splat(v28 as u32), a3);
				v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v40 = (v39 as u32);
				v42 = clt_r(v37, splat(v25 as u32));
				v43 = and_r(v7, v42);
				v44 = bic_r(v7, v42);
				v45 = any(&v43);
				if v45 {
					v49 = iaa4023b82accdd2e(cx, fp.wrapping_add(12288), v43, a1, v37, a2);
					v50 = bsl_w(v43, v49, v29);
					v53 = v50;
					break 'b6;
				} else {
					v53 = v29;
					break 'b6;
				}
			}
			'b9: {
				v54 = bsl_w(v44, splat64((0i64 as i64) as u64), v53);
				v55 = (v40 == 3u32);
				if v55 {
					(v60, v61, v62) = (splat(if v55 { u32::MAX } else { 0 }), v30, v31);
					break 'b9;
				} else {
					v58 = (v40 == 1u32);
					if v58 {
						v75 = cge_r(v37, splat(v25 as u32));
						v76 = v75;
						v77 = bic_r(v7, v76);
						v78 = any(&v77);
						if v78 {
							v81 = a0.wrapping_add(24u64);
							v82 = (((v81 as u64)) as *const i64).read_unaligned();
							v83 = sub64(v54, splat64(v82 as u64));
							v84 = (((v81 as u64)) as *const i64).read_unaligned();
							v85 = ge64s(v54, splat64(v84 as u64));
							v87 = and_r(v85, ge64s(v83, splat64((0i64 as i64) as u64)));
							v90 = and_r(v87, lt64s(v83, splat64((4096i64 as i64) as u64)));
							v91 = and_r(v77, v90);
							v92 = bic_r(v77, v90);
							v95 = bsl_r(v92, splat(4294967295u32 as u32), bsl_r(v91, (lo::<1, 2>(v83)), v30));
							v96 = bsl_r(v77, v95, v31);
							v98 = bsl_r(v77, cne_r(v96, splat(4294967295u32 as u32)), v75);
							(v60, v61, v62) = (v98, v95, v96);
							break 'b9;
						} else {
							(v60, v61, v62) = (v75, v30, v31);
							break 'b9;
						}
					} else {
						(v60, v61, v62) = (splat(if v58 { u32::MAX } else { 0 }), v30, v31);
						break 'b9;
					}
				}
			}
			'b16: {
				v63 = v60;
				v64 = and_r(v7, v63);
				v65 = bic_r(v7, v63);
				v67 = bsl_r(v65, splat(0u32 as u32), bsl_r(v64, splat(1u32 as u32), v32));
				v68 = i52197e8af4494860(cx, fp.wrapping_add(12288), v7, v67, a3, a4, a5);
				v69 = (a5 as i64);
				v71 = ceq_r(a3, splat(0u32 as u32));
				v72 = and_r(v7, v71);
				v73 = any(&v72);
				if v73 {
					((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v68);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v109 = ((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 != 0u32)) {
					'b23: {
						if v45 {
							v122 = i85141ad4d2542204(cx, fp.wrapping_add(12288), v43, a0, v54);
							v123 = bsl_w(v43, v122, v33);
							v126 = v123;
							break 'b23;
						} else {
							v126 = v33;
							break 'b23;
						}
					}
					v127 = bsl_w(v44, splat64(0u64 as u64), v126);
					v130 = i7bfe87804f6dac94(cx, fp.wrapping_add(12288), v7, (lo::<1, 2>(and_r(v127, splat64(65535u64 as u64)))), a3, a4, a5);
					v133 = i7bfe87804f6dac94(cx, fp.wrapping_add(12288), v7, (lo::<1, 2>(shr64(v127, (16u64 as u32) % 64))), a3, a4, a5);
					v135 = eq64(v127, splat64(1u64 as u64));
					v136 = and_r(v7, v135);
					v137 = bic_r(v7, v135);
					v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v34));
					v140 = i7bfe87804f6dac94(cx, fp.wrapping_add(12288), v7, v139, a3, a4, a5);
					if v73 {
						'b36: {
							v142 = v25.wrapping_sub(v28);
							if ((v142 < a4)) {
								v146 = bsl_r(v72, splat(v142 as u32), v35);
								v150 = v146;
								break 'b36;
							} else {
								v148 = bsl_r(v72, splat(a4 as u32), v35);
								v150 = v148;
								break 'b36;
							}
						}
						v151 = cat_w(v150, R([vdupq_n_u32(0); 1]));
						v152 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v152 as u64), v151))[last(&v72)] as u64));
						if ((v40 == 1u32)) {
							v157 = a0.wrapping_add(40u64);
							v158 = (v130 as u64);
							v161 = v158.wrapping_add((((v133 as u64)).wrapping_shl(16u64 as u32)));
							v162 = (((v157 as u64)) as *const u64).read_unaligned();
							(((v157 as u64)) as *mut u64).write_unaligned(v162.wrapping_add(v161));
							v165 = a0.wrapping_add(32u64);
							v166 = (v140 as u64);
							v167 = (((v165 as u64)) as *const u64).read_unaligned();
							(((v165 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						} else {
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						}
					} else {
						(v115, v116, v117, v118) = (v127, v139, v35, v36);
						break 'b26;
					}
				} else {
					if v73 {
						'b29: {
							if ((v25.wrapping_sub(v28) < a4)) {
								v176 = bsl_r(v72, splat(v25 as u32), v36);
								v181 = v176;
								break 'b29;
							} else {
								v179 = bsl_r(v72, splat(v28.wrapping_add(a4) as u32), v36);
								v181 = v179;
								break 'b29;
							}
						}
						v182 = (words1(v181)[first(&v72) & 15] as u32);
						ic7b3ee7dffff10de(cx, fp.wrapping_add(12288), v72, a0, a1, a2, v28, v182);
						(v115, v116, v117, v118) = (v33, v34, v35, v181);
						break 'b26;
					} else {
						(v115, v116, v117, v118) = (v33, v34, v35, v36);
						break 'b26;
					}
				}
			}
			v120 = any(&v7);
			if v120 {
				v185 = v28.wrapping_add(a4);
				if v120 {
					if ((v185 < v25)) {
						(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v185, v54, v61, v62, v67, v115, v116, v117, v118);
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
		return ;
	}
}

/// `consolidate_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a1ce44a662e0bb4(cx: Cx) {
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
	i96183bbc9a96fbdb(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a3fc05c41ecb612(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v21: i64;
	let mut v28: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v433: u64;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v435: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v437: u64;
	let mut v129: R<2>;
	let mut v439: u64;
	let mut v130: R<2>;
	let mut v131: i64;
	let mut v133: R<2>;
	let mut v441: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v443: u64;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v445: u64;
	let mut v144: R<2>;
	let mut v447: u64;
	let mut v147: R<2>;
	let mut v449: u64;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v451: u64;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v172: bool;
	let mut v158: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v174: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v206: bool;
	let mut v341: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v228: u64;
	let mut v453: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v455: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v457: u64;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v459: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v461: u64;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v463: u64;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v465: u64;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v467: u64;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v469: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v471: u64;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v349: u64;
	let mut v351: u64;
	let mut v352: u32;
	let mut v353: u64;
	let mut v354: u32;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v366: u64;
	let mut v473: u64;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v475: u64;
	let mut v375: R<2>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v477: u64;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v479: u64;
	let mut v389: R<2>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v481: u64;
	let mut v396: R<2>;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v483: u64;
	let mut v403: R<2>;
	let mut v405: R<1>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v485: u64;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v331: u32;
	let mut v334: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v429: u32;
	v6 = k;
	v10 = 0u32;
	v21 = 0i64;
	v28 = 0u64;
	v37 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v39 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v42 = a0.wrapping_add(240u64);
	v43 = (((v42 as u64)) as *const u64).read_unaligned();
	v44 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v37 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v45 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v37 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v46 = i645895eb78745ba6(cx, fp.wrapping_add(36864), v6, v42, v39, v44);
	v48 = ceq_r(v46, splat(0u32 as u32));
	v49 = and_r(v6, v48);
	v50 = bic_r(v6, v49);
	v51 = any(&v50);
	if v51 {
		'b5: {
			v53 = fla((fp as u64).wrapping_add(12288), 32);
			if ((v41 == 2u32)) {
				v58 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v45, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v61 = v58;
				break 'b5;
			} else {
				v61 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v62 = fla((fp as u64).wrapping_add(13312), 32);
			ib47e78b766a0f23a(cx, fp.wrapping_add(36864), v50, v42, v44, 0u32, v61);
			v64 = fla((fp as u64).wrapping_add(41984), 32);
			cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(41984), &v50, 32);
			cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(13312), &v50, 32);
			v68 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v70 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v72 = sub_r(mul_r(v45, splat(128u32 as u32)), v68);
			v73 = add_r(v72, splat(128u32 as u32));
			v75 = clt_r(v70, v73);
			v76 = bic_r(v50, v75);
			v77 = bsl_r(v76, v73, v70);
			v78 = ceq_r(v46, splat(6u32 as u32));
			v79 = i18c41cdb741bac19(cx, fp.wrapping_add(36864), v50, splat64(a0 as u64), v53, splat(0u32 as u32));
			v80 = i726ad699ee96cdc4(cx, fp.wrapping_add(36864), v50, splat64(a0 as u64), v53, splat(0u32 as u32), v78);
			v81 = sub_r(v70, splat(1u32 as u32));
			v82 = i18c41cdb741bac19(cx, fp.wrapping_add(36864), v50, splat64(a0 as u64), v53, v81);
			v83 = i726ad699ee96cdc4(cx, fp.wrapping_add(36864), v50, splat64(a0 as u64), v53, v81, v78);
			v84 = cgt_r(v72, splat(0u32 as u32));
			v85 = v84;
			v86 = and_r(v50, v85);
			v87 = bic_r(v50, v85);
			v88 = any(&v86);
			if v88 {
				v91 = i18c41cdb741bac19(cx, fp.wrapping_add(36864), v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)));
				v94 = v91;
				break 'b8;
			} else {
				v94 = splat64(v21 as u64);
				break 'b8;
			}
		}
		'b11: {
			v95 = bsl_w(v87, splat64((0i64 as i64) as u64), v94);
			if v88 {
				v98 = i726ad699ee96cdc4(cx, fp.wrapping_add(36864), v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)), v78);
				v101 = v98;
				break 'b11;
			} else {
				v101 = splat64(v21 as u64);
				break 'b11;
			}
		}
		v102 = bsl_w(v87, splat64((0i64 as i64) as u64), v101);
		(v104, v105) = (v50, 0u32);
		'l12: loop {
			'b17: {
				v106 = any(&v104);
				if v106 {
					v109 = clt_r(splat(v105 as u32), v46);
					v110 = and_r(v104, v109);
					v111 = any(&v110);
					if v111 {
						v114 = fla((fp as u64).wrapping_add(15104), 4);
						v115 = (v105 as u64);
						v116 = v115.wrapping_mul(8u64);
						v433 = v116.wrapping_shl(5u64 as u32);
						v117 = add64(v114, splat64(v433 as u64));
						v118 = i95c5a7e21c579cf5(cx, fp.wrapping_add(36864), v110, v105, v79, v80);
						{ let v: R<2> = v118; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v120 = fla((fp as u64).wrapping_add(16640), 4);
						v435 = v116.wrapping_shl(5u64 as u32);
						v121 = add64(v120, splat64(v435 as u64));
						v122 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v433 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
						v123 = i95c5a7e21c579cf5(cx, fp.wrapping_add(36864), v110, v105, v82, v83);
						v124 = i29ad0da6948802d5(cx, fp.wrapping_add(36864), v110, v122, v123, v70);
						{ let v: R<2> = v124; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v435 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v435 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v435 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v435 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v126 = fla((fp as u64).wrapping_add(18176), 4);
						v437 = v116.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v437 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v437 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v437 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v437 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v129 = fla((fp as u64).wrapping_add(19712), 4);
						v439 = v116.wrapping_shl(5u64 as u32);
						v130 = add64(v129, splat64(v439 as u64));
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let v: R<2> = splat64(v131 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v439 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v439 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v439 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v439 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v133 = fla((fp as u64).wrapping_add(21248), 4);
						v441 = v116.wrapping_shl(5u64 as u32);
						v134 = add64(v133, splat64(v441 as u64));
						v135 = i95c5a7e21c579cf5(cx, fp.wrapping_add(36864), v110, v105, v95, v102);
						{ let v: R<2> = v135; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v441 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v441 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v441 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v441 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v137 = fla((fp as u64).wrapping_add(22784), 4);
						v443 = v116.wrapping_shl(5u64 as u32);
						v138 = add64(v137, splat64(v443 as u64));
						{ let v: R<2> = splat64(((!0u64)) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v443 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v443 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v443 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v443 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v141 = fla((fp as u64).wrapping_add(25856), 4);
						v445 = v116.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v445 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v445 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v445 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v445 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v144 = fla((fp as u64).wrapping_add(24320), 4);
						v447 = v116.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v447 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v447 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v447 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v447 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v147 = fla((fp as u64).wrapping_add(27392), 4);
						v449 = v116.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64(v131 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v449 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v449 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v449 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v449 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v150 = fla((fp as u64).wrapping_add(28928), 4);
						v151 = v115.wrapping_mul(4u64);
						v451 = v151.wrapping_shl(5u64 as u32);
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v451 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v110, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v451 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v154 = bic_r(v110, v49);
						v155 = any(&v154);
						if v155 {
							v158 = v105.wrapping_add(1u32);
							(v104, v105) = (v154, v158);
							continue 'l12;
						} else {
							(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
							break 'b17;
						}
					} else {
						(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
						break 'b17;
					}
				} else {
					(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v172 = any(&v161);
					if v172 {
						v177 = clt_r(v162, v77);
						v178 = and_r(v161, v177);
						v179 = any(&v178);
						if v179 {
							v182 = i8ba55fed7b880e46(cx, fp.wrapping_add(36864), v178, a0, v53, v162);
							v183 = ibeac6b365cbf0bf1(cx, fp.wrapping_add(36864), v178, a0, v53, v162, v78);
							v184 = v182;
							v187 = sub64(v184, v183);
							v188 = eor_r(v182, v183);
							v194 = bsl_r(v178, orr_r(v163, and_r(v78, lt64s(and_r(v188, eor_r(v182, v187)), splat64((0i64 as i64) as u64)))), v163);
							(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v178, 0u32, v165, v166, v167, v168, v169, v170, v171);
							'l25: loop {
								'b33: {
									v206 = any(&v197);
									if v206 {
										v220 = clt_r(splat(v198 as u32), v46);
										v221 = and_r(v197, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i95c5a7e21c579cf5(cx, fp.wrapping_add(36864), v221, v198, v182, v183);
											v226 = fla((fp as u64).wrapping_add(18176), 4);
											v227 = (v198 as u64);
											v228 = v227.wrapping_mul(8u64);
											v453 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v453 as u64));
											v230 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v232 = lt64s(v225, v230);
											v233 = and_r(v221, v232);
											v234 = bic_r(v221, v232);
											v235 = bsl_w(v233, v225, v199);
											v236 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v237 = bsl_w(v234, v236, v235);
											{ let v: R<2> = v237; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v453 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v239 = fla((fp as u64).wrapping_add(19712), 4);
											v455 = v228.wrapping_shl(5u64 as u32);
											v240 = add64(v239, splat64(v455 as u64));
											v241 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v243 = lt64s(v241, v225);
											v244 = and_r(v221, v243);
											v245 = bic_r(v221, v243);
											v246 = bsl_w(v244, v225, v200);
											v247 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v248 = bsl_w(v245, v247, v246);
											{ let v: R<2> = v248; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v455 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v250 = fla((fp as u64).wrapping_add(28928), 4);
											v251 = v227.wrapping_mul(4u64);
											v457 = v251.wrapping_shl(5u64 as u32);
											v252 = add64(v250, splat64(v457 as u64));
											v253 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
											v254 = v253;
											v255 = bic_r(v221, v254);
											v256 = fla((fp as u64).wrapping_add(21248), 4);
											v459 = v228.wrapping_shl(5u64 as u32);
											v257 = add64(v256, splat64(v459 as u64));
											v258 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v261 = orr_r(v253, ne64(v225, v258));
											v262 = and_r(v221, v261);
											v263 = bic_r(v221, v261);
											v265 = bsl_r(v263, splat(0u32 as u32), bsl_r(v262, splat(1u32 as u32), v201));
											v266 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v457 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
											{ let v = add_r(v266, v265); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v457 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v457 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v225; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248).wrapping_add((v459 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v270 = fla((fp as u64).wrapping_add(33280), 16);
											v271 = fla((fp as u64).wrapping_add(15104), 4);
											v461 = v228.wrapping_shl(5u64 as u32);
											v273 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v461 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104).wrapping_add((v461 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v274 = fla((fp as u64).wrapping_add(16640), 4);
											v463 = v228.wrapping_shl(5u64 as u32);
											v276 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v463 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16640).wrapping_add((v463 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											v277 = fla((fp as u64).wrapping_add(33792), 16);
											ie446cc038d2f6857(cx, fp.wrapping_add(36864), v221, v225, v273, v162, v276);
											v279 = fla((fp as u64).wrapping_add(41472), 16);
											cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(41472), &v221, 16);
											cpyb((fp as u64).wrapping_add(33280), (fp as u64).wrapping_add(33792), &v221, 16);
											v282 = fla((fp as u64).wrapping_add(34304), 16);
											v283 = fla((fp as u64).wrapping_add(22784), 4);
											v465 = v228.wrapping_shl(5u64 as u32);
											v284 = add64(v283, splat64(v465 as u64));
											v285 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											stj_u64(v221, v285, |j| (((fp as u64).wrapping_add(34304)).wrapping_add(j as u64 * 16)) as *mut u8);
											v287 = fla((fp as u64).wrapping_add(34312), 16);
											v288 = fla((fp as u64).wrapping_add(25856), 4);
											v467 = v228.wrapping_shl(5u64 as u32);
											v289 = add64(v288, splat64(v467 as u64));
											v290 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											stj_u64(v221, v290, |j| (((fp as u64).wrapping_add(34312)).wrapping_add(j as u64 * 16)) as *mut u8);
											v292 = fla((fp as u64).wrapping_add(34816), 16);
											v293 = fla((fp as u64).wrapping_add(24320), 4);
											v469 = v228.wrapping_shl(5u64 as u32);
											v294 = add64(v293, splat64(v469 as u64));
											v295 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											stj_u64(v221, v295, |j| (((fp as u64).wrapping_add(34816)).wrapping_add(j as u64 * 16)) as *mut u8);
											v297 = fla((fp as u64).wrapping_add(34824), 16);
											v298 = fla((fp as u64).wrapping_add(27392), 4);
											v471 = v228.wrapping_shl(5u64 as u32);
											v299 = add64(v298, splat64(v471 as u64));
											v300 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
											stj_u64(v221, v300, |j| (((fp as u64).wrapping_add(34824)).wrapping_add(j as u64 * 16)) as *mut u8);
											v302 = fla((fp as u64).wrapping_add(35328), 16);
											i56ab771ea009f6a4(cx, fp.wrapping_add(36864), v221, v282, v270);
											v304 = fla((fp as u64).wrapping_add(38400), 16);
											cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(35328), &v221, 16);
											v308 = ld_u64(((fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v310 = ld_u64(((fp as u64).wrapping_add(35328).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v311 = bsl_w(v221, v308, v202);
											v312 = bsl_w(v221, v310, v203);
											v313 = fla((fp as u64).wrapping_add(35840), 16);
											ief4629231f3990e4(cx, fp.wrapping_add(36864), v221, v292, v270);
											cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35840), &v221, 16);
											v318 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v320 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v321 = bsl_w(v221, v318, v204);
											v322 = bsl_w(v221, v320, v205);
											{ let v: R<2> = v311; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v465 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v312; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v467 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v321; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v469 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v322; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v221, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v471 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v327 = bic_r(v221, v49);
											v328 = any(&v327);
											if v328 {
												v331 = v198.wrapping_add(1u32);
												(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v327, v331, v237, v248, v265, v311, v312, v321, v322);
												continue 'l25;
											} else {
												(v208, v209, v210, v211, v212, v213, v214) = (v237, v248, v265, v311, v312, v321, v322);
												break 'b33;
											}
										} else {
											(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
											break 'b33;
										}
									} else {
										(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
										break 'b33;
									}
								}
								v215 = bic_r(v178, v49);
								v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v164);
								v217 = any(&v215);
								if v217 {
									v334 = add_r(v162, splat(1u32 as u32));
									(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v215, v334, v194, v216, v208, v209, v210, v211, v212, v213, v214);
									continue 'l17;
								} else {
									v174 = v194;
									break 'b24;
								}
							}
						} else {
							v174 = v163;
							break 'b24;
						}
					} else {
						v174 = v163;
						break 'b24;
					}
				}
				(v337, v338, v339, v340) = (v50, 0u32, splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v341 = any(&v337);
					if v341 {
						v344 = clt_r(splat(v338 as u32), v46);
						v345 = and_r(v337, v344);
						v346 = any(&v345);
						if v346 {
							'b42: {
								v349 = (fp as u64).wrapping_add(36864);
								core::ptr::copy((v42 as u64) as *const u8, (v349 as u64) as *mut u8, 104);
								v351 = (fp as u64).wrapping_add(36900);
								v352 = (((v351 as u64)) as *const u32).read_unaligned();
								v353 = (fp as u64).wrapping_add(36952);
								v354 = (((v353 as u64)) as *const u32).read_unaligned();
								v361 = bsl_r(v345, add_r(splat(v352 as u32), mul_r(add_r(mul_r(add_r(mul_r(v44, splat(v354 as u32)), v45), splat(6u32 as u32)), splat(v338 as u32)), splat(64u32 as u32))), v339);
								v363 = add64(splat64(v43 as u64), cat_w(v361, R([vdupq_n_u32(0); 1])));
								v364 = fla((fp as u64).wrapping_add(18176), 4);
								v365 = (v338 as u64);
								v366 = v365.wrapping_mul(8u64);
								v473 = v366.wrapping_shl(5u64 as u32);
								v368 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v473 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176).wrapping_add((v473 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v361); stj_u64(v345, v368, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v370 = add_r(v361, splat(8u32 as u32));
								v372 = add64(splat64(v43 as u64), cat_w(v370, R([vdupq_n_u32(0); 1])));
								v373 = fla((fp as u64).wrapping_add(19712), 4);
								v475 = v366.wrapping_shl(5u64 as u32);
								v375 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v475 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712).wrapping_add((v475 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v370); stj_u64(v345, v375, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(v361, splat(16u32 as u32));
								v379 = add64(splat64(v43 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
								v380 = fla((fp as u64).wrapping_add(22784), 4);
								v477 = v366.wrapping_shl(5u64 as u32);
								v382 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v477 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22784).wrapping_add((v477 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v377); stj_u64(v345, v382, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v384 = add_r(v361, splat(24u32 as u32));
								v386 = add64(splat64(v43 as u64), cat_w(v384, R([vdupq_n_u32(0); 1])));
								v387 = fla((fp as u64).wrapping_add(25856), 4);
								v479 = v366.wrapping_shl(5u64 as u32);
								v389 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25856).wrapping_add((v479 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v384); stj_u64(v345, v389, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v391 = add_r(v361, splat(32u32 as u32));
								v393 = add64(splat64(v43 as u64), cat_w(v391, R([vdupq_n_u32(0); 1])));
								v394 = fla((fp as u64).wrapping_add(24320), 4);
								v481 = v366.wrapping_shl(5u64 as u32);
								v396 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v481 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v391); stj_u64(v345, v396, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v398 = add_r(v361, splat(40u32 as u32));
								v400 = add64(splat64(v43 as u64), cat_w(v398, R([vdupq_n_u32(0); 1])));
								v401 = fla((fp as u64).wrapping_add(27392), 4);
								v483 = v366.wrapping_shl(5u64 as u32);
								v403 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v483 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(27392).wrapping_add((v483 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								{ let i = words1(v398); stj_u64(v345, v403, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v405 = add_r(v361, splat(56u32 as u32));
								v407 = add64(splat64(v43 as u64), cat_w(v405, R([vdupq_n_u32(0); 1])));
								v408 = fla((fp as u64).wrapping_add(28928), 4);
								v409 = v365.wrapping_mul(4u64);
								v485 = v409.wrapping_shl(5u64 as u32);
								v411 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(28928).wrapping_add((v485 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
								v412 = (v338 == 0u32);
								if v412 {
									v415 = bsl_r(v345, v174, splat(if v412 { u32::MAX } else { 0 }));
									v418 = v415;
									break 'b42;
								} else {
									v418 = splat(if v412 { u32::MAX } else { 0 });
									break 'b42;
								}
							}
							v419 = v418;
							v420 = and_r(v345, v419);
							v421 = bic_r(v345, v419);
							v423 = bsl_r(v421, splat(0u32 as u32), bsl_r(v420, splat(65536u32 as u32), v340));
							{ let i = words1(v405); stj_u32(v345, orr_r(v411, v423), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v426 = bic_r(v345, v49);
							v427 = any(&v426);
							if v427 {
								v429 = v338.wrapping_add(1u32);
								(v337, v338, v339, v340) = (v426, v429, v361, v423);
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
			}
		}
	} else {
		return ;
	}
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a800424530197a7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64) -> bool {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v23: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: i64;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: u64;
	let mut v40: i64;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: u64;
	let mut v65: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v67: bool;
	let mut v51: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v86: bool;
	let mut v54: u64;
	let mut v55: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23) = (0u32, v15, v10);
			'l3: loop {
				'b9: {
					v24 = a0.wrapping_add(1360u64);
					v27 = v24.wrapping_add((((v21 as u64)).wrapping_mul(16u64)));
					v29 = (((v27.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
					if ((v29 == a1)) {
						v39 = v27.wrapping_add(8u64);
						v40 = (((v39 as u64)) as *const i64).read_unaligned();
						(((v39 as u64)) as *mut i64).write_unaligned(v40.wrapping_add(a2));
						v43 = orr_r(v23, v5);
						(v46, v47) = (v43, true);
						break 'b9;
					} else {
						(v46, v47) = (v23, v22);
						break 'b9;
					}
				}
				v48 = bic_r(v5, v46);
				v49 = any(&v48);
				if v49 {
					v51 = v21.wrapping_add(1u32);
					if v49 {
						v54 = (v51 as u64);
						v55 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v54 < v55)) {
							(v21, v22, v23) = (v51, v47, v46);
							continue 'l3;
						} else {
							(v32, v33) = (v46, v47);
							break 'b4;
						}
					} else {
						(v32, v33) = (v46, v47);
						break 'b4;
					}
				} else {
					(v32, v33) = (v46, v47);
					break 'b4;
				}
			}
		} else {
			(v32, v33) = (v10, v15);
			break 'b4;
		}
	}
	'b12: {
		v34 = bic_r(v5, v32);
		v35 = any(&v34);
		if v35 {
			v61 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v61 == 64u64)) {
				v67 = if any(&v34) { false } else { v33 };
				v65 = v67;
				break 'b12;
			} else {
				if v35 {
					v70 = a0.wrapping_add(1360u64);
					v71 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v70.wrapping_add((((v71 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(a1);
					v77 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v70.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v83 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v83.wrapping_add(1u64));
					v86 = if any(&v34) { true } else { v33 };
					v65 = v86;
					break 'b12;
				} else {
					v65 = v33;
					break 'b12;
				}
			}
		} else {
			v65 = v33;
			break 'b12;
		}
	}
	return v65;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6af3800db1be0613(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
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
		v17 = ibb2352185431180b(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = ibb2352185431180b(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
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

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b17791b47469065(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ie108a7a9ec0b4d51(cx, fp.wrapping_add(0), v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b2ed10a76f33127(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i871cc51222b99598(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b4740961ec64ecd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla((fp as u64).wrapping_add(6912), 352);
	v10 = (fp as u64).wrapping_add(18176);
	ie3d41a72a487e20a(cx, fp.wrapping_add(40960), v1, a0, a1);
	v12 = (fp as u64).wrapping_add(58368);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 352);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 352), [(v10 as u64); 16], &v1, 352);
	v15 = fla((fp as u64).wrapping_add(7212), 352);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7212)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(7192), 352);
	v18 = (a2 as u64);
	stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 352)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(7176), 352);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 352)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(7184), 352);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 352)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(29696), 352);
	cpyb((fp as u64).wrapping_add(29696), (fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7b00ef4511b4f3(cx: Cx) {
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
	i381bf772d1a6f85f(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

