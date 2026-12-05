//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_open_inner`, called.
pub(super) unsafe fn iff48234bee53188f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v114 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ibafea7691f1a74e0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla((cx.fp as u64).wrapping_add(49152), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(49152), &v101, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla((cx.fp as u64).wrapping_add(20100), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
			v124 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i275aaaae5514b05e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 2])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 2]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					i39972a49a284363d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla((cx.fp as u64).wrapping_add(29440), 144);
					ibafea7691f1a74e0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(49152), &v136, 144);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(29440), &v136, 144);
					v145 = fla((cx.fp as u64).wrapping_add(20084), 144);
					v146 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
					v149 = fla((cx.fp as u64).wrapping_add(20072), 144);
					v150 = ld_u32(((cx.fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
					{ let i = words2(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
					v156 = fla((cx.fp as u64).wrapping_add(20064), 144);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
					{ let i = words2(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words2(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
										continue 'l15;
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
				}
				v177 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 2])));
				v181 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				{ let i = words2(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
				v187 = fla((cx.fp as u64).wrapping_add(20080), 144);
				v188 = ld_u32(((cx.fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
				{ let i = words2(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla((cx.fp as u64).wrapping_add(20096), 144);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
				{ let i = words2(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words2(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_passes_inner`, called.
pub(super) unsafe fn iff645bdd86f9cc60(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ibafea7691f1a74e0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = ie4fe79b120927e2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = iffc74c45637a5641(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words2(v116)[first(&v93) & 7] as u32);
			v122 = (words2(v117)[first(&v93) & 7] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			i5aad28b23251bfdc(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_find`, called.
pub(super) unsafe fn iff99ea645e63c1c8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v62: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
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
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v7, v6);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v40, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = iaf1ca6ed5f0f8fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v40, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v40, v39);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v62 = if any(&v54) { ((v38.wrapping_add(1u32) & v33)) } else { v38 };
					if v55 {
						(v38, v39, v40) = (v62, v53, v52);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ch_derived`, called.
pub(super) unsafe fn iff9ed71cd8041de9(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: bool;
	let mut v8: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v20 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v18 = i31a40b9214f30f1d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
			(v22, v23, v24, v25, v26) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = clt_r(v23, v18);
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = i4fabff0d66502a38(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v14, v23);
								v41 = v40;
								v42 = and_r(v36, v41);
								v43 = any(&v42);
								if v43 {
									v46 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v14, v23);
									v47 = fla((cx.fp as u64).wrapping_add(14592), 80);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v46);
									v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
									cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
									v51 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v47, v23, splat(2u32 as u32));
									v52 = bsl_w(v42, v51, v24);
									v54 = bsl_r(v42, eq64(v52, a1), v40);
									(v57, v58) = (v54, v52);
									break 'b12;
								} else {
									(v57, v58) = (v40, v24);
									break 'b12;
								}
							}
							v59 = v57;
							v60 = and_r(v36, v59);
							v61 = bsl_r(v60, splat(if true { u32::MAX } else { 0 }), v25);
							v62 = orr_r(v26, v60);
							v63 = bic_r(v36, v62);
							v64 = any(&v63);
							if v64 {
								v67 = bsl_r(v63, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v63, v67, v58, v61, v62);
								continue 'l4;
							} else {
								(v29, v30) = (v62, v61);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v2, v29);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
				v20 = v32;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `house_adds`, called.
pub(super) unsafe fn iffa5ac8a0724b5fb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v49: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v119: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v106: R<2>;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v148: bool;
	let mut v102: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v202: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v196: R<2>;
	let mut v227: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v192: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v247: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(v24, a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v25, v26);
					'l7: loop {
						'b16: {
							v49 = any(&v44);
							if v49 {
								v63 = clt_r(v45, splat(4u32 as u32));
								v64 = and_r(v44, v63);
								v65 = any(&v64);
								if v65 {
									'b26: {
										v68 = v46;
										v69 = and_r(v64, v68);
										v70 = any(&v69);
										if v70 {
											v74 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v24));
											v75 = mul_r(splat(8u32 as u32), v45);
											v76 = add_r(v74, v75);
											v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v76), 1);
											v81 = bsl_w(v69, v79, v47);
											v84 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v75);
											v87 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v84), 1);
											v89 = bsl_w(v69, v87, v48);
											v91 = bsl_r(v69, eq64(v81, v89), v46);
											(v94, v95, v96) = (v91, v81, v89);
											break 'b26;
										} else {
											(v94, v95, v96) = (v46, v47, v48);
											break 'b26;
										}
									}
									v97 = bsl_r(v64, v94, v46);
									v98 = bic_r(v64, v27);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, add_r(v45, splat(1u32 as u32)), v45);
										(v44, v45, v46, v47, v48) = (v98, v102, v97, v95, v96);
										continue 'l7;
									} else {
										(v51, v52, v53) = (v97, v95, v96);
										break 'b16;
									}
								} else {
									(v51, v52, v53) = (v46, v47, v48);
									break 'b16;
								}
							} else {
								(v51, v52, v53) = (v46, v47, v48);
								break 'b16;
							}
						}
						v54 = bic_r(v38, v27);
						v55 = v51;
						v56 = and_r(v54, v55);
						v57 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v28);
						v58 = orr_r(v27, v56);
						v59 = bic_r(v38, v58);
						v60 = any(&v59);
						if v60 {
							v106 = bsl_r(v59, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25, v26, v27, v28) = (v59, v106, v52, v53, v58, v57);
							continue 'l1;
						} else {
							(v31, v32) = (v58, v57);
							break 'b6;
						}
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b13: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v113, v114, v115, v116, v117, v118) = (v33, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l12: loop {
					'b25: {
						v119 = any(&v113);
						if v119 {
							v127 = clt_r(v114, splat(a3 as u32));
							v128 = and_r(v113, v127);
							v129 = any(&v128);
							if v129 {
								v133 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v134 = mul_r(splat(4u32 as u32), v114);
								v139 = ld_u32((0u64.wrapping_add((v133 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v128, v134), 1);
								v140 = bsl_r(v128, v139, v115);
								v141 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v144, v145, v146, v147) = (v128, splat(0u32 as u32), v141, v116);
								'l27: loop {
									'b38: {
										v148 = any(&v144);
										if v148 {
											v161 = clt_r(v145, splat(4u32 as u32));
											v162 = and_r(v144, v161);
											v163 = any(&v162);
											if v163 {
												'b46: {
													v166 = v146;
													v167 = and_r(v162, v166);
													v168 = any(&v167);
													if v168 {
														v171 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v167, a2, v114, v145);
														v173 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v175 = add_r(v173, mul_r(splat(8u32 as u32), v145));
														v178 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v167, v175), 1);
														v180 = bsl_w(v167, v178, v147);
														v182 = bsl_r(v167, eq64(v171, v180), v146);
														(v185, v186) = (v182, v180);
														break 'b46;
													} else {
														(v185, v186) = (v146, v147);
														break 'b46;
													}
												}
												v187 = bsl_r(v162, v185, v146);
												v188 = bic_r(v162, v117);
												v189 = any(&v188);
												if v189 {
													v192 = bsl_r(v188, add_r(v145, splat(1u32 as u32)), v145);
													(v144, v145, v146, v147) = (v188, v192, v187, v186);
													continue 'l27;
												} else {
													(v150, v151) = (v187, v186);
													break 'b38;
												}
											} else {
												(v150, v151) = (v146, v147);
												break 'b38;
											}
										} else {
											(v150, v151) = (v146, v147);
											break 'b38;
										}
									}
									v152 = bic_r(v128, v117);
									v153 = v150;
									v154 = and_r(v152, v153);
									v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v118);
									v156 = orr_r(v117, v154);
									v157 = bic_r(v128, v156);
									v158 = any(&v157);
									if v158 {
										v196 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117, v118) = (v157, v196, v140, v151, v156, v155);
										continue 'l12;
									} else {
										(v121, v122) = (v156, v155);
										break 'b25;
									}
								}
							} else {
								(v121, v122) = (v117, v118);
								break 'b25;
							}
						} else {
							(v121, v122) = (v117, v118);
							break 'b25;
						}
					}
					v123 = bic_r(v33, v121);
					v124 = any(&v123);
					if v124 {
						if ((a4 == 4294967295u32)) {
							v202 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v122);
							v111 = v202;
							break 'b13;
						} else {
							if v124 {
								v205 = fla((cx.fp as u64).wrapping_add(6912), 352);
								v207 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v208 = add_r(v207, splat(0u32 as u32));
								v211 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v208), 1);
								v212 = v211;
								v213 = fla((cx.fp as u64).wrapping_add(18176), 352);
								iaf3d3258b61a1ebe(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, a0, a4, 0u32, v212);
								v215 = fla((cx.fp as u64).wrapping_add(59904), 352);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v123, 352);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v123, 352);
								v218 = i69c70cd3e59f2730(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, v205);
								(v221, v222, v223, v224, v225, v226) = (v123, v218, splat64(v19 as u64), splat64(v19 as u64), v121, v122);
								'l45: loop {
									'b53: {
										v227 = any(&v221);
										if v227 {
											v235 = cne_r(v222, splat(4294967295u32 as u32));
											v236 = and_r(v221, v235);
											v237 = any(&v236);
											if v237 {
												(v242, v243, v244, v245, v246) = (v236, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v223, v224);
												'l54: loop {
													'b59: {
														v247 = any(&v242);
														if v247 {
															v261 = clt_r(v243, splat(4u32 as u32));
															v262 = and_r(v242, v261);
															v263 = any(&v262);
															if v263 {
																'b64: {
																	v266 = v244;
																	v267 = and_r(v262, v266);
																	v268 = any(&v267);
																	if v268 {
																		v271 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, a0, a4, v222);
																		v272 = fla((cx.fp as u64).wrapping_add(37120), 80);
																		i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, a0, v271);
																		v274 = fla((cx.fp as u64).wrapping_add(49152), 80);
																		cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v267, 80);
																		v276 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v267, v272, v222, v243);
																		v277 = bsl_w(v267, v276, v245);
																		v279 = add_r(v207, mul_r(splat(8u32 as u32), v243));
																		v282 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v267, v279), 1);
																		v284 = bsl_w(v267, v282, v246);
																		v286 = bsl_r(v267, eq64(v277, v284), v244);
																		(v289, v290, v291) = (v286, v277, v284);
																		break 'b64;
																	} else {
																		(v289, v290, v291) = (v244, v245, v246);
																		break 'b64;
																	}
																}
																v292 = bsl_r(v262, v289, v244);
																v293 = bic_r(v262, v225);
																v294 = any(&v293);
																if v294 {
																	v297 = bsl_r(v293, add_r(v243, splat(1u32 as u32)), v243);
																	(v242, v243, v244, v245, v246) = (v293, v297, v292, v290, v291);
																	continue 'l54;
																} else {
																	(v249, v250, v251) = (v292, v290, v291);
																	break 'b59;
																}
															} else {
																(v249, v250, v251) = (v244, v245, v246);
																break 'b59;
															}
														} else {
															(v249, v250, v251) = (v244, v245, v246);
															break 'b59;
														}
													}
													v252 = bic_r(v236, v225);
													v253 = v249;
													v254 = and_r(v252, v253);
													v255 = bsl_r(v254, splat(if false { u32::MAX } else { 0 }), v226);
													v256 = orr_r(v225, v254);
													v257 = bic_r(v236, v256);
													v258 = any(&v257);
													if v258 {
														v300 = i69c70cd3e59f2730(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v257, v205);
														v301 = bsl_r(v257, v300, v222);
														(v221, v222, v223, v224, v225, v226) = (v257, v301, v250, v251, v256, v255);
														continue 'l45;
													} else {
														(v229, v230) = (v256, v255);
														break 'b53;
													}
												}
											} else {
												(v229, v230) = (v225, v226);
												break 'b53;
											}
										} else {
											(v229, v230) = (v225, v226);
											break 'b53;
										}
									}
									v231 = bic_r(v123, v229);
									v232 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), v230);
									v111 = v232;
									break 'b13;
								}
							} else {
								v111 = v122;
								break 'b13;
							}
						}
					} else {
						v111 = v122;
						break 'b13;
					}
				}
			} else {
				v111 = v32;
				break 'b13;
			}
		}
		return v111;
	}
}

/// `ukl_tg_sum`, called.
pub(super) unsafe fn iffae92f742332523(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v56: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let i = words2(v10); stj_u32(v19, splat(v16 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v56 = bsl_r(v43, add_r(v33, splat(8u32 as u32)), v33);
								(v32, v33, v34) = (v43, v56, v52);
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
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `ord_a1`, called.
pub(super) unsafe fn iffc74c45637a5641(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v42: R<4>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(132u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(120u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `kill_rank`, called.
pub(super) unsafe fn ifff4ff9f120c954a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v23: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i662be0dc83b2e621(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

