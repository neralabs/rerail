//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c141d55f050d84(cx: Cx) {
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
	i53ff91172917af0b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia208f51e3328f2a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (fp as u64).wrapping_add(10240);
				v37 = (fp as u64).wrapping_add(36352);
				i56eb558026a52ee4(cx, fp.wrapping_add(18944), v15, a0, a2, v36.wrapping_sub(v37));
				v40 = iadadb7d63f025492(cx, fp.wrapping_add(18944), v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i69bb0c54529c180e(cx, fp.wrapping_add(18944), v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = icd0493779975559f(cx, fp.wrapping_add(18944), v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20e587318893a49(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia225914e647829a3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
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

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia229b528204eb0c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v157: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v155: R<1>;
	v4 = k;
	v162 = fla((fp as u64).wrapping_add(0), 4);
	v163 = (fp as u64).wrapping_add(0);
	v164 = a2.wrapping_sub(v163);
	v165 = add64(v162, splat64(v164 as u64));
	v166 = fla((fp as u64).wrapping_add(0), 4);
	v167 = (fp as u64).wrapping_add(0);
	v168 = a3.wrapping_sub(v167);
	v169 = add64(v166, splat64(v168 as u64));
	v170 = fla((fp as u64).wrapping_add(0), 4);
	v171 = (fp as u64).wrapping_add(0);
	v172 = a4.wrapping_sub(v171);
	v173 = add64(v170, splat64(v172 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(12288), 4);
									v73 = i13d93e2780f5f4d3(cx, fp.wrapping_add(16384), v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)) as *const u32).add(16 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i222603e297b9d787(cx, fp.wrapping_add(16384), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v104 = fla((fp as u64).wrapping_add(12544), 48);
									i3e32606b5e917db6(cx, fp.wrapping_add(31232), v100, a0, a1, splat(v29 as u32), v103, v104);
									v107 = ld_u64(((fp as u64).wrapping_add(12544).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v110 = bsl_w(v100, v107, v31);
									v111 = bsl_r(v100, v109, v32);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v100, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v33);
									v116 = orr_r(v30, v114);
									v117 = bic_r(v100, v98);
									v118 = bic_r(v117, v116);
									v119 = any(&v118);
									if v119 {
										'b24: {
											v122 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v123 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v124 = ied8da06b492be1b9(cx, fp.wrapping_add(16384), v118, v104, v122, v123);
											{ let v: R<2> = v124; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v126 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v127 = ge64(splat64(4294967295u64 as u64), v126);
											v130 = and_r(v127, ge64(splat64(4294967295u64 as u64), v110));
											v131 = and_r(v118, v130);
											v133 = shr64(mul64(v126, v110), (16u64 as u32) % 64);
											v134 = bic_r(v118, v98);
											v135 = bic_r(v134, v131);
											v136 = any(&v135);
											if v136 {
												v140 = ge64(v126, v110);
												v141 = bic_r(v135, v140);
												v142 = bsl_w(v141, v110, v126);
												v143 = bsl_w(v141, v126, v110);
												v145 = ibf4c80cc9448a805(cx, fp.wrapping_add(17920), v135, shr64(v142, (16u64 as u32) % 64), v143);
												v146 = bsl_w(v135, v145, v133);
												v149 = v146;
												break 'b24;
											} else {
												v149 = v133;
												break 'b24;
											}
										}
										{ let v: R<2> = v149; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v151 = 1u64.wrapping_shl(v60 as u32);
										v152 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v152, splat64(v151 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v155 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v155);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v157 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v157, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `wave_head_room_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24c85de3b7ac783(cx: Cx) {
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
	id13dc65585909c90(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia250fc46d90e3a1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = ieadc42facabe0f04(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = ieadc42facabe0f04(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia26bddf51cbaa787(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: bool;
	let mut v17: bool;
	'b3: {
		v0 = k;
		v7 = i2601c4aa99e3cf0c(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = (!((((v7 & 2147483648u32)) != 0u32)));
		if v10 {
			v12 = i2601c4aa99e3cf0c(cx, fp.wrapping_add(2048), v0, a0, a1);
			v14 = (((v12 & 65535u32)) < 51u32);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v10;
			break 'b3;
		}
	}
	return v17;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia29b40796d438a5f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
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
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2dc9b5b615f10be(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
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
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30a262c6d4a72e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v53: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i38a0b7ffb7640063(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `wv_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia31666d63ecae656(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v18: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v183: u64;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v28 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v29 = (fp as u64).wrapping_add(9728);
		v30 = (fp as u64).wrapping_add(69120);
		ie01c505effd3bd5d(cx, fp.wrapping_add(41472), v2, a0, a1, a2, a3, a4, a6, a7, v29.wrapping_sub(v30));
		v33 = fla((fp as u64).wrapping_add(9728), 296);
		v34 = (l64(v33)[first(&v2) & 15] as u64);
		core::ptr::copy((v34 as u64) as *const u8, (v29 as u64) as *mut u8, 296);
		v38 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ia4cdfa9d13856deb(cx, fp.wrapping_add(41472), v43, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v49, v50) = (v43, v46);
			break 'b3;
		} else {
			(v49, v50) = (v14, splat(v18 as u32));
			break 'b3;
		}
	}
	'b8: {
		v51 = bic_r(v2, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v54 = ic0ed560d8368291f(cx, fp.wrapping_add(41472), v51, a1, a7, a8, a9);
				v55 = v54;
				v56 = and_r(v51, v55);
				v57 = any(&v56);
				if v57 {
					v62 = ceq_r(v38, splat(3u32 as u32));
					v65 = orr_r(v62, ceq_r(v38, splat(4u32 as u32)));
					v66 = and_r(v56, v65);
					v67 = bsl_r(v66, splat(1u32 as u32), v50);
					v68 = orr_r(v49, v66);
					v69 = bic_r(v56, v68);
					v70 = any(&v69);
					if v70 {
						'b16: {
							v78 = cne_r(v38, splat(1u32 as u32));
							v81 = and_r(v78, cne_r(v38, splat(2u32 as u32)));
							v82 = and_r(v69, v81);
							v83 = any(&v82);
							if v83 {
								v86 = ia4cdfa9d13856deb(cx, fp.wrapping_add(41472), v82, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v87 = bsl_r(v82, v86, v67);
								v88 = orr_r(v68, v82);
								(v91, v92) = (v88, v87);
								break 'b16;
							} else {
								(v91, v92) = (v68, v67);
								break 'b16;
							}
						}
						v93 = bic_r(v69, v91);
						v94 = any(&v93);
						if v94 {
							v96 = fla((fp as u64).wrapping_add(28928), 4);
							v98 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v102 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v98 as u32), a8), splat(1u32 as u32))));
							v105 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v93, v102), 1);
							{ let v = v105; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v107 = fla((fp as u64).wrapping_add(29184), 184);
							v108 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v109 = fla((fp as u64).wrapping_add(35072), 184);
							v110 = (fp as u64).wrapping_add(35072);
							v111 = (fp as u64).wrapping_add(59904);
							i9efaad3d90552d87(cx, fp.wrapping_add(41472), v93, a0, a2, v108, a3, v28, v110.wrapping_sub(v111));
							cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(35072), &v93, 184);
							v115 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v119 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
							v122 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v119), 1);
							v124 = iab2bd86332ce2239(cx, fp.wrapping_add(41472), v93, splat64(v29 as u64), a8, v107, v122, a9);
							v125 = bsl_r(v93, v124, v92);
							v126 = orr_r(v91, v93);
							(v73, v74) = (v126, v125);
							break 'b11;
						} else {
							(v73, v74) = (v91, v92);
							break 'b11;
						}
					} else {
						(v73, v74) = (v68, v67);
						break 'b11;
					}
				} else {
					(v73, v74) = (v49, v50);
					break 'b11;
				}
			}
			v75 = bic_r(v51, v73);
			v76 = any(&v75);
			if v76 {
				'b21: {
					v130 = ceq_r(v38, splat(1u32 as u32));
					v131 = and_r(v75, v130);
					v132 = any(&v131);
					if v132 {
						v135 = id5a314d99b7f6218(cx, fp.wrapping_add(41472), v131, v29, a8, a9);
						v136 = bsl_r(v131, v135, v74);
						v137 = orr_r(v73, v131);
						(v140, v141) = (v137, v136);
						break 'b21;
					} else {
						(v140, v141) = (v73, v74);
						break 'b21;
					}
				}
				v142 = bic_r(v75, v140);
				v143 = any(&v142);
				if v143 {
					'b26: {
						v146 = ceq_r(v38, splat(2u32 as u32));
						v147 = and_r(v142, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(28928), 4);
							v183 = (fp as u64).wrapping_add(28928);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v147, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v153 = fla((fp as u64).wrapping_add(29184), 4);
							{ let p = ((fp as u64).wrapping_add(29184)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v147.0[r], v.0[r], o)); } }
							v155 = i77296ff775dc9208(cx, fp.wrapping_add(41472), v147, splat64(v29 as u64), a8, a9, v183, v153);
							v156 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v157 = bsl_r(v147, v156, v141);
							v158 = orr_r(v140, v147);
							(v161, v162) = (v158, v157);
							break 'b26;
						} else {
							(v161, v162) = (v140, v141);
							break 'b26;
						}
					}
					v163 = bic_r(v142, v161);
					v164 = any(&v163);
					if v164 {
						v166 = ceq_r(v38, splat(3u32 as u32));
						v168 = orr_r(v166, ceq_r(v38, splat(4u32 as u32)));
						v171 = orr_r(v168, ceq_r(v38, splat(10u32 as u32)));
						v172 = and_r(v163, v171);
						v173 = bsl_r(v172, splat(1u32 as u32), v162);
						v174 = orr_r(v161, v172);
						v175 = bic_r(v163, v174);
						v176 = any(&v175);
						if v176 {
							v179 = ia4cdfa9d13856deb(cx, fp.wrapping_add(41472), v175, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v180 = bsl_r(v175, v179, v173);
							v60 = v180;
							break 'b8;
						} else {
							v60 = v173;
							break 'b8;
						}
					} else {
						v60 = v162;
						break 'b8;
					}
				} else {
					v60 = v141;
					break 'b8;
				}
			} else {
				v60 = v74;
				break 'b8;
			}
		} else {
			v60 = v50;
			break 'b8;
		}
	}
	return v60;
}

/// `po_range`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia328d2a6cf2831ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v308: u64;
	let mut v309: R<2>;
	let mut v13: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v310: u64;
	let mut v58: R<2>;
	let mut v311: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v159: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v303: u32;
	let mut v170: R<2>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v237: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v244: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v278: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v285: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	'b3: {
		v5 = k;
		v306 = fla((fp as u64).wrapping_add(0), 4);
		v307 = (fp as u64).wrapping_add(0);
		v308 = a4.wrapping_sub(v307);
		v309 = add64(v306, splat64(v308 as u64));
		v13 = 0u32;
		v23 = lda_u64(a1, v5);
		v24 = add64(a1, splat64(72u64 as u64));
		v25 = i1b63e1d9ffc31b4e(cx, fp.wrapping_add(15360), v5, a0, a1, a2);
		v26 = i77070c7098a715ca(cx, fp.wrapping_add(15360), v5, a0, v23, v24, v25);
		v27 = v26;
		v28 = and_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i7858b27ff93c1510(cx, fp.wrapping_add(15360), v28, a0, a1, a2, a3);
			v33 = bsl_r(v28, ceq_r(v31, splat(1u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	'b6: {
		v37 = i1d982350b62235c8(cx, fp.wrapping_add(15360), v5, a0, a1, a2);
		v39 = orr_r(ceq_r(v37, R([vdupq_n_u32(0); 1])), v36);
		v40 = v39;
		v41 = bic_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = fla((fp as u64).wrapping_add(11776), 4);
			v45 = i13d93e2780f5f4d3(cx, fp.wrapping_add(15360), v41, a0, a1, a2, a3, v44);
			v46 = R([{ let r = 0usize; vpopcntq_u32(v45.0[r]) }]);
			v48 = bsl_r(v41, cgt_r(v46, splat(2u32 as u32)), v39);
			v51 = v48;
			break 'b6;
		} else {
			v51 = v39;
			break 'b6;
		}
	}
	'b11: {
		v52 = v51;
		v53 = and_r(v5, v52);
		v54 = bic_r(v5, v53);
		v55 = any(&v54);
		if v55 {
			'b12: {
				v57 = fla((fp as u64).wrapping_add(12032), 4);
				v310 = (fp as u64).wrapping_add(12032);
				v58 = fla((fp as u64).wrapping_add(12288), 4);
				v311 = (fp as u64).wrapping_add(12288);
				v59 = i2e2b30f4b5586a95(cx, fp.wrapping_add(15360), v54, a0, a1, a2, v310, v311);
				v60 = ceq_r(v59, splat(4294967295u32 as u32));
				v61 = v60;
				v62 = bic_r(v54, v61);
				v63 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v62, v65);
				v67 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v70 = orr_r(v60, and_r(v64, ceq_r(v67, splat(4294967295u32 as u32))));
				v71 = v70;
				v72 = bic_r(v54, v71);
				v73 = any(&v72);
				if v73 {
					v78 = id2d708f0622ae575(cx, fp.wrapping_add(15360), v72, a0, a1, a2);
					v79 = bsl_r(v72, v78, v70);
					v82 = v79;
					break 'b12;
				} else {
					v82 = v70;
					break 'b12;
				}
			}
			v83 = v82;
			v84 = and_r(v54, v83);
			v85 = orr_r(v53, v84);
			v86 = bic_r(v54, v85);
			v87 = any(&v86);
			if v87 {
				(v91, v92, v93, v94) = (v86, 0u32, v85, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v95 = any(&v91);
						if v95 {
							v103 = lda_u32(add64(a1, splat64(52u64 as u64)), v91);
							v105 = clt_r(splat(v92 as u32), v103);
							v106 = and_r(v91, v105);
							v107 = any(&v106);
							if v107 {
								'b23: {
									v110 = (v92 as u64);
									v113 = ne64(and_r(shr64(a3, (v110 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v114 = v113;
									v115 = bic_r(v106, v114);
									v116 = any(&v115);
									if v116 {
										v119 = ia553c1569e802ad2(cx, fp.wrapping_add(15360), v115, a0, a1, splat(v92 as u32));
										v120 = lda_u64(a1, v115);
										v122 = lda_u32(add64(v120, splat64(424u64 as u64)), v115);
										v125 = bsl_r(v115, ne64(v119, cat_w(v122, R([vdupq_n_u32(0); 1]))), v113);
										v128 = v125;
										break 'b23;
									} else {
										v128 = v113;
										break 'b23;
									}
								}
								'b26: {
									v129 = v128;
									v130 = bic_r(v106, v129);
									v131 = any(&v130);
									if v131 {
										v133 = i3b9817f293520a14(cx, fp.wrapping_add(15360), v130, a0, a1, splat(v92 as u32));
										v135 = bsl_r(v130, cne_r(v133, splat(2u32 as u32)), v128);
										v138 = v135;
										break 'b26;
									} else {
										v138 = v128;
										break 'b26;
									}
								}
								'b31: {
									v139 = v138;
									v140 = and_r(v106, v139);
									v141 = bic_r(v106, v140);
									v142 = bic_r(v141, v93);
									v143 = any(&v142);
									if v143 {
										'b33: {
											v145 = ia3357d4a9becd7a4(cx, fp.wrapping_add(15360), v142, a0, a1, splat(v92 as u32));
											if v143 {
												(v153, v154) = (splat(if false { u32::MAX } else { 0 }), 2u32);
												'l32: loop {
													'b42: {
														v155 = v153;
														v156 = bic_r(v142, v155);
														v157 = any(&v156);
														if v157 {
															'b45: {
																v170 = lda_u64(a1, v156);
																v174 = (320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v154))) as u64);
																v176 = lda_u32(add64(v170, splat64(v174 as u64)), v156);
																v178 = ne64(cat_w(v176, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																v179 = v178;
																v180 = and_r(v156, v179);
																v181 = any(&v180);
																if v181 {
																	v186 = lda_u64(a1, v180);
																	v188 = lda_u32(add64(v186, splat64(v174 as u64)), v180);
																	v191 = bsl_r(v180, eq64(cat_w(v188, R([vdupq_n_u32(0); 1])), v145), v178);
																	v194 = v191;
																	break 'b45;
																} else {
																	v194 = v178;
																	break 'b45;
																}
															}
															v195 = bsl_r(v156, v194, v153);
															v184 = v195;
															break 'b42;
														} else {
															v184 = v153;
															break 'b42;
														}
													}
													if v143 {
														v197 = v154.wrapping_add(1u32);
														if v143 {
															if ((v197 < 6u32)) {
																(v153, v154) = (v184, v197);
																continue 'l32;
															} else {
																v159 = v184;
																break 'b33;
															}
														} else {
															v159 = v184;
															break 'b33;
														}
													} else {
														v159 = v184;
														break 'b33;
													}
												}
											} else {
												v159 = splat(if false { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v161 = ceq_r(v159, R([vdupq_n_u32(0); 1]));
										v162 = and_r(v142, v161);
										v163 = orr_r(v140, v162);
										v164 = bic_r(v142, v163);
										v165 = bic_r(v164, v93);
										v166 = any(&v165);
										if v166 {
											'b50: {
												v205 = fla((fp as u64).wrapping_add(13568), 8);
												v206 = ib3e2468ee27189ef(cx, fp.wrapping_add(15360), v165, a0, a1, splat(v92 as u32), 0u32, v205);
												v207 = fla((fp as u64).wrapping_add(13824), 8);
												v208 = ib3e2468ee27189ef(cx, fp.wrapping_add(15360), v165, a0, a1, splat(v92 as u32), 1u32, v207);
												v209 = ceq_r(v206, splat(1u32 as u32));
												v210 = v209;
												v211 = and_r(v165, v210);
												v212 = any(&v211);
												if v212 {
													'b55: {
														v215 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v216 = ceq_r(v208, splat(4u32 as u32));
														v218 = orr_r(v216, ceq_r(v208, splat(5u32 as u32)));
														v219 = v218;
														v220 = bic_r(v211, v219);
														v221 = any(&v220);
														if v221 {
															'b60: {
																v230 = ceq_r(v208, splat(1u32 as u32));
																v231 = v230;
																v232 = and_r(v220, v231);
																v233 = any(&v232);
																if v233 {
																	v239 = idcd3ffb830f82d25(cx, fp.wrapping_add(27648), v232, a0, a1, v215, a3);
																	v240 = bsl_r(v232, v239, v230);
																	v243 = v240;
																	break 'b60;
																} else {
																	v243 = v230;
																	break 'b60;
																}
															}
															v244 = bsl_r(v220, v243, v218);
															v236 = v244;
															break 'b55;
														} else {
															v236 = v218;
															break 'b55;
														}
													}
													v237 = bsl_r(v211, v236, v209);
													v224 = v237;
													break 'b50;
												} else {
													v224 = v209;
													break 'b50;
												}
											}
											'b61: {
												v225 = v224;
												v226 = and_r(v165, v225);
												v227 = bic_r(v165, v225);
												v228 = any(&v226);
												if v228 {
													v246 = ld64n((fp as u64).wrapping_add(13568) as u64);
													v247 = i53622f553761500e(cx, fp.wrapping_add(15360), v226, a0, a1, a2, v246, a3);
													v250 = v247;
													break 'b61;
												} else {
													v250 = splat(v13 as u32);
													break 'b61;
												}
											}
											'b66: {
												v251 = bsl_r(v227, splat(4294967295u32 as u32), v250);
												v252 = ceq_r(v251, splat(4294967295u32 as u32));
												v254 = and_r(v252, ceq_r(v208, splat(1u32 as u32)));
												v255 = v254;
												v256 = and_r(v165, v255);
												v257 = any(&v256);
												if v257 {
													'b69: {
														v259 = ld64n((fp as u64).wrapping_add(13568) as u64);
														v260 = ceq_r(v206, splat(4u32 as u32));
														v262 = orr_r(v260, ceq_r(v206, splat(5u32 as u32)));
														v263 = v262;
														v264 = bic_r(v256, v263);
														v265 = any(&v264);
														if v265 {
															'b72: {
																v273 = and_r(v264, v210);
																v274 = any(&v273);
																if v274 {
																	v280 = idcd3ffb830f82d25(cx, fp.wrapping_add(27648), v273, a0, a1, v259, a3);
																	v281 = bsl_r(v273, v280, v209);
																	v284 = v281;
																	break 'b72;
																} else {
																	v284 = v209;
																	break 'b72;
																}
															}
															v285 = bsl_r(v264, v284, v262);
															v277 = v285;
															break 'b69;
														} else {
															v277 = v262;
															break 'b69;
														}
													}
													v278 = bsl_r(v256, v277, v254);
													v268 = v278;
													break 'b66;
												} else {
													v268 = v254;
													break 'b66;
												}
											}
											'b73: {
												v269 = v268;
												v270 = and_r(v165, v269);
												v271 = any(&v270);
												if v271 {
													v287 = ld64n((fp as u64).wrapping_add(13824) as u64);
													v288 = i53622f553761500e(cx, fp.wrapping_add(15360), v270, a0, a1, a2, v287, a3);
													v289 = bsl_r(v270, v288, v251);
													v292 = v289;
													break 'b73;
												} else {
													v292 = v251;
													break 'b73;
												}
											}
											v294 = cne_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v165, v294);
											v296 = any(&v295);
											if v296 {
												{ let v = v292; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v308 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v295, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v308 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v299 = bsl_r(v295, splat(v92 as u32), v94);
												v300 = orr_r(v93, v295);
												(v148, v149) = (v300, v299);
												break 'b31;
											} else {
												(v148, v149) = (v93, v94);
												break 'b31;
											}
										} else {
											(v148, v149) = (v93, v94);
											break 'b31;
										}
									} else {
										(v148, v149) = (v93, v94);
										break 'b31;
									}
								}
								v150 = bic_r(v106, v148);
								v151 = any(&v150);
								if v151 {
									v303 = v92.wrapping_add(1u32);
									(v91, v92, v93, v94) = (v150, v303, v148, v149);
									continue 'l15;
								} else {
									(v97, v98) = (v148, v149);
									break 'b20;
								}
							} else {
								(v97, v98) = (v93, v94);
								break 'b20;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b20;
						}
					}
					v99 = bic_r(v86, v97);
					v100 = bsl_r(v99, splat(4294967295u32 as u32), v98);
					v76 = v100;
					break 'b11;
				}
			} else {
				v76 = splat(4294967295u32 as u32);
				break 'b11;
			}
		} else {
			v76 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v76;
}

/// `po_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3357d4a9becd7a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = clt_r(a2, splat(64u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u64(add64(a1, splat64(16u64 as u64)), v14);
			v21 = lda_u32(add64(a1, splat64(56u64 as u64)), v14);
			v23 = add_r(add_r(v21, splat(1712u32 as u32)), splat(2200u32 as u32));
			v28 = lda_u64_o(add64(v19, cat_w(add_r(v23, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v14);
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v32 = any(&v15);
		if v32 {
			v34 = lda_u64(a1, v15);
			v35 = add64(a1, splat64(72u64 as u64));
			v36 = i1b63e1d9ffc31b4e(cx, fp.wrapping_add(11776), v15, a0, a1, a2);
			v37 = i32975de5eda1ad70(cx, fp.wrapping_add(11776), v15, a0, v34, v35, v36);
			v38 = bsl_w(v15, v37, v31);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v31;
			break 'b6;
		}
	}
	return v41;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia33fe426b8ae9797(cx: Cx) {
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
	i9922e01e8bee6a69(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia359ed7f55729912(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v10 = a0.wrapping_add(8u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = a0.wrapping_add(40u64);
		v13 = (((v10 as u64)) as *const u64).read_unaligned();
		v14 = ic3bc06877c8e95eb(cx, fp.wrapping_add(1536), v1, v11, v12, v13, a1);
		v15 = a0.wrapping_add(24u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = (((v16.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v18)) {
			v21 = (((v15 as u64)) as *const u64).read_unaligned();
			v26 = (((v21.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = 0u32;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36f48400955b90b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	v2 = k;
	(v17, v18, v19, v20, v21, v22, v23) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v17);
			if v24 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v17);
				v42 = lda_u32(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
				v43 = clt_r(splat(v18 as u32), v42);
				v46 = and_r(v43, clt_r(v19, splat(2u32 as u32)));
				v47 = and_r(v17, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = i3130ba343f345636(cx, fp.wrapping_add(48640), v47, v52, a3, splat(v18 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i664fef8daf8de6d5(cx, fp.wrapping_add(48640), v56, a0, a1, a2, splat(v18 as u32));
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 1])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v19, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v20);
									v85 = ifd872ef8d990a5a2(cx, fp.wrapping_add(48640), v73, a0, a1, a2, splat(v18 as u32));
									v86 = bsl_w(v73, v85, v21);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v20, v21);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v22);
									v94 = ifd872ef8d990a5a2(cx, fp.wrapping_add(48640), v74, a0, a1, a2, splat(v18 as u32));
									v95 = bsl_w(v74, v94, v23);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v22, v23);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v19, splat(1u32 as u32)), v19);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v19, v20, v21, v22, v23);
							break 'b17;
						}
					}
					if v48 {
						v103 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22, v23) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v26, v27, v28, v29, v30) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
					break 'b6;
				}
			} else {
				(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
				break 'b6;
			}
		}
		'b12: {
			v31 = (l64(a0)[first(&v2) & 15] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				v106 = (fp as u64).wrapping_add(11776);
				v107 = (fp as u64).wrapping_add(67072);
				i9cc6d374311d81e8(cx, fp.wrapping_add(48640), v2, a0, a4, v106.wrapping_sub(v107));
				break 'b12;
			} else {
				v111 = (fp as u64).wrapping_add(11776);
				v112 = (fp as u64).wrapping_add(67072);
				ica855d72ba1e090d(cx, fp.wrapping_add(48640), v2, v31, a4, v111.wrapping_sub(v112));
				break 'b12;
			}
		}
		v116 = fla((fp as u64).wrapping_add(12080), 384);
		stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 384)) as *mut u8);
		v118 = fla((fp as u64).wrapping_add(12056), 384);
		v119 = cat_w(v27, R([vdupq_n_u32(0); 1]));
		stj_u64(v2, orr_r(v119, shl64(cat_w(v28, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 384)) as *mut u8);
		v124 = fla((fp as u64).wrapping_add(12040), 384);
		stj_u64(v2, v29, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 384)) as *mut u8);
		v126 = fla((fp as u64).wrapping_add(12048), 384);
		stj_u64(v2, v30, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 384)) as *mut u8);
		v128 = fla((fp as u64).wrapping_add(11776), 384);
		v129 = fla((fp as u64).wrapping_add(36352), 384);
		cpyb((fp as u64).wrapping_add(36352).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11776), &v2, 384);
		return ;
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia38942ddc912d17f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v85: R<2>;
	'b3: {
		v3 = k;
		v17 = (l64(a0)[first(&v3) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = (l64(a1)[first(&v3) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v3) & 15] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v38 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
			v41 = shr64(mul64(v33, cat_w(v38, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64);
			v46 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
			v49 = add64(v47, mul64(v41, splat64(64u64 as u64)));
			v54 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
			v57 = sub_r(a3, mul_r((lo::<1, 2>(v41)), v54));
			v62 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
			v63 = cat_w(v62, R([vdupq_n_u32(0); 1]));
			v64 = ne64(v63, splat64(0u64 as u64));
			v67 = and_r(v64, lt64(v63, add64(v49, splat64(64u64 as u64))));
			v69 = orr_r(v67, ceq_r(v54, splat(0u32 as u32)));
			v71 = orr_r(v69, cgt_r(v54, splat(15u32 as u32)));
			v73 = orr_r(v71, cge_r(v57, v54));
			v76 = orr_r(v73, cgt_r(v57, a3));
			v77 = and_r(v3, v76);
			v78 = (!0u64);
			v79 = bic_r(v3, v77);
			v80 = shl64(v49, (32u64 as u32) % 64);
			v83 = bsl_w(v79, orr_r(v80, cat_w(v57, R([vdupq_n_u32(0); 1]))), splat64(v78 as u64));
			v87 = v83;
			break 'b3;
		} else {
			v85 = i2429847dcbf64067(cx, fp.wrapping_add(0), v3, v17, v21, v26, a3);
			v87 = v85;
			break 'b3;
		}
	}
	return v87;
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a07b4ed05a358b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i52c18c6c4879dc95(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 16]; if b != 0 { let _ix = words1(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3d6463adae6f619(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v35 = lda_u64_o(add64(a0, add64(v20, mul64(splat64(8u64 as u64), v30))), v28);
			v40 = lda_u32_o(add64(a0, add64(v20, mul64(splat64(4u64 as u64), v30))), v29);
			v42 = bsl_w(v29, sx64(v40), v35);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i1f2015cd5a109b93(cx, fp.wrapping_add(0), v0, v10, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3e8c5c1834a08c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v60: u32;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v88: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: u64;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v125: u32;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v143: R<2>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v157: bool;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v183: u32;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v159: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v180: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 15] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i21b852d3c51def55(cx, fp.wrapping_add(4096), v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			v34 = cgt_r(v32, splat(4u32 as u32));
			v35 = and_r(v8, v34);
			v36 = bsl_r(v35, splat(4u32 as u32), v32);
			(v42, v43, v44, v45) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v46 = any(&v42);
					if v46 {
						v54 = clt_r(splat(v43 as u32), v36);
						v55 = and_r(v42, v54);
						v56 = any(&v55);
						if v56 {
							v60 = 64u32.wrapping_add(v43.wrapping_mul(16u32));
							v64 = lda_u32(add64(v30, splat64(((v60.wrapping_add(4u32) as u64)) as u64)), v55);
							v69 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v43)) as u64)) as u64)), v55);
							v72 = lda_u32(add64(v30, splat64(((v60 as u64)) as u64)), v55);
							v74 = cne_r(and_r(v72, splat(16u32 as u32)), splat(0u32 as u32));
							v75 = v74;
							v76 = and_r(v55, v75);
							v77 = add64(a0, splat64(304u64 as u64));
							v78 = lda_u32(v77, v76);
							v80 = and_r(v74, ceq_r(v64, v78));
							v82 = and_r(v80, ne64(v69, splat64(0u64 as u64)));
							(v85, v86, v87) = (v55, 0u32, v82);
							'l10: loop {
								'b15: {
									v88 = any(&v85);
									if v88 {
										v101 = and_r(clt_r(splat(v86 as u32), v64), v87);
										v102 = and_r(v85, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v30, splat64(((v60.wrapping_add(8u32).wrapping_add(v86) as u64)) as u64)), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v115 = (4u32.wrapping_mul(v86) as u64);
											v120 = bsl_r(v102, ceq_r(v111, and_r((lo::<1, 2>(shr64(v113, (v115 as u32) % 64))), splat(15u32 as u32))), v87);
											v121 = bic_r(v102, v44);
											v122 = any(&v121);
											if v122 {
												v125 = v86.wrapping_add(1u32);
												(v85, v86, v87) = (v121, v125, v120);
												continue 'l10;
											} else {
												v90 = v120;
												break 'b15;
											}
										} else {
											v90 = v87;
											break 'b15;
										}
									} else {
										v90 = v87;
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v55, v44);
									v93 = ceq_r(v90, R([vdupq_n_u32(0); 1]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v44);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v128 = i49bc3e6e37ab0873(cx, fp.wrapping_add(4096), v96, a0, 0u32);
											v129 = lda_u32(v77, v96);
											v131 = cgt_r(v129, splat(1u32 as u32));
											v132 = and_r(v96, v131);
											v133 = any(&v132);
											if v133 {
												(v154, v155, v156) = (v132, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v157 = any(&v154);
														if v157 {
															v165 = lda_u32(v77, v154);
															v167 = clt_r(splat(v155 as u32), v165);
															v168 = and_r(v154, v167);
															v169 = any(&v168);
															if v169 {
																v172 = i49bc3e6e37ab0873(cx, fp.wrapping_add(4096), v168, a0, v155);
																v174 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(4096), v168, 0u64, 0u32, v156, v172);
																v175 = bsl_w(v168, v174, v156);
																v176 = bic_r(v168, v44);
																v177 = any(&v176);
																if v177 {
																	v180 = v155.wrapping_add(1u32);
																	(v154, v155, v156) = (v176, v180, v175);
																	continue 'l23;
																} else {
																	v159 = v175;
																	break 'b31;
																}
															} else {
																v159 = v156;
																break 'b31;
															}
														} else {
															v159 = v156;
															break 'b31;
														}
													}
													v160 = bic_r(v132, v44);
													v161 = i0440b4cae300dcbd(cx, fp.wrapping_add(4096), v160, 0u64, 0u32, v159, 24301u64);
													v163 = bsl_w(v160, v161, v128);
													v143 = v163;
													break 'b24;
												}
											} else {
												v143 = v128;
												break 'b24;
											}
										}
										v144 = lo::<1, 2>(v69);
										v146 = i2c64bfe8a08053a5(cx, fp.wrapping_add(4096), v96, 0u64, 0u32, v143);
										v147 = i3a413a61fbfa76f3(cx, fp.wrapping_add(4096), v96, v29, v144, v146);
										v149 = ceq_r(v147, splat(0u32 as u32));
										v150 = and_r(v96, v149);
										v151 = bsl_r(v150, splat(if false { u32::MAX } else { 0 }), v45);
										v152 = orr_r(v44, v150);
										(v136, v137) = (v152, v151);
										break 'b22;
									} else {
										(v136, v137) = (v44, v45);
										break 'b22;
									}
								}
								v138 = bic_r(v55, v136);
								v139 = any(&v138);
								if v139 {
									v183 = v43.wrapping_add(1u32);
									(v42, v43, v44, v45) = (v138, v183, v136, v137);
									continue 'l3;
								} else {
									(v48, v49) = (v136, v137);
									break 'b9;
								}
							}
						} else {
							(v48, v49) = (v44, v45);
							break 'b9;
						}
					} else {
						(v48, v49) = (v44, v45);
						break 'b9;
					}
				}
				v50 = bic_r(v8, v48);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), v49);
				v40 = v51;
				break 'b4;
			}
		} else {
			v38 = ia173afab937641a2(cx, fp.wrapping_add(0), v8, v23, a1);
			v40 = v38;
			break 'b4;
		}
	}
	return v40;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4381e5d4e15e152(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v31: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v43: R<2>;
	let mut v48: u32;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v98: bool;
	let mut v93: R<1>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	'b4: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v18 = 0i32;
		v20 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v20)) {
			(v24, v25) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v26 = i61b7942c8abcc2f8(cx, fp.wrapping_add(8192), v5, a1, a2, v25);
				v28 = iba3b2a210bf2c6f2(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v24, v26);
				v29 = any(&v5);
				if v29 {
					v48 = v25.wrapping_add(1u32);
					if v29 {
						if ((v48 < v20)) {
							(v24, v25) = (v28, v48);
							continue 'l3;
						} else {
							v31 = v28;
							break 'b4;
						}
					} else {
						v31 = v28;
						break 'b4;
					}
				} else {
					v31 = v28;
					break 'b4;
				}
			}
		} else {
			v31 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	'b12: {
		v32 = i0440b4cae300dcbd(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v31, 24301u64);
		v34 = (((v21.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
		v36 = v21.wrapping_add(((v34 as u64)));
		v38 = (((v21.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
		v39 = (v38 as u64);
		v40 = v39.wrapping_add(1u64);
		v43 = cat_w(and_r((lo::<1, 2>(v32)), splat(v38 as u32)), R([vdupq_n_u32(0); 1]));
		if ((0u64 < v40)) {
			(v56, v57, v58, v59, v60) = (v5, v43, splat(v18 as u32), v11, 0u64);
			'l11: loop {
				'b18: {
					v61 = lo::<1, 2>(v57);
					v65 = { let mut b = bits(&v56); let mut o = [0; 16]; if b != 0 { let _ix = words1(v61); let _ab: u64 = 0u64.wrapping_add((v36 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
					v67 = ceq_r(v65, splat(0u32 as u32));
					v68 = and_r(v56, v67);
					v69 = bsl_r(v68, splat((0i64 as i32) as u32), v58);
					v70 = orr_r(v59, v68);
					v71 = bic_r(v56, v70);
					v72 = any(&v71);
					if v72 {
						(v88, v89, v90) = (v71, 0u32, splat(if true { u32::MAX } else { 0 }));
						'l17: loop {
							'b25: {
								v91 = any(&v88);
								if v91 {
									'b28: {
										v98 = (v89 < v20);
										if v98 {
											v101 = bsl_r(v88, v90, splat(if v98 { u32::MAX } else { 0 }));
											v104 = v101;
											break 'b28;
										} else {
											v104 = splat(if v98 { u32::MAX } else { 0 });
											break 'b28;
										}
									}
									v105 = v104;
									v106 = and_r(v88, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i1f2015cd5a109b93(cx, fp.wrapping_add(8192), v106, v21, sub_r(v65, splat(1u32 as u32)), splat(v89 as u32));
										v111 = i61b7942c8abcc2f8(cx, fp.wrapping_add(8192), v106, a1, a2, v89);
										v113 = bsl_r(v106, eq64(v110, v111), v90);
										v114 = bic_r(v106, v70);
										v115 = any(&v114);
										if v115 {
											v118 = v89.wrapping_add(1u32);
											(v88, v89, v90) = (v114, v118, v113);
											continue 'l17;
										} else {
											v93 = v113;
											break 'b25;
										}
									} else {
										v93 = v90;
										break 'b25;
									}
								} else {
									v93 = v90;
									break 'b25;
								}
							}
							v94 = v93;
							v95 = and_r(v71, v94);
							v96 = any(&v95);
							if v96 {
								v121 = i890bf98c898ed151(cx, fp.wrapping_add(8192), v95, v21, v61);
								v122 = bsl_r(v95, v121, v69);
								v123 = orr_r(v70, v95);
								(v83, v84) = (v123, v122);
								break 'b18;
							} else {
								(v83, v84) = (v70, v69);
								break 'b18;
							}
						}
					} else {
						(v83, v84) = (v70, v69);
						break 'b18;
					}
				}
				v85 = bic_r(v56, v83);
				v86 = any(&v85);
				if v86 {
					v126 = v60.wrapping_add(1u64);
					v128 = and_r(add64(v57, splat64(1u64 as u64)), splat64(v39 as u64));
					if v86 {
						if ((v126 < v40)) {
							(v56, v57, v58, v59, v60) = (v85, v128, v84, v83, v126);
							continue 'l11;
						} else {
							(v74, v75) = (v83, v84);
							break 'b12;
						}
					} else {
						(v74, v75) = (v83, v84);
						break 'b12;
					}
				} else {
					(v74, v75) = (v83, v84);
					break 'b12;
				}
			}
		} else {
			(v74, v75) = (v11, splat(v18 as u32));
			break 'b12;
		}
	}
	v76 = bic_r(v5, v74);
	return bsl_r(v76, splat((0i64 as i32) as u32), v75);
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4819432b2296358(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	'b5: {
		v1 = k;
		v11 = 0u32;
		v13 = (l64(a0)[first(&v1) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v1);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v38 = i9cbaea75ecc88bf5(cx, fp.wrapping_add(2560), v1, a0, v37, splat(a4 as u32));
			v39 = i0af369f25b25cbaa(cx, fp.wrapping_add(2560), v1, a0, v37);
			v41 = ceq_r(v39, splat(0u32 as u32));
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				'b8: {
					v50 = iafc2e335ae20c3d6(cx, fp.wrapping_add(2560), v43, a0, v38);
					v51 = v50;
					v52 = and_r(v43, v51);
					v53 = bic_r(v43, v51);
					v54 = any(&v52);
					if v54 {
						v60 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v52);
						v62 = add_r(sub_r(v60, splat(1u32 as u32)), splat(0u32 as u32));
						v65 = v62;
						break 'b8;
					} else {
						v65 = splat(v11 as u32);
						break 'b8;
					}
				}
				'b11: {
					v66 = any(&v53);
					if v66 {
						v71 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
						v72 = bsl_r(v53, v71, v65);
						v75 = v72;
						break 'b11;
					} else {
						v75 = v65;
						break 'b11;
					}
				}
				v76 = i85726ac7d9e6a363(cx, fp.wrapping_add(2560), v43, a1, v75);
				v77 = bsl_r(v43, v76, splat(4294967295u32 as u32));
				v48 = v77;
				break 'b5;
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i293ed1c7fb6d23de(cx, fp.wrapping_add(0), v1, v13, v17, v22, a3, a4);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

