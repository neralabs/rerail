//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ee344bfe84cbff9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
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
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5eef80a4767b1c18(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v170: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = iad7a998fc798ab4d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (cx.fp as u64).wrapping_add(22272);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
				v149 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 48);
				core::ptr::copy((v147 as u64) as *const u8, (v136 as u64) as *mut u8, 48);
				v153 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v153);
				v156 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v156);
				v158 = (((v123 as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v158);
				v160 = (((v137 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v160);
				v162 = id9c8eb6611ad377b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v119, v154, v157, v159, v161, v136, v122, v86, v127, 5u32, 0u64, 0u32);
				v164 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v86), splat(3u32 as u32))));
				v170 = add64(splat64(v122 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v168); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v162), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ef55a8d8517828f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 15] as u64);
				v67 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 15] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 15] as u64);
								v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f03a9444440453d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v16: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v44: R<1>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(v12, a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v40 = bsl_w(v31, orr_r(v13, shlv64(v35, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v32 {
						v44 = bsl_r(v31, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v31, v44, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
			v18 = (l64(a0)[first(&v1) & 15] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 15] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				if626ab54d3b8adf9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v48 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			} else {
				i435f884455d8a5e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v52 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			}
		}
		v55 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f2a2c461f4c00d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f46f7033dbabca5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f4765e1ff653638(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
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
				v17 = i1f51b19b14c5d9d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, a1, v16);
				v19 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v15, v17);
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
	v23 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f5059968fd4046b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f6867cd9f7c1b2e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i6f86c6bd36572194(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f75daeba93d5536(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v224: R<1>;
	let mut v236: u64;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v229: R<1>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: u32;
	let mut v258: bool;
	let mut v261: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v279: R<1>;
	let mut v281: u32;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v307: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u32;
	let mut v319: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v349: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v331: R<1>;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v360: u32;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v351: R<1>;
	let mut v877: bool;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v334: u32;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v376: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v879: R<1>;
	let mut v1031: bool;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: bool;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1033: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v435: bool;
	let mut v899: u32;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v922: R<1>;
	let mut v926: R<1>;
	let mut v927: u32;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v934: R<1>;
	let mut v935: R<2>;
	let mut v1043: u32;
	let mut v1044: u32;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: bool;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v938: R<1>;
	let mut v942: R<1>;
	let mut v940: R<1>;
	let mut v936: bool;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1049: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v444: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v909: u32;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<2>;
	let mut v1015: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<2>;
	let mut v1093: R<2>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v466: bool;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v948: bool;
	let mut v1018: u32;
	let mut v1079: R<1>;
	let mut v1061: u32;
	let mut v1062: R<1>;
	let mut v1063: u32;
	let mut v1068: R<1>;
	let mut v1069: u32;
	let mut v1071: u64;
	let mut v1075: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v919: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v1102: bool;
	let mut v1247: u64;
	let mut v1248: u64;
	let mut v428: R<1>;
	let mut v480: u32;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v489: u32;
	let mut v494: u32;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v500: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1104: R<1>;
	let mut v509: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v966: R<1>;
	let mut v962: u32;
	let mut v964: R<1>;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v1105: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v605: R<1>;
	let mut v606: u64;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1127: u32;
	let mut v1128: bool;
	let mut v1130: R<1>;
	let mut v1133: R<1>;
	let mut v1145: R<1>;
	let mut v1149: R<1>;
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v971: u32;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: bool;
	let mut v1163: R<1>;
	let mut v1167: R<1>;
	let mut v1165: R<1>;
	let mut v1161: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v531: bool;
	let mut v595: R<1>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v1142: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<2>;
	let mut v1238: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v622: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v996: R<1>;
	let mut v997: R<2>;
	let mut v1175: bool;
	let mut v1241: u32;
	let mut v591: R<1>;
	let mut v549: u32;
	let mut v550: u64;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v1001: u32;
	let mut v1003: R<1>;
	let mut v1004: u32;
	let mut v1007: R<2>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: bool;
	let mut v559: u32;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v562: R<1>;
	let mut v631: bool;
	let mut v1011: R<1>;
	let mut v1183: u32;
	let mut v1184: u32;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v1191: u32;
	let mut v1192: bool;
	let mut v1193: R<1>;
	let mut v1196: R<1>;
	let mut v568: bool;
	let mut v650: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v633: R<1>;
	let mut v636: u32;
	let mut v641: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v659: R<1>;
	let mut v671: bool;
	let mut v1204: u32;
	let mut v1205: R<1>;
	let mut v1206: u32;
	let mut v1211: R<1>;
	let mut v1212: u32;
	let mut v1214: u64;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<2>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v1230: R<1>;
	let mut v1231: bool;
	let mut v683: u32;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: u32;
	let mut v692: u32;
	let mut v697: u32;
	let mut v698: R<1>;
	let mut v699: u32;
	let mut v703: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v1234: R<1>;
	let mut v713: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u32;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v736: bool;
	let mut v854: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v850: R<1>;
	let mut v749: u32;
	let mut v750: u32;
	let mut v751: R<1>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v755: R<1>;
	let mut v760: u32;
	let mut v761: u64;
	let mut v763: u32;
	let mut v764: bool;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v773: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v799: R<1>;
	let mut v801: R<2>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v837: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v822: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v846: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b25: {
									v212 = (words1(v192)[first(&v208) & 15] as u32);
									v213 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = i324c78c9366d7dff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										if v217 {
											v221 = bsl_r(v208, add_r(v193, splat(1u32 as u32)), v193);
											v224 = v221;
											break 'b25;
										} else {
											v224 = v193;
											break 'b25;
										}
									} else {
										v224 = v193;
										break 'b25;
									}
								}
								v225 = bic_r(v208, v149);
								v226 = any(&v225);
								if v226 {
									v229 = bsl_r(v225, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v225, v229, v224);
									continue 'l13;
								} else {
									v196 = v224;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b26: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v236 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 15] as u64);
							v237 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v236);
							v239 = bsl_r(v203, splat(if ((!v237)) { u32::MAX } else { 0 }), v201);
							v242 = v239;
							break 'b26;
						} else {
							v242 = v201;
							break 'b26;
						}
					}
					v243 = v242;
					v244 = and_r(v150, v243);
					v245 = orr_r(v149, v244);
					v246 = bic_r(v150, v245);
					v247 = any(&v246);
					if v247 {
						'b33: {
							v249 = (((v178 as u64)) as *const u32).read_unaligned();
							v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v249);
							v252 = (((v250.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v253 = (v252 != 0u32);
							if v253 {
								v257 = (((v250.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v258 = (v257 == 0u32);
								v261 = v258;
								break 'b33;
							} else {
								v261 = v253;
								break 'b33;
							}
						}
						'b38: {
							v262 = splat(if v261 { u32::MAX } else { 0 });
							v263 = and_r(v246, v262);
							v264 = any(&v263);
							if v264 {
								'b40: {
									if v264 {
										(v272, v273, v274, v275, v276, v277) = (v263, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l39: loop {
											'b49: {
												v279 = add_r(splat(v174.wrapping_mul(8u32) as u32), v273);
												v281 = (((base_on(&v272, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v284 = add_r(add_r(splat(v281 as u32), mul_r(splat(128u32 as u32), v279)), splat(8u32 as u32));
												v287 = ld_u32(base_on(&v272, 0u64.wrapping_add((v165 as u64))), ix_on(v272, v284), 1);
												v289 = bsl_r(v272, cne_r(v287, splat(0u32 as u32)), v274);
												v290 = (words1(v289)[first(&v272) & 15] != 0);
												if ((!v290)) {
													(v300, v301, v302) = (v275, v276, v277);
													break 'b49;
												} else {
													v307 = any(&v272);
													if v307 {
														v309 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v275);
														v310 = add_r(splat(5u32 as u32), v273);
														v314 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v272, v310), 4);
														v315 = (words1(v314)[first(&v272) & 15] as u32);
														v316 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v272, v87, v315);
														v318 = (((v316.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v319 = (v318 == 810440018u32);
														v320 = bsl_r(v272, splat(if v319 { u32::MAX } else { 0 }), v276);
														v321 = v319;
														if v321 {
															v325 = (((v316.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v327 = bsl_r(v272, add_r(v277, splat(v325 as u32)), v277);
															(v300, v301, v302) = (v309, v320, v327);
															break 'b49;
														} else {
															(v300, v301, v302) = (v309, v320, v277);
															break 'b49;
														}
													} else {
														(v300, v301, v302) = (v275, v276, v277);
														break 'b49;
													}
												}
											}
											v303 = bic_r(v272, v245);
											v304 = any(&v303);
											if v304 {
												v331 = bsl_r(v303, add_r(v273, splat(1u32 as u32)), v273);
												if v304 {
													v334 = (words1(v331)[first(&v303) & 15] as u32);
													if ((v334 < 8u32)) {
														(v272, v273, v274, v275, v276, v277) = (v303, v331, v289, v300, v301, v302);
														continue 'l39;
													} else {
														(v293, v294) = (v302, v300);
														break 'b40;
													}
												} else {
													(v293, v294) = (v302, v300);
													break 'b40;
												}
											} else {
												(v293, v294) = (v302, v300);
												break 'b40;
											}
										}
									} else {
										(v293, v294) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b40;
									}
								}
								v295 = bic_r(v263, v245);
								v296 = any(&v295);
								if v296 {
									(v342, v343, v344, v345, v346, v347, v348) = (v295, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v293);
									'l52: loop {
										'b68: {
											v349 = any(&v342);
											if v349 {
												v358 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v359 = bsl_r(v342, splat(v358 as u32), v344);
												v360 = v358;
												v362 = clt_r(v343, splat(v360 as u32));
												v363 = and_r(v342, v362);
												v364 = any(&v363);
												if v364 {
													'b83: {
														v367 = mul_r(splat(8u32 as u32), v343);
														v370 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v367, splat(4u32 as u32))));
														v373 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v363, v370), 1);
														v374 = bsl_r(v363, v373, v345);
														v375 = (words1(v374)[first(&v363) & 15] as u32);
														v376 = (v375 != 4294967295u32);
														if v376 {
															v381 = bsl_r(v363, splat(if ((v375.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v376 { u32::MAX } else { 0 }));
															v384 = v381;
															break 'b83;
														} else {
															v384 = splat(if v376 { u32::MAX } else { 0 });
															break 'b83;
														}
													}
													'b104: {
														v385 = v384;
														v386 = and_r(v363, v385);
														v387 = any(&v386);
														if v387 {
															v390 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v396 = (((v165.wrapping_add(((v390.wrapping_add(128u32.wrapping_mul(v375)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v397 = (v396 != 0u32);
															v398 = bsl_r(v386, splat(if v397 { u32::MAX } else { 0 }), v346);
															v399 = v397;
															v400 = bsl_r(v386, splat(if v399 { u32::MAX } else { 0 }), v384);
															(v403, v404) = (v400, v398);
															break 'b104;
														} else {
															(v403, v404) = (v384, v346);
															break 'b104;
														}
													}
													'b131: {
														v405 = v403;
														v406 = and_r(v363, v405);
														v407 = any(&v406);
														if v407 {
															v411 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v367, splat(2u32 as u32))));
															v414 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v406, v411), 1);
															v415 = bsl_r(v406, v414, v347);
															v416 = (words1(v415)[first(&v406) & 15] as u32);
															v417 = i9a99b78449729554(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v406, v87, v416);
															v419 = bsl_r(v406, add_r(v348, splat(v417 as u32)), v348);
															(v422, v423) = (v415, v419);
															break 'b131;
														} else {
															(v422, v423) = (v347, v348);
															break 'b131;
														}
													}
													v424 = bic_r(v363, v245);
													v425 = any(&v424);
													if v425 {
														v428 = bsl_r(v424, add_r(v343, splat(1u32 as u32)), v343);
														(v342, v343, v344, v345, v346, v347, v348) = (v424, v428, v359, v374, v404, v422, v423);
														continue 'l52;
													} else {
														v351 = v423;
														break 'b68;
													}
												} else {
													v351 = v348;
													break 'b68;
												}
											} else {
												v351 = v348;
												break 'b68;
											}
										}
										v352 = bic_r(v295, v245);
										v353 = v294;
										v354 = and_r(v352, v353);
										v355 = any(&v354);
										if v355 {
											(v433, v434) = (v354, splat(16u32 as u32));
											'l84: loop {
												'b107: {
													v435 = any(&v433);
													if v435 {
														v448 = clt_r(v434, mul_r(splat(2u32 as u32), v351));
														v449 = and_r(v433, v448);
														v450 = any(&v449);
														if v450 {
															v454 = bsl_r(v449, mul_r(v434, splat(2u32 as u32)), v434);
															v455 = bic_r(v449, v245);
															(v433, v434) = (v455, v454);
															continue 'l84;
														} else {
															break 'b107;
														}
													} else {
														break 'b107;
													}
												}
												v437 = bic_r(v354, v245);
												v439 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v434));
												v440 = (words1(v439)[first(&v437) & 15] as u32);
												v442 = v440.wrapping_add(4u32).wrapping_add(160u32);
												v444 = (((base_on(&v437, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v458, v459, v460, v461, v462, v463, v464, v465) = (v437, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v442 as u32));
												'l120: loop {
													'b147: {
														v466 = any(&v458);
														if v466 {
															v474 = clt_r(v459, splat(v444 as u32));
															v475 = and_r(v458, v474);
															v476 = any(&v475);
															if v476 {
																v480 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v482 = add_r(splat(v480 as u32), mul_r(splat(4u32 as u32), v459));
																v485 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v475, v482), 1);
																v486 = bsl_r(v475, v485, v460);
																v487 = (words1(v486)[first(&v475) & 15] as u32);
																v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v494 = (((v156.wrapping_add(((v489.wrapping_add(4u32.wrapping_mul(v487)) as u64))) as u64)) as *const u32).read_unaligned();
																v495 = bsl_r(v475, splat(v494 as u32), v461);
																v496 = v494;
																v500 = (((v156.wrapping_add(((v496.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v503, v504, v505, v506, v507, v508) = (v475, splat(1u32 as u32), v462, v463, v464, v465);
																'l152: loop {
																	'b171: {
																		v509 = any(&v503);
																		if v509 {
																			v519 = clt_r(v504, splat(v500 as u32));
																			v520 = and_r(v503, v519);
																			v521 = any(&v520);
																			if v521 {
																				'b191: {
																					v524 = (words1(v459)[first(&v520) & 15] as u32);
																					v525 = (words1(v504)[first(&v520) & 15] as u32);
																					v526 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																					if ((v526 == 0u32)) {
																						(v536, v537, v538, v539) = (v505, v506, v507, v508);
																						break 'b191;
																					} else {
																						v531 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																						if ((!v531)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b191;
																						} else {
																							if v521 {
																								'b221: {
																									v549 = (((v101.wrapping_add((((5u32.wrapping_add(((v526.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v550 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v87, v549);
																									v552 = (((v550.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v553 = (v552 == 810440018u32);
																									v554 = bsl_r(v520, splat(if v553 { u32::MAX } else { 0 }), v505);
																									v555 = v553;
																									if v555 {
																										v559 = (((v550.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v560 = bsl_r(v520, splat(v559 as u32), v506);
																										v564 = v560;
																										break 'b221;
																									} else {
																										v562 = bsl_r(v520, splat(0u32 as u32), v506);
																										v564 = v562;
																										break 'b221;
																									}
																								}
																								(v566, v567) = (v520, splat(16u32 as u32));
																								'l226: loop {
																									'b240: {
																										v568 = any(&v566);
																										if v568 {
																											v580 = clt_r(v567, mul_r(splat(2u32 as u32), v564));
																											v581 = and_r(v566, v580);
																											v582 = any(&v581);
																											if v582 {
																												v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																												v587 = bic_r(v581, v245);
																												(v566, v567) = (v587, v586);
																												continue 'l226;
																											} else {
																												break 'b240;
																											}
																										} else {
																											break 'b240;
																										}
																									}
																									v570 = bic_r(v520, v245);
																									v572 = bsl_r(v570, add_r(v507, splat(1u32 as u32)), v507);
																									v576 = bsl_r(v570, add_r(v508, mul_r(splat(4u32 as u32), add_r(v567, v564))), v508);
																									(v536, v537, v538, v539) = (v554, v564, v572, v576);
																									break 'b191;
																								}
																							} else {
																								(v536, v537, v538, v539) = (v505, v506, v507, v508);
																								break 'b191;
																							}
																						}
																					}
																				}
																				v540 = bic_r(v520, v245);
																				v541 = any(&v540);
																				if v541 {
																					v591 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
																					(v503, v504, v505, v506, v507, v508) = (v540, v591, v536, v537, v538, v539);
																					continue 'l152;
																				} else {
																					(v511, v512, v513, v514) = (v536, v537, v538, v539);
																					break 'b171;
																				}
																			} else {
																				(v511, v512, v513, v514) = (v505, v506, v507, v508);
																				break 'b171;
																			}
																		} else {
																			(v511, v512, v513, v514) = (v505, v506, v507, v508);
																			break 'b171;
																		}
																	}
																	v515 = bic_r(v475, v245);
																	v516 = any(&v515);
																	if v516 {
																		v595 = bsl_r(v515, add_r(v459, splat(1u32 as u32)), v459);
																		(v458, v459, v460, v461, v462, v463, v464, v465) = (v515, v595, v486, v495, v511, v512, v513, v514);
																		continue 'l120;
																	} else {
																		(v468, v469) = (v513, v514);
																		break 'b147;
																	}
																}
															} else {
																(v468, v469) = (v464, v465);
																break 'b147;
															}
														} else {
															(v468, v469) = (v464, v465);
															break 'b147;
														}
													}
													v470 = bic_r(v437, v245);
													v471 = any(&v470);
													if v471 {
														'b172: {
															v599 = cgt_r(v468, splat(8u32 as u32));
															v600 = and_r(v470, v599);
															v601 = any(&v600);
															if v601 {
																{ let a = [(v250.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v606 = v112.wrapping_add(360u64);
																(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v609 = orr_r(v245, v600);
																v612 = v609;
																break 'b172;
															} else {
																v612 = v245;
																break 'b172;
															}
														}
														v613 = bic_r(v470, v612);
														v614 = any(&v613);
														if v614 {
															v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 1])))[first(&v613) & 15] as u64);
															v618 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
															if ((!v618)) {
																v622 = orr_r(v612, v613);
																v268 = v622;
																break 'b38;
															} else {
																if v614 {
																	v625 = (((v181 as u64)) as *const u32).read_unaligned();
																	v626 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
																	(v629, v630) = (v613, splat(0u32 as u32));
																	'l216: loop {
																		'b229: {
																			v631 = any(&v629);
																			if v631 {
																				v644 = clt_r(v630, v434);
																				v645 = and_r(v629, v644);
																				v646 = any(&v645);
																				if v646 {
																					v650 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v630));
																					{ let i = words1(v650); stj_u32(v645, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v654 = bic_r(v645, v612);
																					v655 = any(&v654);
																					if v655 {
																						v659 = bsl_r(v654, add_r(v630, splat(1u32 as u32)), v630);
																						(v629, v630) = (v654, v659);
																						continue 'l216;
																					} else {
																						break 'b229;
																					}
																				} else {
																					break 'b229;
																				}
																			} else {
																				break 'b229;
																			}
																		}
																		v633 = bic_r(v613, v612);
																		if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v633)] as u32)); }
																		v636 = (words1(v439)[first(&v633) & 15] as u32);
																		if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words1(v468)[last(&v633)] as u32)); }
																		v641 = v636.wrapping_add(4u32).wrapping_add(160u32);
																		(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v633, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v641 as u32));
																		'l235: loop {
																			'b246: {
																				v671 = any(&v662);
																				if v671 {
																					v677 = clt_r(v663, splat(v444 as u32));
																					v678 = and_r(v662, v677);
																					v679 = any(&v678);
																					if v679 {
																						v683 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v663));
																						v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v678, v685), 1);
																						v689 = bsl_r(v678, v688, v664);
																						v690 = (words1(v689)[first(&v678) & 15] as u32);
																						v692 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v697 = (((v156.wrapping_add(((v692.wrapping_add(4u32.wrapping_mul(v690)) as u64))) as u64)) as *const u32).read_unaligned();
																						v698 = bsl_r(v678, splat(v697 as u32), v665);
																						v699 = v697;
																						v703 = (((v156.wrapping_add(((v699.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v706, v707, v708, v709, v710, v711, v712) = (v678, splat(1u32 as u32), v666, v667, v668, v669, v670);
																						'l249: loop {
																							'b256: {
																								v713 = any(&v706);
																								if v713 {
																									v724 = clt_r(v707, splat(v703 as u32));
																									v725 = and_r(v706, v724);
																									v726 = any(&v725);
																									if v726 {
																										'b261: {
																											v729 = (words1(v663)[first(&v725) & 15] as u32);
																											v730 = (words1(v707)[first(&v725) & 15] as u32);
																											v731 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																											if ((v731 == 0u32)) {
																												(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																												break 'b261;
																											} else {
																												v736 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																												if ((!v736)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b261;
																												} else {
																													if v726 {
																														'b270: {
																															v749 = v731.wrapping_sub(1u32);
																															v750 = (v749 & 255u32);
																															v751 = bsl_r(v725, v439, v708);
																															v752 = (words1(v751)[first(&v725) & 15] as u32);
																															v753 = v752.wrapping_add(4u32);
																															v755 = add_r(splat(v753 as u32), mul_r(splat(20u32 as u32), v709));
																															v760 = (((v101.wrapping_add((((5u32.wrapping_add(v750) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v761 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v87, v760);
																															v763 = (((v761.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v764 = (v763 == 810440018u32);
																															v765 = bsl_r(v725, splat(if v764 { u32::MAX } else { 0 }), v710);
																															v766 = v764;
																															if v766 {
																																v770 = (((v761.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v771 = bsl_r(v725, splat(v770 as u32), v711);
																																v775 = v771;
																																break 'b270;
																															} else {
																																v773 = bsl_r(v725, splat(0u32 as u32), v711);
																																v775 = v773;
																																break 'b270;
																															}
																														}
																														(v777, v778) = (v725, splat(16u32 as u32));
																														'l271: loop {
																															'b276: {
																																v779 = any(&v777);
																																if v779 {
																																	v808 = clt_r(v778, mul_r(splat(2u32 as u32), v775));
																																	v809 = and_r(v777, v808);
																																	v810 = any(&v809);
																																	if v810 {
																																		v814 = bsl_r(v809, mul_r(v778, splat(2u32 as u32)), v778);
																																		v815 = bic_r(v809, v612);
																																		(v777, v778) = (v815, v814);
																																		continue 'l271;
																																	} else {
																																		break 'b276;
																																	}
																																} else {
																																	break 'b276;
																																}
																															}
																															v781 = bic_r(v725, v612);
																															v782 = add_r(v755, splat(0u32 as u32));
																															{ let i = words1(v782); stj_u32(v781, splat(v750 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v755, splat(4u32 as u32));
																															v788 = add64(splat64(v626 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v786); stj_u32(v781, splat(v749.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v791 = add_r(v755, splat(8u32 as u32));
																															{ let i = words1(v791); stj_u32(v781, v778, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v795 = add_r(v755, splat(12u32 as u32));
																															{ let i = words1(v795); stj_u32(v781, v712, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v799 = add_r(v755, splat(16u32 as u32));
																															v801 = add64(splat64(v626 as u64), cat_w(v799, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v799); stj_u32(v781, add_r(v712, mul_r(splat(4u32 as u32), v778)), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v818, v819) = (v781, splat(0u32 as u32));
																															'l277: loop {
																																'b282: {
																																	v820 = any(&v818);
																																	if v820 {
																																		v831 = clt_r(v819, v778);
																																		v832 = and_r(v818, v831);
																																		v833 = any(&v832);
																																		if v833 {
																																			v837 = add_r(v712, mul_r(splat(4u32 as u32), v819));
																																			{ let i = words1(v837); stj_u32(v832, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v841 = bic_r(v832, v612);
																																			v842 = any(&v841);
																																			if v842 {
																																				v846 = bsl_r(v841, add_r(v819, splat(1u32 as u32)), v819);
																																				(v818, v819) = (v841, v846);
																																				continue 'l277;
																																			} else {
																																				break 'b282;
																																			}
																																		} else {
																																			break 'b282;
																																		}
																																	} else {
																																		break 'b282;
																																	}
																																}
																																v822 = bic_r(v781, v612);
																																v826 = bsl_r(v822, add_r(v712, mul_r(splat(4u32 as u32), add_r(v778, v775))), v712);
																																v828 = bsl_r(v822, add_r(v709, splat(1u32 as u32)), v709);
																																(v741, v742, v743, v744, v745) = (v751, v828, v765, v775, v826);
																																break 'b261;
																															}
																														}
																													} else {
																														(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																														break 'b261;
																													}
																												}
																											}
																										}
																										v746 = bic_r(v725, v612);
																										v747 = any(&v746);
																										if v747 {
																											v850 = bsl_r(v746, add_r(v707, splat(1u32 as u32)), v707);
																											(v706, v707, v708, v709, v710, v711, v712) = (v746, v850, v741, v742, v743, v744, v745);
																											continue 'l249;
																										} else {
																											(v715, v716, v717, v718, v719) = (v741, v742, v743, v744, v745);
																											break 'b256;
																										}
																									} else {
																										(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																										break 'b256;
																									}
																								} else {
																									(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																									break 'b256;
																								}
																							}
																							v720 = bic_r(v678, v612);
																							v721 = any(&v720);
																							if v721 {
																								v854 = bsl_r(v720, add_r(v663, splat(1u32 as u32)), v663);
																								(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v720, v854, v689, v698, v715, v716, v717, v718, v719);
																								continue 'l235;
																							} else {
																								break 'b246;
																							}
																						}
																					} else {
																						break 'b246;
																					}
																				} else {
																					break 'b246;
																				}
																			}
																			v673 = bic_r(v633, v612);
																			v674 = any(&v673);
																			if v674 {
																				(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v673)] as u32));
																				v268 = v612;
																				break 'b38;
																			} else {
																				v268 = v612;
																				break 'b38;
																			}
																		}
																	}
																} else {
																	v268 = v612;
																	break 'b38;
																}
															}
														} else {
															v268 = v612;
															break 'b38;
														}
													} else {
														v268 = v245;
														break 'b38;
													}
												}
											}
										} else {
											v268 = v245;
											break 'b38;
										}
									}
								} else {
									v268 = v245;
									break 'b38;
								}
							} else {
								v268 = v245;
								break 'b38;
							}
						}
						v269 = bic_r(v246, v268);
						v270 = any(&v269);
						if v270 {
							'b54: {
								if v270 {
									(v863, v864, v865, v866) = (v269, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
									'l53: loop {
										(v874, v875, v876) = (v863, splat(0u32 as u32), splat(0u32 as u32));
										'l61: loop {
											'b80: {
												v877 = any(&v874);
												if v877 {
													v889 = clt_r(v875, splat(v176 as u32));
													v890 = and_r(v874, v889);
													v891 = any(&v890);
													if v891 {
														'b96: {
															v894 = (words1(v875)[first(&v890) & 15] as u32);
															v895 = i9997e58cecc32309(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v87, v156, v159, v162, v165, v177, v168, v171, v894, v172, v174);
															v896 = (v895 != 4294967295u32);
															if v896 {
																v899 = i8cfe84cd320ae188(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v156, v165, v168, v894, v172);
																v901 = bsl_r(v890, ceq_r(splat(v899 as u32), v864), splat(if v896 { u32::MAX } else { 0 }));
																v904 = v901;
																break 'b96;
															} else {
																v904 = splat(if v896 { u32::MAX } else { 0 });
																break 'b96;
															}
														}
														'b121: {
															v905 = v904;
															v906 = and_r(v890, v905);
															v907 = any(&v906);
															if v907 {
																v909 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v906, v171, v895);
																v911 = bsl_r(v906, add_r(v876, splat(v909 as u32)), v876);
																v914 = v911;
																break 'b121;
															} else {
																v914 = v876;
																break 'b121;
															}
														}
														v915 = bic_r(v890, v268);
														v916 = any(&v915);
														if v916 {
															v919 = bsl_r(v915, add_r(v875, splat(1u32 as u32)), v875);
															(v874, v875, v876) = (v915, v919, v914);
															continue 'l61;
														} else {
															v879 = v914;
															break 'b80;
														}
													} else {
														v879 = v876;
														break 'b80;
													}
												} else {
													v879 = v876;
													break 'b80;
												}
											}
											'b99: {
												v880 = bic_r(v863, v268);
												v882 = ceq_r(v879, splat(0u32 as u32));
												v883 = and_r(v880, v882);
												v884 = bic_r(v880, v883);
												v885 = bic_r(v884, v268);
												v886 = any(&v885);
												if v886 {
													'b110: {
														v922 = add_r(splat(5u32 as u32), v864);
														v926 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v885, v922), 4);
														v927 = (words1(v926)[first(&v885) & 15] as u32);
														v928 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v87, v927);
														v929 = (words1(v879)[first(&v885) & 15] as u32);
														v930 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v928, v929);
														if ((v930 == 4294967295u32)) {
															v938 = bsl_r(v885, splat(268435455u32 as u32), v865);
															v942 = v938;
															break 'b110;
														} else {
															v940 = bsl_r(v885, splat(v930 as u32), v865);
															v942 = v940;
															break 'b110;
														}
													}
													(v944, v945, v946, v947) = (v885, splat(0u32 as u32), v942, v866);
													'l122: loop {
														v948 = any(&v944);
														if v948 {
															v951 = clt_r(v945, splat(v176 as u32));
															v952 = and_r(v944, v951);
															v953 = any(&v952);
															if v953 {
																'b164: {
																	v956 = (words1(v945)[first(&v952) & 15] as u32);
																	v957 = i9997e58cecc32309(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v87, v156, v159, v162, v165, v177, v168, v171, v956, v172, v174);
																	v958 = (v957 == 4294967295u32);
																	if v958 {
																		v966 = splat(if v958 { u32::MAX } else { 0 });
																		break 'b164;
																	} else {
																		v962 = i8cfe84cd320ae188(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v156, v165, v168, v956, v172);
																		v964 = bsl_r(v952, cne_r(splat(v962 as u32), v864), splat(if v958 { u32::MAX } else { 0 }));
																		v966 = v964;
																		break 'b164;
																	}
																}
																'b185: {
																	v967 = v966;
																	v968 = bic_r(v952, v967);
																	v969 = any(&v968);
																	if v969 {
																		v971 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v171, v957);
																		v973 = bsl_r(v968, splat(if ((v971 == 0u32)) { u32::MAX } else { 0 }), v966);
																		v976 = v973;
																		break 'b185;
																	} else {
																		v976 = v966;
																		break 'b185;
																	}
																}
																'b209: {
																	v977 = v976;
																	v978 = and_r(v952, v977);
																	v979 = bic_r(v952, v978);
																	v980 = bic_r(v979, v268);
																	v981 = any(&v980);
																	if v981 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v957).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v946)[last(&v980)] as u32));
																		v991 = cne_r(v946, splat(268435455u32 as u32));
																		v992 = and_r(v980, v991);
																		v993 = any(&v992);
																		if v993 {
																			v1001 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
																			v1003 = bsl_r(v992, add_r(v946, splat(v1001 as u32)), v946);
																			v1004 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
																			v1007 = bsl_w(v992, add64(v947, splat64(((v1004 as u64)) as u64)), v947);
																			(v996, v997) = (v1003, v1007);
																			break 'b209;
																		} else {
																			(v996, v997) = (v946, v947);
																			break 'b209;
																		}
																	} else {
																		(v996, v997) = (v946, v947);
																		break 'b209;
																	}
																}
																v998 = bic_r(v952, v268);
																v999 = any(&v998);
																if v999 {
																	v1011 = bsl_r(v998, add_r(v945, splat(1u32 as u32)), v945);
																	(v944, v945, v946, v947) = (v998, v1011, v996, v997);
																	continue 'l122;
																} else {
																	(v934, v935) = (v942, v997);
																	break 'b99;
																}
															} else {
																(v934, v935) = (v942, v947);
																break 'b99;
															}
														} else {
															(v934, v935) = (v942, v947);
															break 'b99;
														}
													}
												} else {
													(v934, v935) = (v865, v866);
													break 'b99;
												}
											}
											v936 = any(&v880);
											if v936 {
												v1015 = bsl_r(v880, add_r(v864, splat(1u32 as u32)), v864);
												if v936 {
													v1018 = (words1(v1015)[first(&v880) & 15] as u32);
													if ((v1018 < 8u32)) {
														(v863, v864, v865, v866) = (v880, v1015, v934, v935);
														continue 'l53;
													} else {
														v868 = v935;
														break 'b54;
													}
												} else {
													v868 = v935;
													break 'b54;
												}
											} else {
												v868 = v935;
												break 'b54;
											}
										}
									}
								} else {
									v868 = splat64(0u64 as u64);
									break 'b54;
								}
							}
							v869 = bic_r(v269, v268);
							v870 = any(&v869);
							if v870 {
								(v1026, v1027, v1028, v1029, v1030) = (v869, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l71: loop {
									'b91: {
										v1031 = any(&v1026);
										if v1031 {
											v1038 = clt_r(v1027, splat(v176 as u32));
											v1039 = and_r(v1026, v1038);
											v1040 = any(&v1039);
											if v1040 {
												'b113: {
													v1043 = (words1(v1027)[first(&v1039) & 15] as u32);
													v1044 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172, v174);
													if ((v1044 == 4294967295u32)) {
														(v1054, v1055, v1056) = (v1028, v1029, v1030);
														break 'b113;
													} else {
														v1049 = i324c78c9366d7dff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172);
														if ((!v1049)) {
															(v1054, v1055, v1056) = (v1028, v1029, v1030);
															break 'b113;
														} else {
															if v1040 {
																v1061 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1062 = bsl_r(v1039, splat(v1061 as u32), v1028);
																v1063 = v1061;
																v1068 = bsl_r(v1039, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1063 as u32), v1027), splat(3u32 as u32)))), v1029);
																v1069 = (words1(v1068)[first(&v1039) & 15] as u32);
																v1071 = v168.wrapping_add(((v1069 as u64)));
																(((v1071 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1030))[last(&v1039)] as u32));
																v1075 = bsl_r(v1039, add_r(v1030, splat(1u32 as u32)), v1030);
																(v1054, v1055, v1056) = (v1062, v1068, v1075);
																break 'b113;
															} else {
																(v1054, v1055, v1056) = (v1028, v1029, v1030);
																break 'b113;
															}
														}
													}
												}
												v1057 = bic_r(v1039, v268);
												v1058 = any(&v1057);
												if v1058 {
													v1079 = bsl_r(v1057, add_r(v1027, splat(1u32 as u32)), v1027);
													(v1026, v1027, v1028, v1029, v1030) = (v1057, v1079, v1054, v1055, v1056);
													continue 'l71;
												} else {
													v1033 = v1056;
													break 'b91;
												}
											} else {
												v1033 = v1030;
												break 'b91;
											}
										} else {
											v1033 = v1030;
											break 'b91;
										}
									}
									v1034 = bic_r(v869, v268);
									v1035 = any(&v1034);
									if v1035 {
										'b130: {
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1033)[last(&v1034)] as u32));
											if v1035 {
												(v1086, v1087, v1088, v1089, v1090, v1091) = (v1034, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v868);
												'l129: loop {
													(v1099, v1100, v1101) = (v1086, splat(0u32 as u32), splat(0u32 as u32));
													'l140: loop {
														'b159: {
															v1102 = any(&v1099);
															if v1102 {
																v1114 = clt_r(v1100, splat(v176 as u32));
																v1115 = and_r(v1099, v1114);
																v1116 = any(&v1115);
																if v1116 {
																	'b175: {
																		v1119 = (words1(v1100)[first(&v1115) & 15] as u32);
																		v1120 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1115, v156, v165, v168, v1119, v172, v174);
																		v1121 = ceq_r(splat(v1120 as u32), v1087);
																		v1122 = v1121;
																		v1123 = and_r(v1115, v1122);
																		v1124 = any(&v1123);
																		if v1124 {
																			v1127 = (words1(v1100)[first(&v1123) & 15] as u32);
																			v1128 = i324c78c9366d7dff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v156, v165, v168, v1127, v172);
																			v1130 = bsl_r(v1123, splat(if ((!v1128)) { u32::MAX } else { 0 }), v1121);
																			v1133 = v1130;
																			break 'b175;
																		} else {
																			v1133 = v1121;
																			break 'b175;
																		}
																	}
																	v1134 = v1133;
																	v1135 = and_r(v1115, v1134);
																	v1137 = bsl_r(v1135, add_r(v1101, splat(1u32 as u32)), v1101);
																	v1138 = bic_r(v1115, v268);
																	v1139 = any(&v1138);
																	if v1139 {
																		v1142 = bsl_r(v1138, add_r(v1100, splat(1u32 as u32)), v1100);
																		(v1099, v1100, v1101) = (v1138, v1142, v1137);
																		continue 'l140;
																	} else {
																		v1104 = v1137;
																		break 'b159;
																	}
																} else {
																	v1104 = v1101;
																	break 'b159;
																}
															} else {
																v1104 = v1101;
																break 'b159;
															}
														}
														'b178: {
															v1105 = bic_r(v1086, v268);
															v1107 = ceq_r(v1104, splat(0u32 as u32));
															v1108 = and_r(v1105, v1107);
															v1109 = bic_r(v1105, v1108);
															v1110 = bic_r(v1109, v268);
															v1111 = any(&v1110);
															if v1111 {
																'b188: {
																	v1145 = add_r(splat(5u32 as u32), v1087);
																	v1149 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1110, v1145), 4);
																	v1150 = (words1(v1149)[first(&v1110) & 15] as u32);
																	v1151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v87, v1150);
																	v1152 = (words1(v1104)[first(&v1110) & 15] as u32);
																	v1153 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v1151, v1152);
																	if ((v1153 == 4294967295u32)) {
																		v1163 = bsl_r(v1110, splat(268435455u32 as u32), v1088);
																		v1167 = v1163;
																		break 'b188;
																	} else {
																		v1165 = bsl_r(v1110, splat(v1153 as u32), v1088);
																		v1167 = v1165;
																		break 'b188;
																	}
																}
																(v1169, v1170, v1171, v1172, v1173, v1174) = (v1110, splat(0u32 as u32), v1089, v1090, v1167, v1091);
																'l198: loop {
																	v1175 = any(&v1169);
																	if v1175 {
																		v1178 = clt_r(v1170, splat(v176 as u32));
																		v1179 = and_r(v1169, v1178);
																		v1180 = any(&v1179);
																		if v1180 {
																			'b230: {
																				v1183 = (words1(v1170)[first(&v1179) & 15] as u32);
																				v1184 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1179, v156, v165, v168, v1183, v172, v174);
																				v1185 = cne_r(splat(v1184 as u32), v1087);
																				v1186 = v1185;
																				v1187 = bic_r(v1179, v1186);
																				v1188 = any(&v1187);
																				if v1188 {
																					v1191 = (words1(v1170)[first(&v1187) & 15] as u32);
																					v1192 = i324c78c9366d7dff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1187, v156, v165, v168, v1191, v172);
																					v1193 = bsl_r(v1187, splat(if v1192 { u32::MAX } else { 0 }), v1185);
																					v1196 = v1193;
																					break 'b230;
																				} else {
																					v1196 = v1185;
																					break 'b230;
																				}
																			}
																			'b243: {
																				v1197 = v1196;
																				v1198 = and_r(v1179, v1197);
																				v1199 = bic_r(v1179, v1198);
																				v1200 = bic_r(v1199, v268);
																				v1201 = any(&v1200);
																				if v1201 {
																					v1204 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1205 = bsl_r(v1200, splat(v1204 as u32), v1171);
																					v1206 = v1204;
																					v1211 = bsl_r(v1200, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1206 as u32), v1170), splat(3u32 as u32)))), v1172);
																					v1212 = (words1(v1211)[first(&v1200) & 15] as u32);
																					v1214 = v168.wrapping_add(((v1212 as u64)));
																					(((v1214 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1173))[last(&v1200)] as u32));
																					v1218 = cne_r(v1173, splat(268435455u32 as u32));
																					v1219 = and_r(v1200, v1218);
																					v1221 = bsl_r(v1219, add_r(v1173, splat(1u32 as u32)), v1173);
																					v1223 = bsl_w(v1219, add64(v1174, splat64(1u64 as u64)), v1174);
																					(v1226, v1227, v1228, v1229) = (v1205, v1211, v1221, v1223);
																					break 'b243;
																				} else {
																					(v1226, v1227, v1228, v1229) = (v1171, v1172, v1173, v1174);
																					break 'b243;
																				}
																			}
																			v1230 = bic_r(v1179, v268);
																			v1231 = any(&v1230);
																			if v1231 {
																				v1234 = bsl_r(v1230, add_r(v1170, splat(1u32 as u32)), v1170);
																				(v1169, v1170, v1171, v1172, v1173, v1174) = (v1230, v1234, v1226, v1227, v1228, v1229);
																				continue 'l198;
																			} else {
																				(v1157, v1158, v1159, v1160) = (v1167, v1226, v1227, v1229);
																				break 'b178;
																			}
																		} else {
																			(v1157, v1158, v1159, v1160) = (v1167, v1171, v1172, v1174);
																			break 'b178;
																		}
																	} else {
																		(v1157, v1158, v1159, v1160) = (v1167, v1171, v1172, v1174);
																		break 'b178;
																	}
																}
															} else {
																(v1157, v1158, v1159, v1160) = (v1088, v1089, v1090, v1091);
																break 'b178;
															}
														}
														v1161 = any(&v1105);
														if v1161 {
															v1238 = bsl_r(v1105, add_r(v1087, splat(1u32 as u32)), v1087);
															if v1161 {
																v1241 = (words1(v1238)[first(&v1105) & 15] as u32);
																if ((v1241 < 8u32)) {
																	(v1086, v1087, v1088, v1089, v1090, v1091) = (v1105, v1238, v1157, v1158, v1159, v1160);
																	continue 'l129;
																} else {
																	v1093 = v1160;
																	break 'b130;
																}
															} else {
																v1093 = v1160;
																break 'b130;
															}
														} else {
															v1093 = v1160;
															break 'b130;
														}
													}
												}
											} else {
												v1093 = v868;
												break 'b130;
											}
										}
										v1094 = bic_r(v1034, v268);
										v1095 = any(&v1094);
										if v1095 {
											v1247 = v250.wrapping_add(344u64);
											v1248 = (((v1247 as u64)) as *const u64).read_unaligned();
											(((v1247 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1248 as u64), v1093))[last(&v1094)] as u64));
											return ;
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
		} else {
			return ;
		}
	}
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f96c89fbc56dd35(cx: Cx) {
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
	ia4c6f97d4e099895(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i603521ef1c173a53(cx: Cx) {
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
	i84143996c0e1c9ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i605b3e3946963478(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6061c1cb429bb71e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

