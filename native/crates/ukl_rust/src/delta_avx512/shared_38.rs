//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7725f3f820601e20(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i6bb7ca31fba153fb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_proposer`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77296ff775dc9208(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v72: R<1>;
	let mut v78: bool;
	let mut v83: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v81: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v144: u32;
	'b3: {
		v0 = k;
		v147 = fla((fp as u64).wrapping_add(0), 4);
		v148 = (fp as u64).wrapping_add(0);
		v149 = a3.wrapping_sub(v148);
		v150 = add64(v147, splat64(v149 as u64));
		v17 = ie853d78b281b434d(cx, fp.wrapping_add(31232), v0, a0, a1, a2);
		{ let v = v17; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		sta_u32(a4, v0, splat(0u32 as u32));
		v20 = add64(a0, splat64(176u64 as u64));
		v21 = lda_u64(v20, v0);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v27 = R([{ let r = 0usize; vshlq_u32(and_r(v25, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))) }]);
		v28 = lda_u64(v20, v0);
		v31 = lda_u32_o(add64(v28, cat_w(a2, R([vdupq_n_u32(0); 1]))), v0);
		v32 = cne_r(v31, splat(2u32 as u32));
		v34 = orr_r(v32, ceq_r(v27, splat(0u32 as u32)));
		v35 = v34;
		v36 = bic_r(v0, v35);
		v37 = any(&v36);
		if v37 {
			v39 = i203c89bab91bc849(cx, fp.wrapping_add(31232), v36, a0, a1, a2);
			v40 = bsl_r(v36, v39, v34);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v34;
			break 'b3;
		}
	}
	'b7: {
		v44 = v43;
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u64(v20, v46);
			v53 = lda_u32_o(add64(v49, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
			v54 = fla((fp as u64).wrapping_add(31232), 296);
			cpy(at((fp as u64).wrapping_add(31232), iota(0), 296), l64(a0), &v46, 296);
			v56 = fla((fp as u64).wrapping_add(31488), 296);
			stj_u32(v46, v53, |j| (((fp as u64).wrapping_add(31488)).wrapping_add(j as u64 * 296)) as *mut u8);
			v58 = fla((fp as u64).wrapping_add(31492), 296);
			stj_u32(v46, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(j as u64 * 296)) as *mut u8);
			v60 = fla((fp as u64).wrapping_add(31496), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(j as u64 * 296)) as *mut u8);
			v62 = fla((fp as u64).wrapping_add(31500), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31500)).wrapping_add(j as u64 * 296)) as *mut u8);
			v64 = fla((fp as u64).wrapping_add(31504), 296);
			stj_u32(v46, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(31504)).wrapping_add(j as u64 * 296)) as *mut u8);
			v66 = fla((fp as u64).wrapping_add(31508), 296);
			stj_u32(v46, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(31508)).wrapping_add(j as u64 * 296)) as *mut u8);
			v68 = fla((fp as u64).wrapping_add(11264), 296);
			cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(31232), &v46, 296);
			(v74, v75, v76, v77) = (v46, 0u32, a2, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v78 = any(&v74);
					if v78 {
						'b13: {
							v83 = (v75 < 8u32);
							if v83 {
								v88 = bsl_r(v74, cne_r(R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((v75 as u32) % 32) as i32))) }]), splat(0u32 as u32)), splat(if v83 { u32::MAX } else { 0 }));
								v91 = v88;
								break 'b13;
							} else {
								v91 = splat(if v83 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v92 = v91;
						v93 = and_r(v74, v92);
						v94 = any(&v93);
						if v94 {
							'b18: {
								v96 = lda_u64(v20, v93);
								v100 = lda_u32(add64(v96, cat_w(add_r(v76, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v93);
								v105 = bsl_r(v93, add_r(v76, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v100)))), v76);
								v108 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((v75 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v109 = v108;
								v110 = bic_r(v93, v109);
								v111 = any(&v110);
								if v111 {
									v114 = i203c89bab91bc849(cx, fp.wrapping_add(31232), v110, a0, a1, v105);
									v115 = bsl_r(v110, v114, v108);
									v118 = v115;
									break 'b18;
								} else {
									v118 = v108;
									break 'b18;
								}
							}
							'b23: {
								v119 = v118;
								v120 = and_r(v93, v119);
								v121 = bic_r(v93, v120);
								v122 = bic_r(v121, v45);
								v123 = any(&v122);
								if v123 {
									v125 = lda_u32(a4, v122);
									sta_u32(a4, v122, add_r(v125, splat(1u32 as u32)));
									v128 = ie853d78b281b434d(cx, fp.wrapping_add(31232), v122, v68, a1, v105);
									v129 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v131 = clt_r(v128, v129);
									v132 = and_r(v122, v131);
									v133 = any(&v132);
									if v133 {
										{ let v = v128; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v149 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v141 = bsl_r(v132, v105, v77);
										v136 = v141;
										break 'b23;
									} else {
										v136 = v77;
										break 'b23;
									}
								} else {
									v136 = v77;
									break 'b23;
								}
							}
							v137 = bic_r(v93, v45);
							v138 = any(&v137);
							if v138 {
								v144 = v75.wrapping_add(1u32);
								(v74, v75, v76, v77) = (v137, v144, v105, v136);
								continue 'l6;
							} else {
								v80 = v136;
								break 'b12;
							}
						} else {
							v80 = v77;
							break 'b12;
						}
					} else {
						v80 = v77;
						break 'b12;
					}
				}
				v81 = bsl_r(v46, v80, splat(4294967295u32 as u32));
				v72 = v81;
				break 'b7;
			}
		} else {
			v72 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v72;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i772f74216aa2bc35(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = iaa5f307f01ec3341(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id1ba8af78dbc54b1(cx, fp.wrapping_add(56832), v5, v55);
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i8c83ba5cc216652d(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i9544cc2ab58bbe17(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				i1ddf26122bc9f811(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				i4c96f227cfc70ee9(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				ibbcace430f0ff529(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77423895955b3b19(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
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
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<1, 2>(v9), splat(0xff)));
		return v14;
	}
}

/// `ch_krel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77664686a6665ce9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v12 = cne_r(a4, splat(4294967295u32 as u32));
		v15 = and_r(v12, clt_r(a5, splat(64u32 as u32)));
		v16 = and_r(v0, v15);
		v17 = bic_r(v0, v15);
		v18 = add_r(a4, splat(2200u32 as u32));
		v23 = lda_u64_o(add64(a3, cat_w(add_r(v18, mul_r(splat(8u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v16);
		v24 = any(&v17);
		if v24 {
			v26 = i32975de5eda1ad70(cx, fp.wrapping_add(10752), v17, a0, a1, a2, a6);
			v27 = bsl_w(v17, v26, v23);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v23;
			break 'b3;
		}
	}
	return v30;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8b0b791326064(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = a1.wrapping_shr(12u32 as u32);
		v47 = (a1 & 4095u32);
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v52, add64(v45, splat64(((v46.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = 2u32.wrapping_mul(v46);
			v70 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v75 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_add(1u32).wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v77 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v79 = cge_r(v77, splat(64u32 as u32));
			v80 = bic_r(v63, v79);
			v81 = v70;
			v83 = shlv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
			v88 = bsl_w(v63, bsl_w(v80, orr_r(v83, v75), v70), v62);
			v91 = v88;
			break 'b6;
		} else {
			v91 = v62;
			break 'b6;
		}
	}
	return v91;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77f6b12b25eda37e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v72: R<1>;
	let mut v90: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	'b5: {
		v2 = k;
		v8 = 0u32;
		v18 = ia38942ddc912d17f(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v20 = lo::<1, 2>(shr64(v18, (32u64 as u32) % 64));
		v21 = lo::<1, 2>(v18);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v25);
			v34 = cgt_r(v32, splat(15u32 as u32));
			v35 = and_r(v25, v34);
			v39 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), bsl_r(v35, splat(15u32 as u32), v32))), v21);
			v40 = i089d5870496c1a8a(cx, fp.wrapping_add(5632), v25, a0, v20, v39, 1u32);
			v41 = lo::<1, 2>(v40);
			v42 = cge_r(v41, splat(240u32 as u32));
			v45 = and_r(v42, cne_r(v41, splat(255u32 as u32)));
			v46 = bic_r(v25, v45);
			v48 = bsl_r(v46, splat(0u32 as u32), sub_r(v41, splat(239u32 as u32)));
			v50 = cgt_r(v48, v21);
			v51 = and_r(v25, v50);
			v52 = orr_r(v24, v51);
			v53 = bic_r(v25, v52);
			v54 = any(&v53);
			if v54 {
				'b9: {
					v59 = sub_r(a3, v48);
					v61 = i089d5870496c1a8a(cx, fp.wrapping_add(5632), v53, a0, v20, sub_r(v39, v48), 1u32);
					v62 = lo::<1, 2>(v61);
					v64 = ceq_r(v62, splat(255u32 as u32));
					v65 = and_r(v53, v64);
					v66 = bic_r(v53, v64);
					v67 = any(&v65);
					if v67 {
						(v87, v88, v89) = (v65, v65, splat(v8 as u32));
						'l8: loop {
							v90 = any(&v87);
							if v90 {
								v92 = iota(cx.lid0 % 32);
								v93 = (words1(v92)[first(&v87) & 15] as u32);
								v95 = ceq_r(v92, splat(v93 as u32));
								v96 = and_r(v87, v95);
								v97 = (l64(a0)[first(&v96) & 15] as u64);
								v98 = (l64(a1)[first(&v96) & 15] as u64);
								v99 = (l64(a2)[first(&v96) & 15] as u64);
								v100 = (words1(v59)[first(&v96) & 15] as u32);
								v101 = ic2c7954034a1444b(cx, fp.wrapping_add(3584), v96, v97, v98, v99, 4u32, v100);
								v102 = bsl_r(v96, splat(v101 as u32), v89);
								v103 = bic_r(v87, v96);
								(v87, v88, v89) = (v103, v96, v102);
								continue 'l8;
							} else {
								v105 = bsl_r(v65, v89, v62);
								v72 = v105;
								break 'b9;
							}
						}
					} else {
						v72 = v62;
						break 'b9;
					}
				}
				v74 = cge_r(v72, splat(240u32 as u32));
				v75 = and_r(v66, v74);
				v76 = orr_r(v52, v75);
				v77 = bic_r(v53, v76);
				v78 = ceq_r(v72, splat(0u32 as u32));
				v81 = orr_r(v78, cgt_r(v72, v59));
				v82 = bic_r(v77, v81);
				v85 = bsl_r(v77, bsl_r(v82, sub_r(v59, v72), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
				v57 = v85;
				break 'b5;
			} else {
				v57 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v57;
}

/// `ch_pv_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i780f8425db9b4fb6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v9: i64;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0i64;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ceq_r(a3, splat(4294967294u32 as u32));
				v28 = v27;
				v29 = bic_r(v1, v28);
				v30 = any(&v29);
				if v30 {
					v36 = i42bc4117b4b12672(cx, fp.wrapping_add(9728), v29, a0, a1, a3);
					v37 = bsl_r(v29, v36, v27);
					v40 = v37;
					break 'b6;
				} else {
					v40 = v27;
					break 'b6;
				}
			}
			'b9: {
				v41 = v40;
				v42 = and_r(v1, v41);
				v43 = any(&v42);
				if v43 {
					v46 = lda_u32_o(add64(a1, splat64(416u64 as u64)), v42);
					v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					(v50, v51) = (v42, v47);
					break 'b9;
				} else {
					(v50, v51) = (v6, splat64(v9 as u64));
					break 'b9;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				v56 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v52);
				v57 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(9728), v52, a0, v56, a3, splat(4u32 as u32));
				v58 = bsl_w(v52, v57, v51);
				v34 = v58;
				break 'b5;
			} else {
				v34 = v51;
				break 'b5;
			}
		} else {
			v32 = i7ca869cc641d5385(cx, fp.wrapping_add(0), v1, v11, v15, v20, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `po_keyed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7858b27ff93c1510(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v30: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v66: u32;
	'b4: {
		v0 = k;
		v13 = lda_u64(a1, v0);
		v14 = add64(a1, splat64(72u64 as u64));
		v15 = i1b63e1d9ffc31b4e(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
		v16 = iabdb0f76460105df(cx, fp.wrapping_add(12800), v0, a0, v13, v14, v15);
		v18 = ceq_r(v16, splat(4294967295u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = lda_u64(a1, v20);
			v27 = lda_u32_o(add64(v23, cat_w(add_r(v16, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			(v32, v33, v34, v35) = (v20, 0u32, splat(2u32 as u32), v19);
			'l3: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = clt_r(splat(v33 as u32), v27);
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							v49 = lda_u64(a1, v45);
							v50 = add_r(v16, splat(56u32 as u32));
							v55 = lda_u64(add64(v49, cat_w(add_r(v50, splat(8u32.wrapping_mul(v33) as u32)), R([vdupq_n_u32(0); 1]))), v45);
							v56 = idcd3ffb830f82d25(cx, fp.wrapping_add(12800), v45, a0, a1, v55, a3);
							v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
							v59 = and_r(v45, v58);
							v60 = bsl_r(v59, splat(0u32 as u32), v34);
							v61 = orr_r(v35, v59);
							v62 = bic_r(v45, v61);
							v63 = any(&v62);
							if v63 {
								v66 = v33.wrapping_add(1u32);
								(v32, v33, v34, v35) = (v62, v66, v60, v61);
								continue 'l3;
							} else {
								(v38, v39) = (v61, v60);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v20, v38);
				v41 = bsl_r(v40, splat(1u32 as u32), v39);
				v30 = v41;
				break 'b4;
			}
		} else {
			v30 = splat(2u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78a787a56516bcdb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = iadcfcae475e3f02f(cx, fp.wrapping_add(2048), v2, a1, ({ let w0 = words1(a3); let w1 = words1(splat(a2 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), ({ let w0 = words1(a3); let w1 = words1(splat(a2 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) })));
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78b053b30664297c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v1, splat(v16 as u32), splat(v11 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v24 = (a3.wrapping_sub(1u32) as u64);
			v25 = add64(v22, splat64(v24 as u64));
			v27 = and_r(v25, splat64(((!v24)) as u64));
			v29 = add64(v27, splat64(((a2 as u64)) as u64));
			v31 = lt64(splat64(((4292870144u32 as u64)) as u64), v29);
			v32 = v31;
			v33 = bic_r(v18, v32);
			v34 = any(&v33);
			if v34 {
				v36 = i95e83e3a7eda492c(cx, fp.wrapping_add(3072), v33, a0, a1, v29);
				v38 = bsl_r(v33, ceq_r(v36, R([vdupq_n_u32(0); 1])), v31);
				v41 = v38;
				break 'b4;
			} else {
				v41 = v31;
				break 'b4;
			}
		}
		'b7: {
			v42 = v41;
			v43 = and_r(v18, v42);
			v44 = bsl_r(v43, splat(4294967295u32 as u32), v20);
			v45 = orr_r(v21, v43);
			v46 = bic_r(v18, v45);
			v47 = any(&v46);
			if v47 {
				v49 = lo::<1, 2>(v27);
				v51 = { let mut b = bits(&v46); let mut o = [0; 16]; if b != 0 { let a = [(v15 as u64); 16]; let xs = words1(v19); let ys = words1((lo::<1, 2>(v29))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v53 = ceq_r(v51, v19);
				v54 = and_r(v46, v53);
				v55 = bsl_r(v54, v49, v44);
				v56 = orr_r(v45, v54);
				v57 = bic_r(v46, v56);
				v58 = bsl_r(v57, v51, v19);
				(v61, v62, v63) = (v56, v58, v55);
				break 'b7;
			} else {
				(v61, v62, v63) = (v45, v19, v44);
				break 'b7;
			}
		}
		v64 = bic_r(v18, v61);
		v65 = any(&v64);
		if v65 {
			(v18, v19, v20, v21) = (v64, v62, v63, v61);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `hp_push`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78b6cb62aee71fe2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v48: bool;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	'b5: {
		v0 = k;
		v11 = lda_u32(a1, v0);
		v12 = mul_r(splat(8u32 as u32), a2);
		sta_u64_o(add64(a0, cat_w(add_r(v11, v12), R([vdupq_n_u32(0); 1]))), v0, a3);
		v19 = ceq_r(and_r(a2, splat(1)), splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v19);
		v22 = any(&v20);
		if v22 {
			'b6: {
				v25 = lda_u32(add64(a1, splat64(4u64 as u64)), v20);
				v26 = lda_u32(a1, v20);
				v27 = sub_r(a2, splat(1u32 as u32));
				v28 = mul_r(splat(8u32 as u32), v27);
				v32 = lda_u64_o(add64(a0, cat_w(add_r(v26, v28), R([vdupq_n_u32(0); 1]))), v20);
				v34 = ceq_r(v25, splat(3u32 as u32));
				v35 = bic_r(v20, v34);
				v37 = and_r(lt64s(a3, v32), splat(1));
				v42 = cne_r(bsl_r(v35, and_r(lt64s(v32, a3), splat(1)), v37), R([vdupq_n_u32(0); 1]));
				v43 = and_r(v20, v42);
				v44 = bic_r(v20, v42);
				v45 = any(&v43);
				if v45 {
					v50 = lda_u32(a1, v43);
					v54 = lda_u64_o(add64(a0, cat_w(add_r(v50, v12), R([vdupq_n_u32(0); 1]))), v43);
					v55 = lda_u32(a1, v43);
					v58 = add64(a0, cat_w(add_r(v55, v12), R([vdupq_n_u32(0); 1])));
					v59 = lda_u32(a1, v43);
					v63 = lda_u64_o(add64(a0, cat_w(add_r(v59, v28), R([vdupq_n_u32(0); 1]))), v43);
					sta_u64_o(v58, v43, v63);
					v65 = lda_u32(a1, v43);
					sta_u64_o(add64(a0, cat_w(add_r(v65, v28), R([vdupq_n_u32(0); 1]))), v43, v54);
					icb90d80a4a4b90aa(cx, fp.wrapping_add(2048), v43, a0, a1, v27);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v73 = any(&v44);
			if v73 {
				i828472c1d785de17(cx, fp.wrapping_add(2048), v44, a0, a1, a2);
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	'b13: {
		v48 = any(&v21);
		if v48 {
			v79 = cgt_r(a2, splat(0u32 as u32));
			v80 = and_r(v21, v79);
			v81 = any(&v80);
			if v81 {
				'b16: {
					v89 = mul_r(splat(2u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-1)) }]), splat(1u32 as u32)).0[r], vdupq_n_s32(-1)) }]));
					v90 = add64(a1, splat64(4u64 as u64));
					v91 = lda_u32(v90, v80);
					v92 = lda_u32(a1, v80);
					v97 = lda_u64_o(add64(a0, cat_w(add_r(v92, mul_r(splat(8u32 as u32), v89)), R([vdupq_n_u32(0); 1]))), v80);
					v99 = ceq_r(v91, splat(3u32 as u32));
					v100 = bic_r(v80, v99);
					v102 = and_r(lt64s(a3, v97), splat(1));
					v107 = cne_r(bsl_r(v100, and_r(lt64s(v97, a3), splat(1)), v102), R([vdupq_n_u32(0); 1]));
					v108 = and_r(v80, v107);
					v109 = bic_r(v80, v107);
					v110 = any(&v108);
					if v110 {
						icb90d80a4a4b90aa(cx, fp.wrapping_add(2048), v108, a0, a1, a2);
						break 'b16;
					} else {
						break 'b16;
					}
				}
				v116 = any(&v109);
				if v116 {
					v118 = lda_u32(v90, v109);
					v119 = lda_u32(a1, v109);
					v125 = lda_u64_o(add64(a0, cat_w(add_r(v119, mul_r(splat(8u32 as u32), add_r(v89, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v109);
					v127 = ceq_r(v118, splat(3u32 as u32));
					v128 = bic_r(v109, v127);
					v130 = and_r(lt64s(v125, a3), splat(1));
					v135 = cne_r(bsl_r(v128, and_r(lt64s(a3, v125), splat(1)), v130), R([vdupq_n_u32(0); 1]));
					v136 = and_r(v109, v135);
					v137 = any(&v136);
					if v137 {
						i828472c1d785de17(cx, fp.wrapping_add(2048), v136, a0, a1, a2);
						break 'b13;
					} else {
						break 'b13;
					}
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
	return add_r(a2, splat(1u32 as u32));
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78cb280c33645611(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v30: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v28: u32;
	let mut v44: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v42: u32;
	let mut v45: bool;
	let mut v65: bool;
	let mut v68: bool;
	let mut v47: u32;
	let mut v48: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: bool;
	let mut v72: bool;
	let mut v85: bool;
	let mut v83: bool;
	let mut v75: bool;
	let mut v78: bool;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a1 as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = (v14 == 4294967295u32);
		if v17 {
			v30 = 0u32;
			break 'b3;
		} else {
			v20 = (fp as u64).wrapping_add(19200);
			v21 = (fp as u64).wrapping_add(31232);
			ia4a1aba8766a849a(cx, fp.wrapping_add(22528), v0, a0, v14, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(19200), 80);
			v25 = (l64(v24)[first(&v0) & 15] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v28 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if ((v16 == 4294967295u32)) {
			v44 = 0u32;
			break 'b6;
		} else {
			v34 = (fp as u64).wrapping_add(19200);
			v35 = (fp as u64).wrapping_add(31232);
			ia4a1aba8766a849a(cx, fp.wrapping_add(22528), v0, a0, v16, v34.wrapping_sub(v35));
			v38 = fla((fp as u64).wrapping_add(19200), 80);
			v39 = (l64(v38)[first(&v0) & 15] as u64);
			core::ptr::copy((v39 as u64) as *const u8, (v34 as u64) as *mut u8, 80);
			v42 = (((v34.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b6;
		}
	}
	'b9: {
		v45 = (v16 != 4294967295u32);
		if v45 {
			v65 = (v16 != v14);
			v68 = v65;
			break 'b9;
		} else {
			v68 = v45;
			break 'b9;
		}
	}
	'b13: {
		if v68 {
			(v47, v48) = (v16, 0u32);
			'l12: loop {
				v49 = (fp as u64).wrapping_add(7168);
				v50 = (fp as u64).wrapping_add(22016);
				ia4a1aba8766a849a(cx, fp.wrapping_add(13312), v0, a0, v47, v49.wrapping_sub(v50));
				v53 = fla((fp as u64).wrapping_add(7168), 80);
				v54 = (l64(v53)[first(&v0) & 15] as u64);
				core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 80);
				v57 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v58 = i13f0014e647d9cf4(cx, fp.wrapping_add(13312), v0, v49);
				v59 = v48.wrapping_add(v58);
				v60 = any(&v0);
				if v60 {
					'b21: {
						v72 = (v57 != 4294967295u32);
						if v72 {
							v75 = (v57 != v14);
							v78 = v75;
							break 'b21;
						} else {
							v78 = v72;
							break 'b21;
						}
					}
					if v78 {
						(v47, v48) = (v57, v59);
						continue 'l12;
					} else {
						(v62, v63) = (v57, v59);
						break 'b13;
					}
				} else {
					(v62, v63) = (v57, v59);
					break 'b13;
				}
			}
		} else {
			(v62, v63) = (v16, 0u32);
			break 'b13;
		}
	}
	'b20: {
		if v17 {
			v85 = v17;
			break 'b20;
		} else {
			v83 = (v62 != v14);
			v85 = v83;
			break 'b20;
		}
	}
	'b28: {
		if v85 {
			if ((v30 > v44)) {
				v92 = v30;
				break 'b28;
			} else {
				v92 = v44;
				break 'b28;
			}
		} else {
			v90 = v44.wrapping_sub(v30).wrapping_add(v63);
			v92 = v90;
			break 'b28;
		}
	}
	v93 = fla((fp as u64).wrapping_add(12288), 24);
	v94 = add64(splat64(a2 as u64), v93);
	stj_u32(v0, splat(v14 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(v16 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(v30 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(v44 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(v92 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u8(v0, and_r(splat(if v85 { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	return ;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78e2e84f6d88fc3a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v117: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	i9698089b3dd3cd53(cx, fp.wrapping_add(38912), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = iaa5f307f01ec3341(cx, fp.wrapping_add(38912), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id1ba8af78dbc54b1(cx, fp.wrapping_add(38912), v5, v55);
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i8c83ba5cc216652d(cx, fp.wrapping_add(38912), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i69bb0c54529c180e(cx, fp.wrapping_add(38912), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				i9544cc2ab58bbe17(cx, fp.wrapping_add(38912), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i69bb0c54529c180e(cx, fp.wrapping_add(38912), v98, v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				if4daf4530e836ee3(cx, fp.wrapping_add(38912), v98, v101, v117, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78ec48b30eb84631(cx: Cx) {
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
	i17fc43b882378214(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7918d9651ac3f85f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 15] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										i23d9d4a003f669ea(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										i66d9b3ba0075fbd4(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i317a612b8e3ead77(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i5f8d55f0c75e63bf(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i791f1eecd1e23135(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i533de8f3d04a5ac1(cx, fp.wrapping_add(11264), v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 16]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = ief38a5264ab6bf83(cx, fp.wrapping_add(11264), v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words1(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 16]; if b != 0 { let a = l64(v43); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `wv_writer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i795a44bcf06fb38c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v25: u32;
	let mut v40: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	'b3: {
		v2 = k;
		v17 = a2.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v18.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v25 != 1610612737u32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v29 = (((v17 as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = i09f775682f7a3f4e(cx, fp.wrapping_add(2560), v2, a0, v36, a4);
			v38 = i47366063480644b9(cx, fp.wrapping_add(2560), v2, a0, v37);
			if v38 {
				v40 = 4294967295u32;
				break 'b3;
			} else {
				v43 = i0c0c589ca0cfeff2(cx, fp.wrapping_add(2560), v2, a0, v37);
				if v43 {
					v40 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v46 = i43c47242fa340221(cx, fp.wrapping_add(2560), v2, a0, a1, a2, a3, a4, a5);
						v47 = (v46 != 4294967295u32);
						if v47 {
							v49 = (v46 != 4294967294u32);
							v52 = v49;
							break 'b10;
						} else {
							v52 = v47;
							break 'b10;
						}
					}
					'b13: {
						if v52 {
							v54 = (v46 != 4294967293u32);
							v57 = v54;
							break 'b13;
						} else {
							v57 = v52;
							break 'b13;
						}
					}
					'b16: {
						if v57 {
							v59 = (v46 != 4294967292u32);
							v62 = v59;
							break 'b16;
						} else {
							v62 = v57;
							break 'b16;
						}
					}
					if v62 {
						v40 = v46;
						break 'b3;
					} else {
						v40 = 4294967295u32;
						break 'b3;
					}
				}
			}
		}
	}
	return v40;
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i795d2fe7f2ddfc5c(cx: Cx) {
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
	ie0210090142ee1f1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a0e85f4926d8a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v69: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v66: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i2c626f99e83ff0d4(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v69 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i2c626f99e83ff0d4(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i2c626f99e83ff0d4(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v66 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v66 >= 64u32)) {
				v69 = v59;
				break 'b3;
			} else {
				v72 = (v59 as u64);
				v74 = v72.wrapping_shl(((v66 as u64)) as u32);
				v77 = (((v74 | ((v64 as u64)))) as i64);
				v69 = v77;
				break 'b3;
			}
		}
	}
	return v69;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79e6bcf49d709cbc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v31: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v39: u32;
	let mut v43: u32;
	let mut v48: u64;
	let mut v51: u32;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v86: bool;
	let mut v77: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v119: i64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v101: u8;
	let mut v102: u32;
	let mut v104: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v132: R<2>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v116: u32;
	let mut v153: u32;
	let mut v149: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v168: u32;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v145: i64;
	let mut v147: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = i69bb0c54529c180e(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v26 > 4u32)) {
			v31 = 4u32;
			break 'b3;
		} else {
			v31 = v26;
			break 'b3;
		}
	}
	'b7: {
		if ((0u32 < v31)) {
			(v34, v35, v36, v37) = (v8, 0u32, v13, splat(if v22 { u32::MAX } else { 0 }));
			'l6: loop {
				'b10: {
					v39 = 64u32.wrapping_add(v35.wrapping_mul(16u32));
					v43 = (((base_on(&v34, (v24.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((base_on(&v34, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v35)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v51 = (((base_on(&v34, (v24.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v53 = (((v51 & 16u32)) != 0u32);
					if v53 {
						v63 = (((base_on(&v34, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v65 = bsl_r(v34, splat(if ((v43 == v63)) { u32::MAX } else { 0 }), splat(if v53 { u32::MAX } else { 0 }));
						v68 = v65;
						break 'b10;
					} else {
						v68 = splat(if v53 { u32::MAX } else { 0 });
						break 'b10;
					}
				}
				v70 = and_r(v68, splat(if ((v48 != 0u64)) { u32::MAX } else { 0 }));
				(v72, v73, v74) = (v34, 0u32, v70);
				'l11: loop {
					'b16: {
						v75 = any(&v72);
						if v75 {
							'b17: {
								v86 = (v73 < v43);
								if v86 {
									v89 = bsl_r(v72, v74, splat(if v86 { u32::MAX } else { 0 }));
									v92 = v89;
									break 'b17;
								} else {
									v92 = splat(if v86 { u32::MAX } else { 0 });
									break 'b17;
								}
							}
							v93 = v92;
							v94 = and_r(v72, v93);
							v95 = any(&v94);
							if v95 {
								v101 = (((v24.wrapping_add(((v39.wrapping_add(8u32).wrapping_add(v73) as u64))) as u64)) as *const u8).read_unaligned();
								v102 = (v101 as u32);
								v104 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v111 = bsl_r(v94, splat(if ((v102 == ((((v104.wrapping_shr(((4u32.wrapping_mul(v73) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v74);
								v112 = bic_r(v94, v36);
								v113 = any(&v112);
								if v113 {
									v116 = v73.wrapping_add(1u32);
									(v72, v73, v74) = (v112, v116, v111);
									continue 'l11;
								} else {
									v77 = v111;
									break 'b16;
								}
							} else {
								v77 = v74;
								break 'b16;
							}
						} else {
							v77 = v74;
							break 'b16;
						}
					}
					'b24: {
						v78 = bic_r(v34, v36);
						v80 = ceq_r(v77, R([vdupq_n_u32(0); 1]));
						v81 = and_r(v78, v80);
						v82 = bic_r(v78, v81);
						v83 = bic_r(v82, v36);
						v84 = any(&v83);
						if v84 {
							'b29: {
								v119 = ibccc90ca85e88690(cx, fp.wrapping_add(4096), v83, a0, 0u32);
								v120 = a0.wrapping_add(304u64);
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								if ((v121 > 1u32)) {
									'b34: {
										if v84 {
											v153 = (((v120 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v153)) {
												(v143, v144) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l37: loop {
													v145 = ibccc90ca85e88690(cx, fp.wrapping_add(4096), v83, a0, v144);
													v147 = i0440b4cae300dcbd(cx, fp.wrapping_add(4096), v83, 0u64, 0u32, v143, ((v145 as u64)));
													if v84 {
														v159 = v144.wrapping_add(1u32);
														if v84 {
															v162 = (((v120 as u64)) as *const u32).read_unaligned();
															if ((v159 < v162)) {
																(v143, v144) = (v147, v159);
																continue 'l37;
															} else {
																v149 = v147;
																break 'b34;
															}
														} else {
															v149 = v147;
															break 'b34;
														}
													} else {
														v149 = v147;
														break 'b34;
													}
												}
											} else {
												v149 = splat64(2611923443488327891u64 as u64);
												break 'b34;
											}
										} else {
											v149 = splat64(2611923443488327891u64 as u64);
											break 'b34;
										}
									}
									v150 = i0440b4cae300dcbd(cx, fp.wrapping_add(4096), v83, 0u64, 0u32, v149, 24301u64);
									v151 = v150;
									v132 = v151;
									break 'b29;
								} else {
									v132 = splat64(v119 as u64);
									break 'b29;
								}
							}
							v133 = (v48 as u32);
							v135 = i2c64bfe8a08053a5(cx, fp.wrapping_add(4096), v83, 0u64, 0u32, v132);
							v136 = ia30a262c6d4a72e5(cx, fp.wrapping_add(4096), v83, v23, v133, v135);
							v138 = ceq_r(v136, splat(0u32 as u32));
							v139 = and_r(v83, v138);
							v140 = bsl_r(v139, splat(if false { u32::MAX } else { 0 }), v37);
							v141 = orr_r(v36, v139);
							(v125, v126) = (v141, v140);
							break 'b24;
						} else {
							(v125, v126) = (v36, v37);
							break 'b24;
						}
					}
					v127 = bic_r(v34, v125);
					v128 = any(&v127);
					if v128 {
						v168 = v35.wrapping_add(1u32);
						if v128 {
							if ((v168 < v31)) {
								(v34, v35, v36, v37) = (v127, v168, v125, v126);
								continue 'l6;
							} else {
								(v55, v56) = (v125, v126);
								break 'b7;
							}
						} else {
							(v55, v56) = (v125, v126);
							break 'b7;
						}
					} else {
						(v55, v56) = (v125, v126);
						break 'b7;
					}
				}
			}
		} else {
			(v55, v56) = (v13, splat(if v22 { u32::MAX } else { 0 }));
			break 'b7;
		}
	}
	v57 = bic_r(v8, v55);
	return bsl_r(v57, splat(if true { u32::MAX } else { 0 }), v56);
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79f59714e2938714(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: u64;
	let mut v18: u64;
	let mut v45: u32;
	let mut v29: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v42: u32;
	let mut v40: u32;
	let mut v43: R<1>;
	'b8: {
		'b3: {
			v3 = k;
			v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
			v13 = (words1(v12)[first(&v3) & 15] as u32);
			v14 = (v13 > v10);
			if v14 {
				break 'b3;
			} else {
				if ((a1 > v10.wrapping_sub(v13))) {
					break 'b3;
				} else {
					v45 = v13;
					break 'b8;
				}
			}
		}
		'b9: {
			v16 = (v13 as u64);
			v18 = v16.wrapping_add(((a1 as u64)));
			if v14 {
				v29 = v16;
				break 'b9;
			} else {
				v27 = (v10 as u64);
				v29 = v27;
				break 'b9;
			}
		}
		'b12: {
			if ((v18 > v29)) {
				v32 = v18.wrapping_sub(v29);
				v35 = v32;
				break 'b12;
			} else {
				v35 = 0u64;
				break 'b12;
			}
		}
		'b15: {
			v36 = a0.wrapping_add(340u64);
			if ((v35 > 4294967295u64)) {
				v42 = 4294967295u32;
				break 'b15;
			} else {
				v40 = (v35 as u32);
				v42 = v40;
				break 'b15;
			}
		}
		{ let b = bits(&v3); if b != 0 { let x = (v42 as u32); let _ = AtomicU32::from_ptr((v36 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
		v45 = 4294967295u32;
		break 'b8;
	}
	return v45;
}

/// `po_price_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a143909a9ea71df(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: u64) {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v21: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v321: u64;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v322: u64;
	let mut v114: R<2>;
	let mut v323: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v324: u64;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v325: u64;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v244: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v264: R<2>;
	let mut v277: R<1>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	'b3: {
		v4 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v21 = 0u64;
		v29 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1 as u64)) as *const u64).read_unaligned();
		v33 = fla((fp as u64).wrapping_add(11520), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(11528), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(11536), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = fla((fp as u64).wrapping_add(11544), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11552), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11552)).wrapping_add(j as u64 * 48)) as *mut u8);
		v43 = fla((fp as u64).wrapping_add(11560), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(11564), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
		v47 = i59e28c49e6b69709(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v48 = fla((fp as u64).wrapping_add(13312), 4);
		v49 = i13d93e2780f5f4d3(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v48);
		v50 = fla((fp as u64).wrapping_add(14080), 4);
		v321 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v52 = ia328d2a6cf2831ed(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v321);
		v53 = v31.wrapping_add(1448u32);
		v55 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = add64(splat64(v29 as u64), cat_w(v55, R([vdupq_n_u32(0); 1])));
		v58 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v59 = ceq_r(v58, v49);
		v60 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v62 = cne_r(v52, splat(4294967295u32 as u32));
		v63 = bic_r(v4, v62);
		v66 = ceq_r(v60, orr_r(v49, bsl_r(v63, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v67 = v31.wrapping_add(936u32);
		v69 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), a2));
		v72 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v69), 1);
		v73 = i45bdb280d7db5317(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v74 = ceq_r(v73, R([vdupq_n_u32(0); 1]));
		v75 = v74;
		v76 = and_r(v4, v75);
		v77 = any(&v76);
		if v77 {
			v79 = i95103555873588a2(cx, fp.wrapping_add(19456), v76, a0, a1, a2);
			v80 = i4503aac9f6d6299e(cx, fp.wrapping_add(19456), v76, v32, v79);
			v81 = bsl_r(v76, v80, v74);
			v84 = v81;
			break 'b3;
		} else {
			v84 = v74;
			break 'b3;
		}
	}
	'b6: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = any(&v86);
		if v87 {
			stj_u32(v86, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
			v90 = v59;
			v91 = and_r(v86, v90);
			v92 = bic_r(v86, v90);
			v94 = lt64(v72, splat64(65536u64 as u64));
			v95 = bic_r(v91, v94);
			stj_u64(v86, bsl_w(v92, splat64(65536u64 as u64), bsl_w(v95, splat64(65536u64 as u64), v72)), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v86, orr_r(bsl_r(v92, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
			v102 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
			stj_u64(v86, v102, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
			v104 = fla((fp as u64).wrapping_add(17920), 48);
			cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v86, 48);
			v109 = v86;
			break 'b6;
		} else {
			v109 = v16;
			break 'b6;
		}
	}
	v110 = bic_r(v4, v109);
	v111 = any(&v110);
	if v111 {
		'b11: {
			v113 = fla((fp as u64).wrapping_add(15360), 4);
			v322 = (fp as u64).wrapping_add(15360);
			v114 = fla((fp as u64).wrapping_add(15616), 4);
			v323 = (fp as u64).wrapping_add(15616);
			v115 = i2e2b30f4b5586a95(cx, fp.wrapping_add(19456), v110, splat64(a0 as u64), splat64(a1 as u64), a2, v322, v323);
			v116 = ceq_r(v115, splat(4294967295u32 as u32));
			v117 = v116;
			v118 = and_r(v110, v117);
			v119 = any(&v118);
			if v119 {
				v122 = i5358729d3ba5f4a3(cx, fp.wrapping_add(19456), v118, a0, a1, a2);
				v123 = i59e28c49e6b69709(cx, fp.wrapping_add(19456), v118, a0, a1, a2);
				v124 = i83af6818abe595aa(cx, fp.wrapping_add(19456), v118, v32, v122, v123);
				v126 = bsl_r(v118, cne_r(v124, splat(4294967295u32 as u32)), v116);
				v129 = v126;
				break 'b11;
			} else {
				v129 = v116;
				break 'b11;
			}
		}
		v130 = v129;
		v131 = and_r(v110, v130);
		v132 = fla((fp as u64).wrapping_add(17920), 48);
		v133 = add64(splat64(a4 as u64), v132);
		cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v131, 48);
		v135 = orr_r(v109, v131);
		v136 = bic_r(v110, v135);
		v137 = any(&v136);
		if v137 {
			'b16: {
				v139 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v141 = cne_r(v139, splat(4294967295u32 as u32));
				v142 = and_r(v136, v141);
				v143 = bic_r(v136, v141);
				v144 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v145 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v146 = bsl_r(v143, v145, v144);
				v147 = fla((fp as u64).wrapping_add(13568), 4);
				v324 = (fp as u64).wrapping_add(13568);
				v148 = id1b2d13a1b29dc8e(cx, fp.wrapping_add(19456), v136, v47, v49, v324);
				stj_u32(v136, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
				v150 = i84b2036504eb5dca(cx, fp.wrapping_add(19456), v136, a0, v146, 0u64, 0u32);
				stj_u64(v136, v150, |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
				v152 = and_r(v136, v62);
				v153 = bic_r(v136, v62);
				v154 = any(&v152);
				if v154 {
					v157 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v158 = cat_w(v157, R([vdupq_n_u32(0); 1]));
					v159 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v163 = orr_r(v148, shlv64(v158, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v159), R([vdupq_n_u32(0); 1]))), splat(63))));
					v164 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v165 = add_r(v164, splat(1u32 as u32));
					v167 = iad27571ddcda1bca(cx, fp.wrapping_add(19456), v152, splat64(a0 as u64), v146, v163, v165, add64(v33, splat64(32u64 as u64)));
					v170 = v167;
					break 'b16;
				} else {
					v170 = splat64(v21 as u64);
					break 'b16;
				}
			}
			'b19: {
				v171 = any(&v153);
				if v171 {
					v173 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v175 = iad27571ddcda1bca(cx, fp.wrapping_add(19456), v153, splat64(a0 as u64), v146, v148, v173, add64(v33, splat64(32u64 as u64)));
					v176 = bsl_w(v153, v175, v170);
					v179 = v176;
					break 'b19;
				} else {
					v179 = v170;
					break 'b19;
				}
			}
			'b24: {
				stj_u64(v136, v179, |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
				v181 = i45bdb280d7db5317(cx, fp.wrapping_add(19456), v136, a0, a1, a2);
				v183 = ceq_r(v181, R([vdupq_n_u32(0); 1]));
				v184 = and_r(v136, v183);
				v185 = any(&v184);
				if v185 {
					'b25: {
						stj_u64(v184, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v184, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						v189 = v59;
						v190 = and_r(v184, v189);
						v191 = any(&v190);
						if v191 {
							v199 = lt64(v72, splat64(65536u64 as u64));
							v200 = bic_r(v190, v199);
							stj_u64(v190, bsl_w(v200, splat64(65536u64 as u64), v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v190, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v206 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
					stj_u32(v184, orr_r(v206, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v209 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					stj_u64(v184, v209, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v184, 48);
					v212 = orr_r(v135, v184);
					v194 = v212;
					break 'b24;
				} else {
					v194 = v135;
					break 'b24;
				}
			}
			v195 = bic_r(v136, v194);
			v196 = any(&v195);
			if v196 {
				'b32: {
					v214 = ld_u64(((fp as u64).wrapping_add(11544)) as *const u8, iota(0), 48);
					v215 = fla((fp as u64).wrapping_add(16384), 4);
					v325 = (fp as u64).wrapping_add(16384);
					v216 = ib623c6009fb3ee50(cx, fp.wrapping_add(19456), v195, splat64(a0 as u64), splat64(a1 as u64), a2, v146, v49, v214, v325);
					v217 = v66;
					v218 = bic_r(v195, v217);
					stj_u64(v195, bsl_w(v218, v216, v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
					v221 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					stj_u32(v195, bsl_r(v218, v221, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v224 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(16 * r)) }]);
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v195, v226);
					v228 = any(&v227);
					if v228 {
						'b33: {
							v231 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
							v233 = lt64(splat64(65536u64 as u64), v231);
							v234 = and_r(v227, v233);
							v235 = any(&v234);
							if v235 {
								stj_u64(v234, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v244 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
						stj_u32(v227, orr_r(v244, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v238 = and_r(v195, v62);
					v239 = any(&v238);
					if v239 {
						v250 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
						v251 = fla((fp as u64).wrapping_add(17152), 4);
						v252 = i13d93e2780f5f4d3(cx, fp.wrapping_add(19456), v238, splat64(a0 as u64), splat64(a1 as u64), v52, v250, v251);
						v254 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), v52));
						v257 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v238, v254), 1);
						v259 = ceq_r(v257, v252);
						v260 = and_r(v238, v259);
						v261 = any(&v260);
						if v261 {
							v277 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), v52));
							v280 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v260, v277), 1);
							v282 = lt64(v280, splat64(65536u64 as u64));
							v283 = bic_r(v260, v282);
							v285 = bsl_w(v260, bsl_w(v283, splat64(65536u64 as u64), v280), splat64(65536u64 as u64));
							v264 = v285;
							break 'b38;
						} else {
							v264 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v264 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v265 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					v266 = ge64(splat64(4294967295u64 as u64), v265);
					v269 = and_r(v266, ge64(splat64(4294967295u64 as u64), v264));
					v270 = and_r(v195, v269);
					v272 = shr64(mul64(v265, v264), (16u64 as u32) % 64);
					v273 = bic_r(v195, v270);
					v274 = any(&v273);
					if v274 {
						v289 = ge64(v265, v264);
						v290 = bic_r(v273, v289);
						v291 = bsl_w(v290, v264, v265);
						v292 = bsl_w(v290, v265, v264);
						v294 = ibf4c80cc9448a805(cx, fp.wrapping_add(20992), v273, shr64(v291, (16u64 as u32) % 64), v292);
						v295 = bsl_w(v273, v294, v272);
						v298 = v295;
						break 'b41;
					} else {
						v298 = v272;
						break 'b41;
					}
				}
				'b44: {
					stj_u64(v195, v298, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					v300 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(16 * r)) }]);
					v302 = cne_r(v300, splat(0u32 as u32));
					v303 = bic_r(v195, v302);
					v304 = any(&v303);
					if v304 {
						v306 = i1a76a059503bf582(cx, fp.wrapping_add(19456), v303, a0, a1, a2, a3, v216);
						v307 = bsl_w(v303, v306, splat64(18446744073709551615u64 as u64));
						v310 = v307;
						break 'b44;
					} else {
						v310 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v312 = ne64(v310, splat64(18446744073709551615u64 as u64));
					v313 = and_r(v195, v312);
					v314 = any(&v313);
					if v314 {
						stj_u64(v313, v310, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v195, 48);
				return ;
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

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a2073ad9c6d6a54(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a268d317a36d9f5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i813ac22a88cb1bcb(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i75facd77699aae80(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i024905243c6ef442(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

