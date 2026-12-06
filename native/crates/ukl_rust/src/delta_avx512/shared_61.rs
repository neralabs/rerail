//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id04e8cdccd22b8d6(cx: Cx) {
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
	i539114056a359242(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id06ede9a6dae969f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v63: R<2>;
	let mut v65: u64;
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
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
			if v58 {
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
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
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
							v131 = bic_r(v57, v108);
							if v110 {
								v135 = a2.wrapping_add(((v79.wrapping_mul(v47) as u64)));
								v136 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v138 = fla((cx.fp as u64).wrapping_add(28672), 176);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(20480), &v109, 176);
								v140 = (((v135 as u64)) as *const u64).read_unaligned();
								v141 = (v140 as u32);
								v142 = (l64(v138)[first(&v109) & 15] as u64);
								v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, v142, v141);
								v145 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v146 = (v145 as u32);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v42;
								break 'b25;
							}
						}
						v151 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v149 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v151);
						if v58 {
							v154 = v79.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v79 = v154;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id073930cdd6473ee(cx: Cx) {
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
	i124eed84d0b473fb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_scans`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id07be0ff93ff6936(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v98: u32;
	'b3: {
		v2 = k;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, a1), 1);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add_r(a1, splat(12u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v23), 1);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a1, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v44 = bsl_r(v34, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(a1, splat(8u32 as u32));
			v56 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			(v61, v62, v63, v64) = (v50, 0u32, splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(splat(v62 as u32), v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v80 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62)));
							v81 = add_r(a1, splat(v80 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v81), 1);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63, v64) = (v94, v98, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id132fed4bb41ce62(cx: Cx) {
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
	i9b16db010ee97f70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id15639531d294f56(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v34: R<1>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v71: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v76: bool;
	let mut v129: bool;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v78: R<1>;
	let mut v118: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v168: bool;
	let mut v103: R<1>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v115: u32;
	let mut v163: u32;
	let mut v179: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v170: R<2>;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v223: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v218: u32;
	let mut v245: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<2>;
	let mut v254: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v272: u32;
	v4 = k;
	v19 = fla((cx.fp as u64).wrapping_add(6912), 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(splat(v30 as u32), v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, splat64(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64)) as u64)), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v67 = icb0a70950149e2c4(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v30, add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v68 = ceq_r(v67, v24);
							(v73, v74, v75) = (v57, 0u32, v68);
							'l11: loop {
								'b24: {
									v76 = any(&v73);
									if v76 {
										v98 = and_r(clt_r(splat(v74 as u32), v67), v75);
										v99 = and_r(v73, v98);
										v100 = any(&v99);
										if v100 {
											v103 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v106 = add64(v62, mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v110 = lda_u32(add64(v106, splat64((((v74 as u64)).wrapping_mul(4u64)) as u64)), v99);
											v112 = bsl_r(v99, ceq_r(v110, splat(v74 as u32)), v75);
											if v100 {
												v115 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v99, v115, v112);
												continue 'l11;
											} else {
												v78 = v112;
												break 'b24;
											}
										} else {
											v78 = v75;
											break 'b24;
										}
									} else {
										v78 = v75;
										break 'b24;
									}
								}
								v80 = bsl_r(v57, orr_r(v31, v78), v31);
								v81 = add64(v19, splat64(36u64 as u64));
								v82 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v81, mul64(cat_w(v82, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v87 = add64(v19, splat64(16u64 as u64));
								v88 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v57, add_r(v88, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v87, mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, v67);
								v71 = v80;
								break 'b12;
							}
						} else {
							v71 = v31;
							break 'b12;
						}
					}
					if v45 {
						v118 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v44, v118, v71);
						continue 'l1;
					} else {
						v34 = v71;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v127, v128) = (v39, 0u32);
				'l13: loop {
					'b27: {
						v129 = any(&v127);
						if v129 {
							v147 = clt_r(splat(v128 as u32), v24);
							v148 = and_r(v127, v147);
							v149 = any(&v148);
							if v149 {
								v152 = add64(v19, splat64(56u64 as u64));
								v153 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v156 = add64(v152, mul64(cat_w(v153, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v156, splat64((((v128 as u64)).wrapping_mul(4u64)) as u64)), v148, splat(v128 as u32));
								if v149 {
									v163 = v128.wrapping_add(1u32);
									(v127, v128) = (v148, v163);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v131 = add64(v19, splat64(36u64 as u64));
					v132 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v131, mul64(cat_w(v132, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v137 = add64(v19, splat64(16u64 as u64));
					v138 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v39, add_r(v138, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v123 = fla((cx.fp as u64).wrapping_add(6916), 216);
		v124 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v124, |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v166, v167) = (v4, 0u32);
		'l21: loop {
			'b36: {
				v168 = any(&v166);
				if v168 {
					v174 = clt_r(splat(v167 as u32), v27);
					v175 = and_r(v166, v174);
					v176 = any(&v175);
					if v176 {
						'b40: {
							v179 = lda_u64(v21, v175);
							v184 = lda_u32(add64(v179, splat64(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64)) as u64)), v175);
							v187 = ceq_r(and_r(v184, splat(1u32 as u32)), splat(0u32 as u32));
							v188 = and_r(v175, v187);
							v189 = bic_r(v175, v188);
							v190 = any(&v189);
							if v190 {
								v193 = add64(v19, splat64(36u64 as u64));
								v194 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v189, v184);
								v199 = add64(v19, splat64(16u64 as u64));
								v200 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v204 = lda_u64(v21, v189);
								v205 = add64(v19, splat64(56u64 as u64));
								v206 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v210 = icb0a70950149e2c4(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v189, v204, v167, add64(v205, mul64(cat_w(v206, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
								sta_u32(v203, v189, v210);
								v212 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v189, add_r(v212, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v176 {
							v218 = v167.wrapping_add(1u32);
							(v166, v167) = (v175, v218);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v170 = fla((cx.fp as u64).wrapping_add(6924), 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v221, v222) = (v4, 0u32);
			'l39: loop {
				'b47: {
					v223 = any(&v221);
					if v223 {
						v240 = clt_r(splat(v222 as u32), v27);
						v241 = and_r(v221, v240);
						v242 = any(&v241);
						if v242 {
							'b50: {
								v245 = lda_u64(v21, v241);
								v247 = lda_u32(add64(v245, splat64(12u64 as u64)), v241);
								v248 = cne_r(v247, splat(0u32 as u32));
								v249 = v248;
								v250 = and_r(v241, v249);
								v251 = any(&v250);
								if v251 {
									v254 = lda_u64(v21, v250);
									v259 = lda_u32(add64(v254, splat64(((64u32.wrapping_add(v222.wrapping_mul(16u32)) as u64)) as u64)), v250);
									v261 = bsl_r(v250, ceq_r(v259, splat(32u32 as u32)), v248);
									v264 = v261;
									break 'b50;
								} else {
									v264 = v248;
									break 'b50;
								}
							}
							v265 = v264;
							v266 = bic_r(v241, v265);
							v267 = bsl_r(v266, splat(0u32 as u32), splat(1u32 as u32));
							v268 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v241, add_r(v268, v267), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v242 {
								v272 = v222.wrapping_add(1u32);
								(v221, v222) = (v241, v272);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v225 = fla((cx.fp as u64).wrapping_add(6920), 216);
				v226 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v227 = lda_u64(v21, v4);
				v229 = lda_u32(add64(v227, splat64(12u64 as u64)), v4);
				v231 = ceq_r(v229, splat(3u32 as u32));
				v232 = bic_r(v4, v231);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v226, bsl_r(v232, splat(0u32 as u32), v24)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v236 = fla((cx.fp as u64).wrapping_add(15872), 216);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id16d67732a865150(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ia5366e9883902d81(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i94e5ff55496ce866(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v60 {
			i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1be676c4cddbc9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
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
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1e49cd1733c3d03(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `wv_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id237d1a19fd1cc17(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v19: u32;
	let mut v30: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v34 = ceq_r(v33, splat(6u32 as u32));
		v37 = orr_r(v34, ceq_r(v33, splat(8u32 as u32)));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v41 = iace3e8c548e46209(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v38, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v44, v45) = (v38, v41);
			break 'b3;
		} else {
			(v44, v45) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			'b11: {
				v49 = a7.wrapping_add(324u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v50 as u32), a8), splat(0u32 as u32))));
				v57 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v46, v54), 1);
				v59 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(v59 as u32), mul_r(splat(4u32 as u32), v57));
				v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v61), 1);
				v65 = add_r(v64, splat(20u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v65), 1);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v71 = and_r(v46, v70);
				v72 = any(&v71);
				if v72 {
					v77 = ceq_r(v33, splat(3u32 as u32));
					v80 = orr_r(v77, ceq_r(v33, splat(4u32 as u32)));
					v81 = and_r(v71, v80);
					v82 = bsl_r(v81, splat(1u32 as u32), v45);
					v83 = orr_r(v44, v81);
					v84 = bic_r(v71, v83);
					v85 = any(&v84);
					if v85 {
						'b16: {
							v93 = cne_r(v33, splat(1u32 as u32));
							v96 = and_r(v93, cne_r(v33, splat(2u32 as u32)));
							v97 = and_r(v84, v96);
							v98 = any(&v97);
							if v98 {
								v101 = iace3e8c548e46209(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v102 = bsl_r(v97, v101, v82);
								v103 = orr_r(v83, v97);
								(v106, v107) = (v103, v102);
								break 'b16;
							} else {
								(v106, v107) = (v83, v82);
								break 'b16;
							}
						}
						v108 = bic_r(v84, v106);
						v109 = any(&v108);
						if v109 {
							v111 = (((v49 as u64)) as *const u32).read_unaligned();
							v115 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v111 as u32), a8), splat(1u32 as u32))));
							v118 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v108, v115), 1);
							v119 = fla((cx.fp as u64).wrapping_add(10240), 176);
							v120 = fla((cx.fp as u64).wrapping_add(15872), 176);
							i3dc1cfd586422c70(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v108, splat64(a0 as u64), a2, v118, a3, v30);
							v122 = fla((cx.fp as u64).wrapping_add(47616), 176);
							cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(47616), &v108, 176);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(15872), &v108, 176);
							v128 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v118), splat(0u32 as u32))));
							v131 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v108, v128), 1);
							v133 = i536b3850727360b1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v108, splat64(a1 as u64), v119, v131, splat64(a7 as u64), a8, a9);
							v134 = bsl_r(v108, v133, v107);
							v135 = orr_r(v106, v108);
							(v88, v89) = (v135, v134);
							break 'b11;
						} else {
							(v88, v89) = (v106, v107);
							break 'b11;
						}
					} else {
						(v88, v89) = (v83, v82);
						break 'b11;
					}
				} else {
					(v88, v89) = (v44, v45);
					break 'b11;
				}
			}
			v90 = bic_r(v46, v88);
			v91 = any(&v90);
			if v91 {
				'b21: {
					v139 = ceq_r(v33, splat(1u32 as u32));
					v140 = and_r(v90, v139);
					v141 = any(&v140);
					if v141 {
						v144 = fla((cx.fp as u64).wrapping_add(38144), 288);
						i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v140, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
						v146 = fla((cx.fp as u64).wrapping_add(76288), 288);
						cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(76288), &v140, 288);
						v148 = fla((cx.fp as u64).wrapping_add(47616), 288);
						cpyb((cx.fp as u64).wrapping_add(47616), (cx.fp as u64).wrapping_add(38144), &v140, 288);
						v150 = fla((cx.fp as u64).wrapping_add(9984), 288);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(47616), &v140, 288);
						v152 = i83c16311940733cc(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v140, v150, a9);
						v153 = bsl_r(v140, v152, v89);
						v154 = orr_r(v88, v140);
						(v157, v158) = (v154, v153);
						break 'b21;
					} else {
						(v157, v158) = (v88, v89);
						break 'b21;
					}
				}
				v159 = bic_r(v90, v157);
				v160 = any(&v159);
				if v160 {
					'b26: {
						v163 = ceq_r(v33, splat(2u32 as u32));
						v164 = and_r(v159, v163);
						v165 = any(&v164);
						if v165 {
							v168 = fla((cx.fp as u64).wrapping_add(19200), 4);
							{ let i = words1(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v170 = fla((cx.fp as u64).wrapping_add(19456), 4);
							{ let i = words1(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19456)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v172 = fla((cx.fp as u64).wrapping_add(38144), 288);
							i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v164, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v174 = fla((cx.fp as u64).wrapping_add(76288), 288);
							cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(76288), &v164, 288);
							v176 = fla((cx.fp as u64).wrapping_add(47616), 288);
							cpyb((cx.fp as u64).wrapping_add(47616), (cx.fp as u64).wrapping_add(38144), &v164, 288);
							v178 = fla((cx.fp as u64).wrapping_add(19712), 288);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(47616), &v164, 288);
							v180 = ibd916e6756eb74bb(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v164, v178, a9, v168, v170);
							v181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
							v182 = bsl_r(v164, v181, v158);
							v183 = orr_r(v157, v164);
							(v186, v187) = (v183, v182);
							break 'b26;
						} else {
							(v186, v187) = (v157, v158);
							break 'b26;
						}
					}
					v188 = bic_r(v159, v186);
					v189 = any(&v188);
					if v189 {
						v191 = ceq_r(v33, splat(3u32 as u32));
						v194 = orr_r(v191, ceq_r(v33, splat(4u32 as u32)));
						v195 = and_r(v188, v194);
						v196 = bsl_r(v195, splat(1u32 as u32), v187);
						v197 = orr_r(v186, v195);
						v198 = bic_r(v188, v197);
						v199 = any(&v198);
						if v199 {
							v202 = iace3e8c548e46209(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v198, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v203 = bsl_r(v198, v202, v196);
							v75 = v203;
							break 'b8;
						} else {
							v75 = v196;
							break 'b8;
						}
					} else {
						v75 = v187;
						break 'b8;
					}
				} else {
					v75 = v158;
					break 'b8;
				}
			} else {
				v75 = v89;
				break 'b8;
			}
		} else {
			v75 = v45;
			break 'b8;
		}
	}
	return v75;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id254b4cdb2b9054c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v51, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id27e37affe05d9b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2959aa9ba3f16ed(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<2>;
	v1 = k;
	v4 = lo::<1, 2>(a0);
	v5 = { let v = words1(v4); let l = words1(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<1, 2>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words1(v12); let l = words1(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 1])));
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2972edd9cb49fd5(cx: Cx) {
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
	icb8e446f84394cab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id299375415d3197d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2c960d5291c87c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i74adec206064b452(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2e370200034aac8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ia450ecf87a0a08cd(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = iacadf8296e4eb6cf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id30ab971bff883e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v101: R<1>;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v73 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v78 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v79 = cge_r(v73, splat(v78 as u32));
			v80 = v79;
			v81 = bic_r(v5, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v85 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v86 = (v85 != 0u32);
					if v86 {
						v101 = splat(if v86 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v97 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v99 = bsl_r(v81, splat(if ((v97 != 0u32)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
						v101 = v99;
						break 'b8;
					}
				}
				v102 = bsl_r(v81, v101, v79);
				v89 = v102;
				break 'b7;
			} else {
				v89 = v79;
				break 'b7;
			}
		}
		v90 = v89;
		v91 = and_r(v5, v90);
		v92 = bic_r(v5, v91);
		v93 = any(&v92);
		if v93 {
			v105 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v106 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v48, v105);
			v107 = mul_r(splat(8u32 as u32), v73);
			v110 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v107, splat(5u32 as u32))));
			v113 = ld_u32((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v92, v110), 1);
			v115 = ceq_r(v113, splat(1u32 as u32));
			v116 = and_r(v92, v115);
			v117 = any(&v116);
			if v117 {
				v120 = v106.wrapping_add(372u64);
				v123 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v107, splat(4u32 as u32))));
				v126 = ld_u32((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v116, v123), 1);
				{ let b = bits(&v116); let xs = words1(sub_r(splat(4294967295u32 as u32), v126)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v120 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id323151a1ca060b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id397dd8b37ce2fb2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3a0e3a40cadf745(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v20 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3bdd3be0946936a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = 0i64;
		v26 = (l64(a0)[first(&v1) & 15] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = and_r(a1, splat(255u32 as u32));
				v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v38 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
				v39 = and_r(v1, v38);
				v40 = any(&v39);
				if v40 {
					v47 = lda_u64(add64(a0, splat64(232u64 as u64)), v39);
					v48 = add64(a0, splat64(192u64 as u64));
					v49 = lda_u64(v48, v39);
					v50 = lda_u64(v48, v39);
					v52 = lda_u32(add64(a0, splat64(200u64 as u64)), v39);
					v53 = add_r(splat(4u32 as u32), v32);
					v55 = lda_u32(add64(v50, splat64(324u64 as u64)), v39);
					v62 = lda_u32(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v55, v52), v53))), R([vdupq_n_u32(0); 1]))), v39);
					v67 = lda_u64(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v62)), R([vdupq_n_u32(0); 1]))), v39);
					v68 = v67;
					(v71, v72) = (v39, v68);
					break 'b6;
				} else {
					(v71, v72) = (v4, splat64(v15 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v1, v71);
			v74 = any(&v73);
			if v74 {
				'b11: {
					v76 = add64(a0, splat64(176u64 as u64));
					v77 = lda_u64(v76, v73);
					v78 = add64(a0, splat64(192u64 as u64));
					v79 = lda_u64(v78, v73);
					v80 = lda_u64(v78, v73);
					v81 = add64(a0, splat64(200u64 as u64));
					v82 = lda_u32(v81, v73);
					v84 = lda_u32(add64(v80, splat64(324u64 as u64)), v73);
					v91 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v73);
					v92 = i0c54ea7d025f57d6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v77, v91, v32);
					v93 = add64(a0, splat64(184u64 as u64));
					v94 = lda_u64(v93, v73);
					v95 = lda_u64(v76, v73);
					v99 = lda_u32(add64(v95, cat_w(add_r(v92, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
					v100 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v94, v99);
					v101 = lda_u64(v76, v73);
					v103 = cat_w(add_r(v92, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v105 = lda_u32(add64(v101, v103), v73);
					v109 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v110 = and_r(v73, v109);
					v111 = bic_r(v73, v109);
					v112 = any(&v110);
					if v112 {
						v115 = lda_u64(v93, v110);
						v117 = if4976e744c3f9ba0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v115, add64(a0, splat64(208u64 as u64)), v100);
						v120 = v117;
						break 'b11;
					} else {
						v120 = splat(v14 as u32);
						break 'b11;
					}
				}
				'b14: {
					v121 = bsl_r(v111, splat(4294967295u32 as u32), v120);
					v123 = cne_r(v121, splat(4294967295u32 as u32));
					v124 = and_r(v73, v123);
					v125 = any(&v124);
					if v125 {
						v127 = add64(a0, splat64(208u64 as u64));
						v128 = fla((cx.fp as u64).wrapping_add(17920), 56);
						cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 56), l64(v127), &v124, 56);
						v130 = ld_u64(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
						v131 = fla((cx.fp as u64).wrapping_add(17952), 56);
						v132 = ld_u32(((cx.fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
						v137 = lda_u32(add64(v130, mul64(cat_w(add_r(v132, v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v124);
						v138 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, a0, v137);
						v139 = lda_u64(v78, v124);
						v140 = lda_u64(v78, v124);
						v141 = lda_u32(v81, v124);
						v142 = add_r(splat(4u32 as u32), v32);
						v144 = lda_u32(add64(v140, splat64(324u64 as u64)), v124);
						v151 = lda_u32(add64(v139, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v144, v141), v142))), R([vdupq_n_u32(0); 1]))), v124);
						v152 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v124, v138, v151, v34);
						v153 = bsl_w(v124, v152, v72);
						v154 = orr_r(v71, v124);
						(v157, v158) = (v154, v153);
						break 'b14;
					} else {
						(v157, v158) = (v71, v72);
						break 'b14;
					}
				}
				v159 = bic_r(v73, v157);
				v160 = any(&v159);
				if v160 {
					'b19: {
						v162 = lda_u64(v78, v159);
						v163 = lda_u64(v78, v159);
						v164 = lda_u32(v81, v159);
						v166 = lda_u32(add64(v163, splat64(324u64 as u64)), v159);
						v173 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v164), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v159);
						v174 = v173;
						v175 = lda_u64(v76, v159);
						v177 = lda_u32(add64(v175, v103), v159);
						v180 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
						v181 = v180;
						v182 = and_r(v159, v181);
						v183 = any(&v182);
						if v183 {
							v186 = lda_u64(v76, v182);
							v188 = lda_u32(add64(v186, v103), v182);
							v192 = bsl_r(v182, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v180);
							v195 = v192;
							break 'b19;
						} else {
							v195 = v180;
							break 'b19;
						}
					}
					'b22: {
						v196 = v195;
						v197 = and_r(v159, v196);
						v199 = bsl_r(v197, sub_r(R([vdupq_n_u32(0); 1]), v174), v174);
						v200 = lda_u64(v78, v159);
						v201 = lda_u64(v78, v159);
						v202 = lda_u32(v81, v159);
						v203 = add_r(splat(4u32 as u32), v32);
						v205 = lda_u32(add64(v201, splat64(324u64 as u64)), v159);
						v212 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v205, v202), v203))), R([vdupq_n_u32(0); 1]))), v159);
						v213 = lda_u64(v93, v159);
						v214 = add64(a0, splat64(208u64 as u64));
						v215 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v159, v213, v214, v100);
						v217 = cne_r(and_r(v212, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v220 = and_r(v217, cne_r(v215, splat(4294967295u32 as u32)));
						v221 = and_r(v159, v220);
						v222 = any(&v221);
						if v222 {
							v224 = i11801fbe418fdb31(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v221, a0, v214, v215, v212, v34);
							v225 = bsl_w(v221, v224, v158);
							v226 = orr_r(v157, v221);
							(v229, v230) = (v226, v225);
							break 'b22;
						} else {
							(v229, v230) = (v157, v158);
							break 'b22;
						}
					}
					v231 = bic_r(v159, v229);
					v232 = any(&v231);
					if v232 {
						v234 = lda_u64(v76, v231);
						v236 = lda_u32(add64(v234, v103), v231);
						v239 = ib16c16d3017c87b5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v100, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v199);
						v240 = lda_u64(v93, v231);
						v241 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v240, v100, v239, v212, v34);
						v242 = bsl_w(v231, v241, v230);
						v44 = v242;
						break 'b5;
					} else {
						v44 = v230;
						break 'b5;
					}
				} else {
					v44 = v158;
					break 'b5;
				}
			} else {
				v44 = v72;
				break 'b5;
			}
		} else {
			v42 = i1bede3b8f8bfcbab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v26, a1);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id41c3203e0f56fd9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = i6d214f3a16404c05(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id430c7046bee0d57(cx: Cx) {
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
	i045eed0c88c73e0c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id45ea9b2bf912434(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v17);
		v23 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id46a3967dae9cbd6(cx: Cx) {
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
	ia9a3d692dc023acc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4dd545c077e0b7d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i25a407740b46c3ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e95bc861e7804a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i3022603367736d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f4a6acd218718f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i06c76d8ae48bdf61(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i55d8bdc1c4f1d9fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

