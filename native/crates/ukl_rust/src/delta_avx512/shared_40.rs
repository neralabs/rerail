//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_pv_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca869cc641d5385(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: i64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v31: R<1>;
	let mut v32: i64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v11 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v12 = ceq_r(a3, splat(4294967294u32 as u32));
		v13 = v12;
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i2fe69ab01c73e556(cx, fp.wrapping_add(9728), v14, a0, a1, a3);
			v18 = bsl_r(v14, v17, v12);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v12;
			break 'b3;
		}
	}
	'b6: {
		v22 = v21;
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 as i64);
			(v31, v32) = (v23, v28);
			break 'b6;
		} else {
			(v31, v32) = (v6, v8);
			break 'b6;
		}
	}
	'b9: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			v36 = ib1c45eee33ebe147(cx, fp.wrapping_add(9728), v33, a0, v11, a3, 4u32);
			v37 = bsl_w(v33, v36, splat64(v32 as u64));
			v40 = v37;
			break 'b9;
		} else {
			v40 = splat64(v32 as u64);
			break 'b9;
		}
	}
	return v40;
}

/// `wave_head_groups_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cf64acfc0f6dcdb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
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
				v66 = i87057725da760e23(cx, fp.wrapping_add(27136), v58, v64);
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
								v141 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d2f3aa749c26f05(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v60: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(57856);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(37888), v2, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i69bb0c54529c180e(cx, fp.wrapping_add(37888), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(21248);
		v25 = (fp as u64).wrapping_add(40960);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(37888), v2, v23, v20, v24.wrapping_sub(v25));
		v28 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = i69bb0c54529c180e(cx, fp.wrapping_add(37888), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(37888);
		core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v39 = (((v30 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (fp as u64).wrapping_add(25600);
				v43 = (fp as u64).wrapping_add(47616);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v42.wrapping_sub(v43));
				v46 = (((v42 as u64)) as *const u32).read_unaligned();
				v47 = (fp as u64).wrapping_add(26368);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v47.wrapping_sub(v43));
				v51 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v52 = v46.wrapping_add(v51);
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v54 = (((v30 as u64)) as *const u64).read_unaligned();
				v56 = (((v54.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v57 = v52.wrapping_mul(v56);
				if ((v41 > v57)) {
					v64 = v41;
					break 'b6;
				} else {
					v64 = v57;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(27136);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v65.wrapping_sub(v43));
				v68 = (((v65 as u64)) as *const u32).read_unaligned();
				v69 = (fp as u64).wrapping_add(27904);
				v70 = (fp as u64).wrapping_add(62976);
				icff8a4d7159daa91(cx, fp.wrapping_add(37888), v2, v13, v29, v69.wrapping_sub(v70));
				v74 = (((v69.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				v76 = v68.wrapping_mul(v74.wrapping_add(1u32));
				if ((v64 > v76)) {
					v81 = v64;
					break 'b9;
				} else {
					v81 = v76;
					break 'b9;
				}
			}
			v82 = ibd5740c6bc4ee988(cx, fp.wrapping_add(37888), v2, v18);
			core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v84 = (((v30 as u64)) as *const u64).read_unaligned();
			v86 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v87 = v82.wrapping_mul(v86);
			if ((v81 > v87)) {
				v60 = v81;
				break 'b3;
			} else {
				v60 = v87;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d343e2404df841b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v304: u64;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v312: u64;
	let mut v314: u64;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v337: u64;
	let mut v339: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v355: bool;
	let mut v411: u64;
	let mut v413: u64;
	let mut v414: u32;
	let mut v415: bool;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v423: bool;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: bool;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v370: u64;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v375: R<1>;
	let mut v426: R<1>;
	let mut v204: bool;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v387: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v408: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v508: bool;
	let mut v565: u64;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v576: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v286: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v579: R<2>;
	let mut v580: u64;
	let mut v581: u64;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v577: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v594: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v612: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v680: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v695: R<2>;
	let mut v696: u64;
	let mut v697: u64;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v706: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v721: bool;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v842: bool;
	let mut v751: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v860: R<1>;
	let mut v769: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v785: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v893: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: u32;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: u32;
	'b3: {
		v3 = k;
		v18 = 0u32;
		v35 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(39424), v3, v35, v43);
		if a6 {
			v46 = add_r(a2, splat(8u32 as u32));
			v49 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v46), 1);
			v50 = sub_r(v49, splat(1u32 as u32));
			v53 = v50;
			break 'b3;
		} else {
			v53 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v55 = ceq_r(v44, splat(4294967295u32 as u32));
		v56 = and_r(v3, v55);
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			'b11: {
				v60 = add_r(a2, splat(12u32 as u32));
				v62 = add64(splat64(v37 as u64), cat_w(v60, R([vdupq_n_u32(0); 1])));
				v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v60), 1);
				v67 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v68, v60), 1);
						v76 = and_r(R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v77 = v39.wrapping_add(324u64);
						v78 = (((v77 as u64)) as *const u32).read_unaligned();
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v78 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v68, v82), 1);
						v87 = i6ecc327aca2e85f6(cx, fp.wrapping_add(39424), v68, a0, a1, v44, v76, v85);
						v88 = a0.wrapping_add(200u64);
						v89 = id7f0179b6aeeb19b(cx, fp.wrapping_add(39424), v68, v35, v88, v44);
						v91 = ceq_r(v87, splat(4294967295u32 as u32));
						v92 = and_r(v68, v91);
						v93 = any(&v92);
						if v93 {
							'b17: {
								v103 = cne_r(v89, splat(4294967295u32 as u32));
								v104 = and_r(v92, v103);
								v105 = bic_r(v92, v103);
								v106 = any(&v104);
								if v106 {
									v114 = if85af53aa81cf65d(cx, fp.wrapping_add(39424), v104, a0, a1, a2, v89, a3, a4, a5, 0u32);
									v117 = v114;
									break 'b17;
								} else {
									v117 = splat(v18 as u32);
									break 'b17;
								}
							}
							v119 = bsl_r(v92, bsl_r(v105, splat(0u32 as u32), v117), splat(0u32 as u32));
							v120 = orr_r(v56, v92);
							(v109, v110) = (v120, v119);
							break 'b14;
						} else {
							(v109, v110) = (v56, splat(0u32 as u32));
							break 'b14;
						}
					}
					v111 = bic_r(v68, v109);
					v112 = any(&v111);
					if v112 {
						v122 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v111, v60), 1);
						v125 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v122.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
						v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v132 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v111, v129), 1);
						v133 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v125, v133);
						v136 = and_r(v111, v135);
						v137 = bsl_r(v136, splat(0u32 as u32), v110);
						v138 = orr_r(v109, v136);
						v139 = bic_r(v111, v138);
						v140 = any(&v139);
						if v140 {
							'b34: {
								v143 = v125;
								v144 = and_r(v139, v143);
								v145 = bic_r(v139, v143);
								v146 = any(&v144);
								if v146 {
									v149 = v133;
									v150 = bic_r(v144, v149);
									v151 = any(&v150);
									if v151 {
										v165 = fla((fp as u64).wrapping_add(45312), 80);
										v166 = (fp as u64).wrapping_add(45312);
										v167 = (fp as u64).wrapping_add(57344);
										i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v150, a0, v132, v166.wrapping_sub(v167));
										v171 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v172 = bsl_r(v150, v171, splat(0u32 as u32));
										v154 = v172;
										break 'b34;
									} else {
										v154 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v154 = splat(v18 as u32);
									break 'b34;
								}
							}
							'b45: {
								v155 = bsl_r(v145, splat(0u32 as u32), v154);
								v156 = id7f0179b6aeeb19b(cx, fp.wrapping_add(39424), v139, v35, v88, v44);
								v157 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v139, v60), 1);
								v160 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v139, v161);
								v163 = any(&v162);
								if v163 {
									v175 = (((v77 as u64)) as *const u32).read_unaligned();
									v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), a1), splat(2u32 as u32))));
									v182 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v162, v179), 1);
									v185 = bsl_r(v162, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v160);
									v188 = v185;
									break 'b45;
								} else {
									v188 = v160;
									break 'b45;
								}
							}
							v189 = fla((fp as u64).wrapping_add(13568), 384);
							v190 = fla((fp as u64).wrapping_add(25856), 384);
							v191 = (fp as u64).wrapping_add(25856);
							v192 = (fp as u64).wrapping_add(75776);
							i5d8799be08efec6f(cx, fp.wrapping_add(39424), v139, a0, a1, a2, v44, v87, v191.wrapping_sub(v192));
							cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v139, 384);
							i835011a9901a8c30(cx, fp.wrapping_add(39424), v139, splat64(a0 as u64), a1, v189, a2, v44, v156);
							v197 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v139, v189);
							(v199, v200, v201, v202, v203) = (v139, v197, v138, splat(0u32 as u32), v137);
							'l50: loop {
								'b62: {
									v204 = any(&v199);
									if v204 {
										v213 = cne_r(v200, splat(4294967295u32 as u32));
										v214 = and_r(v199, v213);
										v215 = any(&v214);
										if v215 {
											'b77: {
												v218 = and_r(v214, v143);
												v219 = any(&v218);
												if v219 {
													'b83: {
														v222 = cge_r(v200, v155);
														v223 = v222;
														v224 = bic_r(v218, v223);
														v225 = any(&v224);
														if v225 {
															v235 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v224, a0, v132, v200);
															v237 = bsl_r(v224, ceq_r(v235, R([vdupq_n_u32(0); 1])), v222);
															v240 = v237;
															break 'b83;
														} else {
															v240 = v222;
															break 'b83;
														}
													}
													v241 = bsl_r(v218, v240, v125);
													v228 = v241;
													break 'b77;
												} else {
													v228 = v125;
													break 'b77;
												}
											}
											'b92: {
												v229 = v228;
												v230 = and_r(v214, v229);
												v231 = bic_r(v214, v230);
												v232 = bic_r(v231, v201);
												v233 = any(&v232);
												if v233 {
													v243 = i20bb5158e64a766a(cx, fp.wrapping_add(50688), v232, a0, a1, a2, v44, v87, v200, splat(4294967295u32 as u32));
													v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
													v246 = and_r(v232, v245);
													v247 = orr_r(v230, v246);
													v248 = bic_r(v232, v247);
													v249 = bic_r(v248, v201);
													v250 = any(&v249);
													if v250 {
														'b107: {
															v259 = cne_r(v156, splat(4294967295u32 as u32));
															v260 = v259;
															v261 = and_r(v249, v260);
															v262 = any(&v261);
															if v262 {
																v265 = i020ede79e880d72f(cx, fp.wrapping_add(39424), v261, a0, v35, v88, v44, v156, v87, v200, v188);
																v267 = bsl_r(v261, ceq_r(v265, R([vdupq_n_u32(0); 1])), v259);
																v270 = v267;
																break 'b107;
															} else {
																v270 = v259;
																break 'b107;
															}
														}
														v271 = v270;
														v272 = and_r(v249, v271);
														v273 = orr_r(v247, v272);
														v274 = bic_r(v249, v273);
														v275 = bic_r(v274, v201);
														v276 = any(&v275);
														if v276 {
															v278 = ie76ec5c71715b1e7(cx, fp.wrapping_add(39424), v275, a0, a1, a2, v200, splat((1i64 as i32) as u32), a4, a5, v202);
															v279 = bsl_r(v275, v278, v202);
															if a3 {
																v282 = bsl_r(v275, v278, v203);
																v283 = orr_r(v201, v275);
																(v253, v254, v255) = (v283, v279, v282);
																break 'b92;
															} else {
																(v253, v254, v255) = (v201, v279, v203);
																break 'b92;
															}
														} else {
															(v253, v254, v255) = (v201, v202, v203);
															break 'b92;
														}
													} else {
														(v253, v254, v255) = (v201, v202, v203);
														break 'b92;
													}
												} else {
													(v253, v254, v255) = (v201, v202, v203);
													break 'b92;
												}
											}
											v256 = bic_r(v214, v253);
											v257 = any(&v256);
											if v257 {
												v286 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v256, v189);
												(v199, v200, v201, v202, v203) = (v256, v286, v253, v254, v255);
												continue 'l50;
											} else {
												(v206, v207, v208) = (v253, v254, v255);
												break 'b62;
											}
										} else {
											(v206, v207, v208) = (v201, v202, v203);
											break 'b62;
										}
									} else {
										(v206, v207, v208) = (v201, v202, v203);
										break 'b62;
									}
								}
								v209 = bic_r(v139, v206);
								v210 = any(&v209);
								if v210 {
									'b86: {
										v290 = cne_r(v156, splat(4294967295u32 as u32));
										v291 = and_r(v209, v290);
										v292 = bic_r(v209, v290);
										v293 = any(&v291);
										if v293 {
											v296 = i4acbb861c9d9fb52(cx, fp.wrapping_add(39424), v291, a0, a1, a2, v156, a3, a4, a5, v207);
											v299 = v296;
											break 'b86;
										} else {
											v299 = splat(v18 as u32);
											break 'b86;
										}
									}
									v301 = bsl_r(v209, bsl_r(v292, v207, v299), v208);
									v302 = orr_r(v206, v209);
									(v96, v97, v98) = (v302, v301, v207);
									break 'b11;
								} else {
									(v96, v97, v98) = (v206, v208, v207);
									break 'b11;
								}
							}
						} else {
							(v96, v97, v98) = (v138, v137, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v96, v97, v98) = (v109, v110, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v96, v97, v98) = (v56, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v99 = bic_r(v57, v96);
			v100 = any(&v99);
			if v100 {
				'b26: {
					v304 = a0.wrapping_add(200u64);
					v305 = ie625f28ae00be32c(cx, fp.wrapping_add(39424), v99, v35, v304, v44);
					v307 = cne_r(v305, splat(4294967295u32 as u32));
					v308 = and_r(v99, v307);
					v309 = any(&v308);
					if v309 {
						v312 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v312 as u64) as *mut u8, 56);
						v314 = (fp as u64).wrapping_add(39432);
						v315 = (((v314 as u64)) as *const u64).read_unaligned();
						v317 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v305));
						v320 = ldg_u32_o((0u64.wrapping_add((v315 as u64))) as *const u8, ix_on(v308, v317), 1);
						v321 = i3ef6c1b953b7e901(cx, fp.wrapping_add(39424), v308, v304, v305);
						v323 = cge_r(v320, v321);
						v324 = and_r(v308, v323);
						v325 = bsl_r(v324, splat(0u32 as u32), v97);
						v326 = orr_r(v96, v324);
						v327 = bic_r(v308, v326);
						v328 = any(&v327);
						if v328 {
							v337 = (fp as u64).wrapping_add(45056);
							core::ptr::copy((v304 as u64) as *const u8, (v337 as u64) as *mut u8, 56);
							v339 = (((v337 as u64)) as *const u64).read_unaligned();
							v340 = (fp as u64).wrapping_add(45088);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = add_r(splat(v341 as u32), v305);
							v346 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v339 as u64))) as *const u32, v342.0[r], v327.0[r]) }]);
							v347 = i7a377461558249a5(cx, fp.wrapping_add(47616), v327, a0, v346);
							(v350, v351, v352, v353, v354) = (v327, v320, v326, v98, v325);
							'l29: loop {
								'b43: {
									v355 = any(&v350);
									if v355 {
										v365 = clt_r(v351, v321);
										v366 = and_r(v350, v365);
										v367 = any(&v366);
										if v367 {
											'b51: {
												v370 = i87057725da760e23(cx, fp.wrapping_add(39424), v366, a0);
												if ((v370 != 0u64)) {
													{ let b = bits(&v366); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v370.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b51;
												} else {
													break 'b51;
												}
											}
											'b65: {
												v378 = ibc8bc5270656860a(cx, fp.wrapping_add(39424), v366, splat64(a0 as u64), a1, a2, v347, v351);
												v380 = ceq_r(v378, R([vdupq_n_u32(0); 1]));
												v381 = and_r(v366, v380);
												v382 = bic_r(v366, v381);
												v383 = bic_r(v382, v352);
												v384 = any(&v383);
												if v384 {
													v387 = lda_u64(add64(v347, splat64(600u64 as u64)), v383);
													v393 = lda_u32(add64(v347, add64(v387, mul64(splat64(4u64 as u64), cat_w(v351, R([vdupq_n_u32(0); 1]))))), v383);
													v394 = ie76ec5c71715b1e7(cx, fp.wrapping_add(39424), v383, a0, a1, a2, v351, v393, a4, a5, v353);
													v395 = bsl_r(v383, v394, v353);
													if a3 {
														v404 = bsl_r(v383, v394, v354);
														v405 = orr_r(v352, v383);
														(v398, v399, v400) = (v405, v395, v404);
														break 'b65;
													} else {
														(v398, v399, v400) = (v352, v395, v354);
														break 'b65;
													}
												} else {
													(v398, v399, v400) = (v352, v353, v354);
													break 'b65;
												}
											}
											v401 = bic_r(v366, v398);
											v402 = any(&v401);
											if v402 {
												v408 = add_r(v351, splat(1u32 as u32));
												(v350, v351, v352, v353, v354) = (v401, v408, v398, v399, v400);
												continue 'l29;
											} else {
												(v357, v358, v359) = (v398, v399, v400);
												break 'b43;
											}
										} else {
											(v357, v358, v359) = (v352, v353, v354);
											break 'b43;
										}
									} else {
										(v357, v358, v359) = (v352, v353, v354);
										break 'b43;
									}
								}
								v360 = bic_r(v327, v357);
								v361 = bsl_r(v360, v358, v359);
								v362 = orr_r(v357, v360);
								(v331, v332, v333) = (v362, v361, v358);
								break 'b26;
							}
						} else {
							(v331, v332, v333) = (v326, v325, v98);
							break 'b26;
						}
					} else {
						(v331, v332, v333) = (v96, v97, v98);
						break 'b26;
					}
				}
				v334 = bic_r(v99, v331);
				v335 = any(&v334);
				if v335 {
					'b44: {
						v411 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v411 as u64) as *mut u8, 56);
						v413 = (fp as u64).wrapping_add(39464);
						v414 = (((v413 as u64)) as *const u32).read_unaligned();
						v415 = (v414 <= 1u32);
						if v415 {
							v423 = v415;
							break 'b44;
						} else {
							v419 = (fp as u64).wrapping_add(39468);
							v420 = (((v419 as u64)) as *const u32).read_unaligned();
							v421 = (v420 == 2u32);
							v423 = v421;
							break 'b44;
						}
					}
					if ((!v423)) {
						v426 = bsl_r(v334, splat(0u32 as u32), v332);
						v72 = v426;
						break 'b8;
					} else {
						if v335 {
							'b66: {
								v429 = mul_r(splat(8u32 as u32), v44);
								v432 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								v435 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v432), 1);
								v438 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								v441 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v438), 1);
								v442 = ceq_r(v435, splat(4294967295u32 as u32));
								v443 = v442;
								v444 = bic_r(v334, v443);
								v445 = any(&v444);
								if v445 {
									v448 = fla((fp as u64).wrapping_add(45312), 80);
									v449 = (fp as u64).wrapping_add(45312);
									v450 = (fp as u64).wrapping_add(57344);
									i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v444, a0, v435, v449.wrapping_sub(v450));
									v454 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v455 = bsl_r(v444, v454, splat(0u32 as u32));
									v458 = v455;
									break 'b66;
								} else {
									v458 = splat(0u32 as u32);
									break 'b66;
								}
							}
							'b82: {
								v459 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v334, v60), 1);
								v463 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v459.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v464 = bic_r(v334, v463);
								v466 = bsl_r(v464, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v467 = ie824508dc89db98c(cx, fp.wrapping_add(39424), v334, a0, a1);
								v468 = v466;
								v469 = i5f9de38883d99901(cx, fp.wrapping_add(39424), v334, v304, v468, v467);
								v470 = sub_r(R([vdupq_n_u32(0); 1]), v468);
								v471 = i5f9de38883d99901(cx, fp.wrapping_add(39424), v334, v304, v470, v467);
								v473 = ceq_r(v441, splat(4294967295u32 as u32));
								v474 = and_r(v334, v473);
								v475 = any(&v474);
								if v475 {
									v479 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 1])));
									v480 = and_r(v474, v479);
									v481 = bsl_r(v480, splat(0u32 as u32), v332);
									v482 = orr_r(v331, v480);
									v483 = bic_r(v474, v482);
									v484 = any(&v483);
									if v484 {
										v493 = fla((fp as u64).wrapping_add(13824), 384);
										v494 = fla((fp as u64).wrapping_add(26112), 384);
										v495 = (fp as u64).wrapping_add(26112);
										v496 = (fp as u64).wrapping_add(57856);
										ica855d72ba1e090d(cx, fp.wrapping_add(39424), v483, a0, v435, v495.wrapping_sub(v496));
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v483, 384);
										v500 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v483, v493);
										(v503, v504, v505, v506, v507) = (v483, v500, v482, v333, v481);
										'l87: loop {
											'b103: {
												v508 = any(&v503);
												if v508 {
													v518 = cne_r(v504, splat(4294967295u32 as u32));
													v519 = and_r(v503, v518);
													v520 = any(&v519);
													if v520 {
														'b113: {
															v523 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v519, a0, a1, a2, v44, v435, v504, v53);
															v524 = ceq_r(v523, R([vdupq_n_u32(0); 1]));
															v525 = v524;
															v526 = bic_r(v519, v525);
															v527 = any(&v526);
															if v527 {
																v530 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v526, a0, a1, a2, v44, v504, (-1i64 as i32));
																v532 = bsl_r(v526, ceq_r(v530, R([vdupq_n_u32(0); 1])), v524);
																v535 = v532;
																break 'b113;
															} else {
																v535 = v524;
																break 'b113;
															}
														}
														'b125: {
															v536 = v535;
															v537 = and_r(v519, v536);
															v538 = bic_r(v519, v537);
															v539 = bic_r(v538, v505);
															v540 = any(&v539);
															if v540 {
																'b130: {
																	v542 = i641b1b5df66c7489(cx, fp.wrapping_add(39424), v539, a0, a1, a2, v44, a6, v504, v470, v435, a4, a5, v506);
																	v543 = bsl_r(v539, v542, v506);
																	if a3 {
																		v553 = bsl_r(v539, cgt_r(v543, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v556 = v553;
																		break 'b130;
																	} else {
																		v556 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b130;
																	}
																}
																v557 = v556;
																v558 = and_r(v539, v557);
																v559 = bsl_r(v558, v543, v507);
																v560 = orr_r(v505, v558);
																(v546, v547, v548) = (v560, v543, v559);
																break 'b125;
															} else {
																(v546, v547, v548) = (v505, v506, v507);
																break 'b125;
															}
														}
														v549 = bic_r(v519, v546);
														v550 = any(&v549);
														if v550 {
															v562 = id8de6f534f9a2dfd(cx, fp.wrapping_add(39424), v549, v493);
															(v503, v504, v505, v506, v507) = (v549, v562, v546, v547, v548);
															continue 'l87;
														} else {
															(v510, v511, v512) = (v546, v547, v548);
															break 'b103;
														}
													} else {
														(v510, v511, v512) = (v505, v506, v507);
														break 'b103;
													}
												} else {
													(v510, v511, v512) = (v505, v506, v507);
													break 'b103;
												}
											}
											v513 = bic_r(v483, v510);
											v514 = bsl_r(v513, v511, v512);
											v515 = orr_r(v510, v513);
											(v487, v488, v489) = (v515, v511, v514);
											break 'b82;
										}
									} else {
										(v487, v488, v489) = (v482, v333, v481);
										break 'b82;
									}
								} else {
									(v487, v488, v489) = (v331, v333, v332);
									break 'b82;
								}
							}
							v490 = bic_r(v334, v487);
							v491 = any(&v490);
							if v491 {
								'b106: {
									v565 = i87057725da760e23(cx, fp.wrapping_add(39424), v490, a0);
									v566 = v469;
									v567 = and_r(v490, v566);
									v568 = bic_r(v490, v566);
									v569 = any(&v567);
									if v569 {
										v572 = bic_r(v567, v473);
										v573 = any(&v572);
										if v573 {
											v579 = fla((fp as u64).wrapping_add(45312), 80);
											v580 = (fp as u64).wrapping_add(45312);
											v581 = (fp as u64).wrapping_add(57344);
											i66d9b3ba0075fbd4(cx, fp.wrapping_add(48640), v572, a0, v441, v580.wrapping_sub(v581));
											v585 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v586 = bsl_r(v572, v585, splat(0u32 as u32));
											v576 = v586;
											break 'b106;
										} else {
											v576 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v576 = splat(v18 as u32);
										break 'b106;
									}
								}
								v577 = bsl_r(v568, v458, v576);
								(v589, v590, v591, v592, v593) = (v490, v458, v487, v488, v489);
								'l110: loop {
									'b122: {
										v594 = any(&v589);
										if v594 {
											v603 = clt_r(v590, v577);
											v604 = and_r(v589, v603);
											v605 = any(&v604);
											if v605 {
												'b133: {
													if ((v565 != 0u64)) {
														{ let b = bits(&v604); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b133;
													} else {
														break 'b133;
													}
												}
												'b139: {
													v615 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v604, a0, v441, v590);
													v616 = ceq_r(v615, R([vdupq_n_u32(0); 1]));
													v617 = v616;
													v618 = bic_r(v604, v617);
													v619 = any(&v618);
													if v619 {
														v621 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v618, a0, a1, a2, v44, v441, v590, v53);
														v623 = bsl_r(v618, ceq_r(v621, R([vdupq_n_u32(0); 1])), v616);
														v626 = v623;
														break 'b139;
													} else {
														v626 = v616;
														break 'b139;
													}
												}
												'b147: {
													v627 = v626;
													v628 = bic_r(v604, v627);
													v629 = any(&v628);
													if v629 {
														v631 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v628, a0, a1, a2, v44, v590, (1i64 as i32));
														v633 = bsl_r(v628, ceq_r(v631, R([vdupq_n_u32(0); 1])), v626);
														v636 = v633;
														break 'b147;
													} else {
														v636 = v626;
														break 'b147;
													}
												}
												'b156: {
													v637 = v636;
													v638 = and_r(v604, v637);
													v639 = bic_r(v604, v638);
													v640 = bic_r(v639, v591);
													v641 = any(&v640);
													if v641 {
														'b161: {
															v643 = i641b1b5df66c7489(cx, fp.wrapping_add(39424), v640, a0, a1, a2, v44, a6, v590, v468, v441, a4, a5, v592);
															v644 = bsl_r(v640, v643, v592);
															if a3 {
																v654 = bsl_r(v640, cgt_r(v644, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v657 = v654;
																break 'b161;
															} else {
																v657 = splat(if a3 { u32::MAX } else { 0 });
																break 'b161;
															}
														}
														v658 = v657;
														v659 = and_r(v640, v658);
														v660 = bsl_r(v659, v644, v593);
														v661 = orr_r(v591, v659);
														(v647, v648, v649) = (v661, v644, v660);
														break 'b156;
													} else {
														(v647, v648, v649) = (v591, v592, v593);
														break 'b156;
													}
												}
												v650 = bic_r(v604, v647);
												v651 = any(&v650);
												if v651 {
													v663 = add_r(v590, splat(1u32 as u32));
													(v589, v590, v591, v592, v593) = (v650, v663, v647, v648, v649);
													continue 'l110;
												} else {
													(v596, v597, v598) = (v647, v648, v649);
													break 'b122;
												}
											} else {
												(v596, v597, v598) = (v591, v592, v593);
												break 'b122;
											}
										} else {
											(v596, v597, v598) = (v591, v592, v593);
											break 'b122;
										}
									}
									v599 = bic_r(v490, v596);
									v600 = any(&v599);
									if v600 {
										v668 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 1])));
										v669 = and_r(v599, v668);
										v670 = bsl_r(v669, v597, v598);
										v671 = orr_r(v596, v669);
										v672 = bic_r(v599, v671);
										v673 = any(&v672);
										if v673 {
											(v678, v679) = (v672, v441);
											'l138: loop {
												'b146: {
													v680 = any(&v678);
													if v680 {
														v687 = cne_r(v679, splat(4294967295u32 as u32));
														v690 = and_r(v687, cne_r(v679, v435));
														v691 = and_r(v678, v690);
														v692 = any(&v691);
														if v692 {
															v695 = fla((fp as u64).wrapping_add(14336), 80);
															v696 = (fp as u64).wrapping_add(14336);
															v697 = (fp as u64).wrapping_add(48128);
															i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v691, a0, v679, v696.wrapping_sub(v697));
															v701 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v702 = bsl_r(v691, v701, v679);
															v703 = bic_r(v691, v671);
															(v678, v679) = (v703, v702);
															continue 'l138;
														} else {
															break 'b146;
														}
													} else {
														break 'b146;
													}
												}
												'b153: {
													v683 = ceq_r(v679, v435);
													v684 = and_r(v672, v683);
													v685 = any(&v684);
													if v685 {
														v706 = bsl_r(v684, v441, v679);
														(v715, v716, v717, v718, v719, v720) = (v684, v706, splat(v18 as u32), v671, v597, v670);
														'l152: loop {
															'b166: {
																v721 = any(&v715);
																if v721 {
																	v728 = cne_r(v716, v435);
																	v729 = and_r(v715, v728);
																	v730 = any(&v729);
																	if v730 {
																		v733 = fla((fp as u64).wrapping_add(14336), 80);
																		v734 = fla((fp as u64).wrapping_add(16896), 80);
																		v735 = (fp as u64).wrapping_add(16896);
																		v736 = (fp as u64).wrapping_add(48128);
																		i66d9b3ba0075fbd4(cx, fp.wrapping_add(39424), v729, a0, v716, v735.wrapping_sub(v736));
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v729, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v729, v741, v717);
																		v743 = i317a612b8e3ead77(cx, fp.wrapping_add(39424), v729, v733);
																		(v746, v747, v748, v749, v750) = (v729, 0u32, v718, v719, v720);
																		'l168: loop {
																			'b178: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b184: {
																							if ((v565 != 0u64)) {
																								{ let b = bits(&v761); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v772 = i5f8d55f0c75e63bf(cx, fp.wrapping_add(39424), v761, splat64(a0 as u64), v733, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v458));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								v780 = ifa56e1817c612e5b(cx, fp.wrapping_add(39424), v777, a0, v742, v772);
																								v782 = bsl_r(v777, ceq_r(v780, R([vdupq_n_u32(0); 1])), v775);
																								v785 = v782;
																								break 'b190;
																							} else {
																								v785 = v775;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v786 = v785;
																							v787 = bic_r(v761, v786);
																							v788 = any(&v787);
																							if v788 {
																								v790 = i20bb5158e64a766a(cx, fp.wrapping_add(39424), v787, a0, a1, a2, v44, v435, v772, v53);
																								v792 = bsl_r(v787, ceq_r(v790, R([vdupq_n_u32(0); 1])), v785);
																								v795 = v792;
																								break 'b196;
																							} else {
																								v795 = v785;
																								break 'b196;
																							}
																						}
																						'b202: {
																							v796 = v795;
																							v797 = bic_r(v761, v796);
																							v798 = any(&v797);
																							if v798 {
																								v800 = i2cc750bbcba85c69(cx, fp.wrapping_add(39424), v797, a0, a1, a2, v44, v772, (-1i64 as i32));
																								v802 = bsl_r(v797, ceq_r(v800, R([vdupq_n_u32(0); 1])), v795);
																								v805 = v802;
																								break 'b202;
																							} else {
																								v805 = v795;
																								break 'b202;
																							}
																						}
																						'b212: {
																							v806 = v805;
																							v807 = and_r(v761, v806);
																							v808 = bic_r(v761, v807);
																							v809 = bic_r(v808, v748);
																							v810 = any(&v809);
																							if v810 {
																								'b216: {
																									v812 = i641b1b5df66c7489(cx, fp.wrapping_add(39424), v809, a0, a1, a2, v44, a6, v772, v470, v435, a4, a5, v749);
																									v813 = bsl_r(v809, v812, v749);
																									if a3 {
																										v823 = bsl_r(v809, cgt_r(v813, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v826 = v823;
																										break 'b216;
																									} else {
																										v826 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b216;
																									}
																								}
																								v827 = v826;
																								v828 = and_r(v809, v827);
																								v829 = bsl_r(v828, v813, v750);
																								v830 = orr_r(v748, v828);
																								(v816, v817, v818) = (v830, v813, v829);
																								break 'b212;
																							} else {
																								(v816, v817, v818) = (v748, v749, v750);
																								break 'b212;
																							}
																						}
																						v819 = bic_r(v761, v816);
																						v820 = any(&v819);
																						if v820 {
																							v832 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v819, v832, v816, v817, v818);
																							continue 'l168;
																						} else {
																							(v753, v754, v755) = (v816, v817, v818);
																							break 'b178;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b178;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b178;
																				}
																			}
																			v756 = bic_r(v729, v753);
																			v757 = bsl_r(v756, v742, v716);
																			(v715, v716, v717, v718, v719, v720) = (v756, v757, v742, v753, v754, v755);
																			continue 'l152;
																		}
																	} else {
																		break 'b166;
																	}
																} else {
																	break 'b166;
																}
															}
															v723 = bic_r(v684, v718);
															v724 = bsl_r(v723, v719, v720);
															v725 = orr_r(v718, v723);
															(v709, v710, v711) = (v725, v719, v724);
															break 'b153;
														}
													} else {
														(v709, v710, v711) = (v671, v597, v670);
														break 'b153;
													}
												}
												v712 = bic_r(v672, v709);
												v713 = any(&v712);
												if v713 {
													(v837, v838, v839, v840, v841) = (v712, 0u32, v709, v710, v711);
													'l167: loop {
														'b175: {
															v842 = any(&v837);
															if v842 {
																v851 = clt_r(splat(v838 as u32), v458);
																v852 = and_r(v837, v851);
																v853 = any(&v852);
																if v853 {
																	'b183: {
																		if ((v565 != 0u64)) {
																			{ let b = bits(&v852); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b183;
																		} else {
																			break 'b183;
																		}
																	}
																	'b189: {
																		v863 = id526f1d95f8931f3(cx, fp.wrapping_add(39424), v852, a0, v435, v838);
																		v864 = ceq_r(v863, R([vdupq_n_u32(0); 1]));
																		v865 = v864;
																		v866 = bic_r(v852, v865);
																		v867 = any(&v866);
																		if v867 {
																			v869 = id526f1d95f8931f3(cx, fp.wrapping_add(39424), v866, a0, v441, v838);
																			v870 = bsl_r(v866, v869, v864);
																			v873 = v870;
																			break 'b189;
																		} else {
																			v873 = v864;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v874 = v873;
																		v875 = bic_r(v852, v874);
																		v876 = any(&v875);
																		if v876 {
																			v878 = if3d31707a8c11c1d(cx, fp.wrapping_add(39424), v875, a0, a1, a2, v44, v435, v838, v53);
																			v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 1])), v873);
																			v883 = v880;
																			break 'b195;
																		} else {
																			v883 = v873;
																			break 'b195;
																		}
																	}
																	'b201: {
																		v884 = v883;
																		v885 = bic_r(v852, v884);
																		v886 = any(&v885);
																		if v886 {
																			v888 = i94c945c994dda46d(cx, fp.wrapping_add(39424), v885, a0, a1, a2, v44, v838, (-1i64 as i32));
																			v890 = bsl_r(v885, ceq_r(v888, R([vdupq_n_u32(0); 1])), v883);
																			v893 = v890;
																			break 'b201;
																		} else {
																			v893 = v883;
																			break 'b201;
																		}
																	}
																	'b209: {
																		v894 = v893;
																		v895 = and_r(v852, v894);
																		v896 = bic_r(v852, v895);
																		v897 = bic_r(v896, v839);
																		v898 = any(&v897);
																		if v898 {
																			'b213: {
																				v900 = i6a54fe4babaff0f6(cx, fp.wrapping_add(39424), v897, a0, a1, a2, v44, a6, v838, v470, v435, a4, a5, v840);
																				v901 = bsl_r(v897, v900, v840);
																				if a3 {
																					v911 = bsl_r(v897, cgt_r(v901, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v914 = v911;
																					break 'b213;
																				} else {
																					v914 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b213;
																				}
																			}
																			v915 = v914;
																			v916 = and_r(v897, v915);
																			v917 = bsl_r(v916, v901, v841);
																			v918 = orr_r(v839, v916);
																			(v904, v905, v906) = (v918, v901, v917);
																			break 'b209;
																		} else {
																			(v904, v905, v906) = (v839, v840, v841);
																			break 'b209;
																		}
																	}
																	v907 = bic_r(v852, v904);
																	v908 = any(&v907);
																	if v908 {
																		v920 = v838.wrapping_add(1u32);
																		(v837, v838, v839, v840, v841) = (v907, v920, v904, v905, v906);
																		continue 'l167;
																	} else {
																		(v844, v845, v846) = (v904, v905, v906);
																		break 'b175;
																	}
																} else {
																	(v844, v845, v846) = (v839, v840, v841);
																	break 'b175;
																}
															} else {
																(v844, v845, v846) = (v839, v840, v841);
																break 'b175;
															}
														}
														v847 = bic_r(v712, v844);
														v848 = bsl_r(v847, v845, v846);
														v72 = v848;
														break 'b8;
													}
												} else {
													v72 = v711;
													break 'b8;
												}
											}
										} else {
											v72 = v670;
											break 'b8;
										}
									} else {
										v72 = v598;
										break 'b8;
									}
								}
							} else {
								v72 = v489;
								break 'b8;
							}
						} else {
							v72 = v332;
							break 'b8;
						}
					}
				} else {
					v72 = v332;
					break 'b8;
				}
			} else {
				v72 = v97;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `wn_gremove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d56d107bc485021(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	v3 = k;
	v11 = add_r(a1, splat(8u32 as u32));
	v12 = a0.wrapping_add(384u64);
	v13 = (((v12 as u64)) as *const u32).read_unaligned();
	v14 = 8u32.wrapping_mul(v13);
	v16 = add_r(add_r(v11, splat(v14 as u32)), splat(16u32 as u32));
	v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
	v20 = v12.wrapping_add(48u64);
	{ let mut b = bits(&v3); if b != 0 { let a = [(v20 as u64); 16]; let xs = words1(sub_r(splat(0u32 as u32), mul_r(splat(8u32 as u32), v19)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	{ let mut b = bits(&v3); if b != 0 { let _ix = words1(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words1(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let b = bits(&v3); if b != 0 { let x = (4294967295u32 as u32); let _ = AtomicU32::from_ptr((v12.wrapping_add(12u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
	return ;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d7d5f915f581518(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i69bb0c54529c180e(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i69bb0c54529c180e(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i69bb0c54529c180e(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d94e0df66a93b9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<1>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	v0 = k;
	v26 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = v26.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
	v30 = (fp as u64).wrapping_add(19456);
	v31 = a11.wrapping_add(v30);
	v32 = v31.wrapping_add(0u64);
	v33 = v26.wrapping_add(0u64);
	core::ptr::copy((v33 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	v35 = v31.wrapping_add(200u64);
	core::ptr::copy((v28 as u64) as *const u8, (v35 as u64) as *mut u8, 56);
	(((v31.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v31.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v31.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v31.wrapping_add(256u64) as u64)) as *mut u32).write_unaligned(a5);
	(((v31.wrapping_add(260u64) as u64)) as *mut u32).write_unaligned(a6);
	(((v31.wrapping_add(264u64) as u64)) as *mut u32).write_unaligned(a7);
	(((v31.wrapping_add(268u64) as u64)) as *mut u32).write_unaligned(a8);
	(((v31.wrapping_add(272u64) as u64)) as *mut u32).write_unaligned(a9);
	(((v31.wrapping_add(276u64) as u64)) as *mut u32).write_unaligned(a10);
	(((v31.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `wave_map_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7daa1a2c212d3931(cx: Cx) {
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
	i93951c83f872e03e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7db6c7ec90f618bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v35: bool;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v12 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v12), 1);
		v16 = add_r(splat(376u32 as u32), a2);
		v19 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
		v22 = cne_r(v19, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = bic_r(v0, v22);
		v25 = any(&v23);
		if v25 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v15, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v23, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v35 = any(&v24);
	if v35 {
		v41 = add64(splat64(a0 as u64), add64(v15, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])))));
		sta_u32_o(v41, v24, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `wv_room_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e32d70f5a411501(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = i09f775682f7a3f4e(cx, fp.wrapping_add(2560), v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e59fc19de6bfb1c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = lda_u64(add64(a0, splat64(280u64 as u64)), v2);
				v29 = ne64(v28, splat64(0u64 as u64));
				v30 = v29;
				v31 = and_r(v2, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(176u64 as u64)), v31);
					v40 = add64(a0, splat64(192u64 as u64));
					v41 = lda_u64(v40, v31);
					v42 = lda_u64(v40, v31);
					v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v31);
					v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v31);
					v52 = i0af369f25b25cbaa(cx, fp.wrapping_add(12288), v31, v39, v51);
					v53 = ceq_r(v52, splat(0u32 as u32));
					v55 = orr_r(v53, ceq_r(v52, splat(5u32 as u32)));
					v57 = orr_r(v55, ceq_r(v52, splat(6u32 as u32)));
					v59 = orr_r(v57, ceq_r(v52, splat(10u32 as u32)));
					v62 = bsl_r(v31, orr_r(v59, ceq_r(v52, splat(11u32 as u32))), v29);
					v65 = v62;
					break 'b6;
				} else {
					v65 = v29;
					break 'b6;
				}
			}
			'b9: {
				v70 = and_r(v65, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(254u32 as u32)));
				v71 = and_r(v2, v70);
				v72 = any(&v71);
				if v72 {
					v74 = ib1744bb464f3b96c(cx, fp.wrapping_add(10752), v71, a0, a1, a2);
					(v77, v78) = (v71, v74);
					break 'b9;
				} else {
					(v77, v78) = (v6, splat64(v20 as u64));
					break 'b9;
				}
			}
			v79 = bic_r(v2, v77);
			v80 = any(&v79);
			if v80 {
				v82 = ic44accb4fd0d897b(cx, fp.wrapping_add(10752), v79, a0, a1, a2);
				v83 = bsl_w(v79, v82, v78);
				v36 = v83;
				break 'b5;
			} else {
				v36 = v78;
				break 'b5;
			}
		} else {
			v34 = ic57356e0d83ec792(cx, fp.wrapping_add(0), v2, v21, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5b1879f63e9fc1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	'b3: {
		v6 = k;
		v16 = clt_r(a2, splat(2u32 as u32));
		v17 = and_r(v6, v16);
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((fp as u64).wrapping_add(7424), 16);
			stj_u64(v18, a1, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(7432), 16);
			stj_u64(v18, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(8192), 16);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v29 = fla((fp as u64).wrapping_add(1792), 16);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v18, 16);
			stj_u64(v18, a0, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v36 = fla((fp as u64).wrapping_add(2304), 16);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v18, 16);
			v38 = fla((fp as u64).wrapping_add(768), 16);
			v39 = (fp as u64).wrapping_add(768);
			v40 = (fp as u64).wrapping_add(8704);
			i0175e315b1f41166(cx, fp.wrapping_add(7168), v18, v29, v36, v39.wrapping_sub(v40));
			v44 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(8u64)) as *const u8, iota(0), 16);
			v45 = lt64s(v44, splat64((0i64 as i64) as u64));
			stj_u64(v18, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v49 = fla((fp as u64).wrapping_add(4096), 16);
			cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(7424), &v18, 16);
			v51 = fla((fp as u64).wrapping_add(3584), 16);
			v52 = (fp as u64).wrapping_add(3584);
			i0175e315b1f41166(cx, fp.wrapping_add(7168), v18, v49, v38, v52.wrapping_sub(v40));
			cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v18, 16);
			v56 = fla((fp as u64).wrapping_add(7936), 16);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v18, 16);
			v58 = v45;
			v59 = and_r(v18, v58);
			v60 = bic_r(v18, v58);
			v61 = ld_u64(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v62 = ld_u64(((fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			v63 = bsl_w(v60, v62, v61);
			v64 = ld_u64(((fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v65 = fla((fp as u64).wrapping_add(7944), 16);
			v66 = ld_u64(((fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			v67 = bsl_w(v60, v66, v64);
			v68 = fla((fp as u64).wrapping_add(9216), 16);
			stj_u64(v18, v63, |j| (((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, v67, |j| (((fp as u64).wrapping_add(9216).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(3072), 16);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v18, 16);
			v77 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v80 = shl64(v77, (16u64 as u32) % 64);
			v81 = shr64(v77, (48u64 as u32) % 64);
			v83 = shl64(({ let w0 = l64(v81); let w1 = l64(v79); let mut _o = [0u64; 16]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v85 = orr_r(v83, shr64(v80, (32u64 as u32) % 64));
			v86 = { let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 16]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
			v88 = shl64(({ let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 16]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v91 = orr_r(v88, and_r(v80, splat64(((4294967295u32 as u64)) as u64)));
			v92 = shl64(v86, (32u64 as u32) % 64);
			v94 = orr_r(v92, ({ let w0 = l64(v91); let w1 = l64(v79); let mut _o = [0u64; 16]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
			v96 = sub64(splat64(0u64 as u64), v94);
			v99 = bsl_w(v18, bsl_w(v60, v94, v96), splat64((0i64 as i64) as u64));
			v102 = v99;
			break 'b3;
		} else {
			v102 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v102;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9785201a3761c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `ch_is_test`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f015624775c4c60(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u32, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v211: u64;
	let mut v47: R<2>;
	let mut v212: u64;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v213: u64;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v184: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v193: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v202: R<1>;
	let mut v209: R<1>;
	'b5: {
		v5 = k;
		v24 = i32d82155cfb07c0e(cx, fp.wrapping_add(14336), v5, a0, a1, a2, a8, a3, a4);
		v26 = cne_r(v24, splat(2u32 as u32));
		v27 = and_r(v5, v26);
		v28 = ceq_r(v24, splat(1u32 as u32));
		v29 = bic_r(v5, v27);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = i52ea29ef38c8b18c(cx, fp.wrapping_add(14336), v29, a0, a1, a2, a5, a6, splat(a7 as u32), a8);
				v33 = i77664686a6665ce9(cx, fp.wrapping_add(14336), v29, a0, a1, a2, a5, a6, splat(a7 as u32), a8);
				v35 = lda_u32(add64(a1, splat64(428u64 as u64)), v29);
				v38 = eq64(v32, cat_w(v35, R([vdupq_n_u32(0); 1])));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					v45 = idb5c9e2e3341de48(cx, fp.wrapping_add(14336), v39, a0, a1, a2, a5, a6, splat(a7 as u32), a8);
					v46 = fla((fp as u64).wrapping_add(12288), 4);
					v211 = (fp as u64).wrapping_add(12288);
					v47 = fla((fp as u64).wrapping_add(12544), 4);
					v212 = (fp as u64).wrapping_add(12544);
					v48 = i18936286d11dfb93(cx, fp.wrapping_add(14336), v39, a0, a1, a2, a3, a4, a5, a6, splat(a7 as u32), a8, v45, v211, v212);
					v50 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
					v51 = and_r(v39, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v28);
					v53 = orr_r(v27, v51);
					v54 = bic_r(v39, v53);
					v55 = any(&v54);
					if v55 {
						v63 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v64 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v65 = fla((fp as u64).wrapping_add(12800), 4);
						v213 = (fp as u64).wrapping_add(12800);
						v66 = ibb31a33130db9724(cx, fp.wrapping_add(14336), v54, a1, v33, v45, v63, v64, v213);
						v68 = bsl_r(v54, cne_r(v66, splat(4294967295u32 as u32)), v52);
						v69 = orr_r(v53, v54);
						(v58, v59) = (v69, v68);
						break 'b8;
					} else {
						(v58, v59) = (v53, v52);
						break 'b8;
					}
				} else {
					(v58, v59) = (v27, v28);
					break 'b8;
				}
			}
			v60 = bic_r(v29, v58);
			v61 = any(&v60);
			if v61 {
				v72 = fla((fp as u64).wrapping_add(12544), 4);
				{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v60, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v74 = fla((fp as u64).wrapping_add(12800), 4);
				v75 = idb5c9e2e3341de48(cx, fp.wrapping_add(14336), v60, a0, a1, a2, a5, a6, splat(a7 as u32), a8);
				{ let v = v75; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v60, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				(v79, v80, v81, v82, v83) = (v60, v59, v58, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l11: loop {
					'b16: {
						v84 = any(&v79);
						if v84 {
							v93 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v94 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v96 = clt_r(v93, v94);
							v97 = and_r(v79, v96);
							v98 = any(&v97);
							if v98 {
								'b23: {
									v101 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v102 = fla((fp as u64).wrapping_add(13056), 8);
									v103 = idd62c22f180f4e78(cx, fp.wrapping_add(14336), v97, a0, a1, a2, a5, a6, splat(a7 as u32), a8, v101, v102);
									v104 = ceq_r(v103, splat(0u32 as u32));
									v107 = orr_r(v104, ceq_r(v103, splat(254u32 as u32)));
									v108 = and_r(v97, v107);
									v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v80);
									v110 = orr_r(v81, v108);
									v111 = bic_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b26: {
											v115 = ceq_r(v103, splat(1u32 as u32));
											v116 = v115;
											v117 = and_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v124 = ld64n((fp as u64).wrapping_add(13056) as u64);
												v125 = iabeaf93ca5105f77(cx, fp.wrapping_add(14336), v117, a1, a3, a4, v124);
												v127 = bsl_r(v117, ceq_r(v125, splat(4294967295u32 as u32)), v115);
												v130 = v127;
												break 'b26;
											} else {
												v130 = v115;
												break 'b26;
											}
										}
										v131 = v130;
										v132 = and_r(v111, v131);
										v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v82);
										v135 = ceq_r(v103, splat(6u32 as u32));
										v136 = and_r(v111, v135);
										v137 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v83);
										(v121, v122) = (v133, v137);
										break 'b23;
									} else {
										(v121, v122) = (v82, v83);
										break 'b23;
									}
								}
								if v112 {
									v139 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									{ let v = add_r(v139, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v111, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									(v79, v80, v81, v82, v83) = (v111, v109, v110, v121, v122);
									continue 'l11;
								} else {
									(v86, v87, v88, v89) = (v110, v121, v109, v122);
									break 'b16;
								}
							} else {
								(v86, v87, v88, v89) = (v81, v82, v80, v83);
								break 'b16;
							}
						} else {
							(v86, v87, v88, v89) = (v81, v82, v80, v83);
							break 'b16;
						}
					}
					v90 = bic_r(v60, v86);
					v91 = any(&v90);
					if v91 {
						v144 = v87;
						v145 = and_r(v90, v144);
						v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v88);
						v147 = orr_r(v86, v145);
						v148 = bic_r(v90, v147);
						v149 = any(&v148);
						if v149 {
							v153 = lda_u32(add64(a1, splat64(424u64 as u64)), v148);
							v156 = eq64(v32, cat_w(v153, R([vdupq_n_u32(0); 1])));
							v157 = and_r(v148, v156);
							v159 = bsl_r(v157, ceq_r(v89, R([vdupq_n_u32(0); 1])), v146);
							v160 = orr_r(v147, v157);
							v161 = bic_r(v148, v160);
							v162 = any(&v161);
							if v162 {
								'b35: {
									v166 = lda_u32(add64(a1, splat64(420u64 as u64)), v161);
									v168 = eq64(v32, cat_w(v166, R([vdupq_n_u32(0); 1])));
									v169 = v168;
									v170 = bic_r(v161, v169);
									v171 = any(&v170);
									if v171 {
										'b38: {
											v174 = ceq_r(a9, R([vdupq_n_u32(0); 1]));
											v175 = and_r(v89, v174);
											v177 = and_r(v175, ceq_r(a10, R([vdupq_n_u32(0); 1])));
											v178 = v177;
											v179 = bic_r(v170, v178);
											v180 = any(&v179);
											if v180 {
												'b41: {
													v186 = v174;
													v187 = and_r(v179, v186);
													v188 = any(&v187);
													if v188 {
														'b42: {
															v195 = eq64(v33, a11);
															v196 = v195;
															v197 = bic_r(v187, v196);
															v198 = any(&v197);
															if v198 {
																v204 = i2d4b02b5c9ecf2d0(cx, fp.wrapping_add(14336), v197, a0, a5, a6, splat(a7 as u32), v33);
																v205 = bsl_r(v197, v204, v195);
																v208 = v205;
																break 'b42;
															} else {
																v208 = v195;
																break 'b42;
															}
														}
														v209 = bsl_r(v187, v208, v174);
														v201 = v209;
														break 'b41;
													} else {
														v201 = v174;
														break 'b41;
													}
												}
												v202 = bsl_r(v179, v201, v177);
												v191 = v202;
												break 'b38;
											} else {
												v191 = v177;
												break 'b38;
											}
										}
										v193 = bsl_r(v170, ceq_r(v191, R([vdupq_n_u32(0); 1])), v168);
										v183 = v193;
										break 'b35;
									} else {
										v183 = v168;
										break 'b35;
									}
								}
								v184 = bsl_r(v161, v183, v159);
								v43 = v184;
								break 'b5;
							} else {
								v43 = v159;
								break 'b5;
							}
						} else {
							v43 = v146;
							break 'b5;
						}
					} else {
						v43 = v88;
						break 'b5;
					}
				}
			} else {
				v43 = v59;
				break 'b5;
			}
		} else {
			v43 = v28;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f13e028447cf738(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i80f29845db4cf4ac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i1927e1340cbe2bb8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f279a343a7f548a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i69bb0c54529c180e(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_grow`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f2fd21067e18360(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v23: u32;
	v4 = k;
	v9 = a0.wrapping_add(320u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v13 = 384u32.wrapping_add(16u32.wrapping_mul(v11));
	v14 = a0.wrapping_add(324u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v18 = v13.wrapping_add(8u32.wrapping_mul(v15).wrapping_mul(v10));
	v20 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v22 = v18.wrapping_add(16u32.wrapping_mul(v20));
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	return v22.wrapping_add(8u32.wrapping_mul(v23).wrapping_mul(a1));
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f685377f33458e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v89: u64;
	let mut v55: R<2>;
	let mut v90: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = ia897367d8419c3de(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i927c2a8996fd7f7f(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = i50f9b62a55cfc998(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let v: R<2> = v44; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v31, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v31, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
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
			v53 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = i5910586145b22127(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), splat(v53 as u32), v89, v90);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v76 = i7a377461558249a5(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f92ef7d32c74d8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ic90a20b75212083c(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = id7f0179b6aeeb19b(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

