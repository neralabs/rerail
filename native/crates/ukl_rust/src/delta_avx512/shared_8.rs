//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2088c41cb32392cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20aa398df72222ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<1>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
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
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2154cee49b364571(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i830366d001da928b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i7de1baf9ca7bdd61(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2199eb970a8c2072(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v49 = i45912f2587d607b5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
				v57 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = i159bdcc782ae4616(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v6 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla((cx.fp as u64).wrapping_add(16896), 48);
					cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
					v91 = fla((cx.fp as u64).wrapping_add(16920), 48);
					v92 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
					v98 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 1]))), v84);
					v112 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 1]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 1]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = i52e7553c6e82137c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = i59b811ee9e547e45(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = ic569373dcf4689d1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = i49d0751b93f158f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2202bf09c9b36511(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i220b0cdfab387182(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v40: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 1]);
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = i76845dc72a724787(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), splat64(v10 as u64), v11, splat64(v10 as u64), splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v22);
			if v35 {
				v44 = cne_r(v23, splat(4294967295u32 as u32));
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = i3083a495936fb4de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v50 = bsl_w(v45, v49, v24);
						v51 = i58b0ca702ad7e3aa(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v52 = bsl_w(v45, v51, v25);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
						v54 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, a0, v19, v23);
						v55 = fla((cx.fp as u64).wrapping_add(16640), 80);
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, a0, v54);
						v57 = fla((cx.fp as u64).wrapping_add(28672), 80);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v45, 80);
						v59 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, v55, v23, splat(4u32 as u32));
						v60 = bsl_w(v45, v59, v27);
						v62 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v64 = bsl_w(v45, splat64(((v62 as i64)) as u64), v28);
						v66 = eq64(v60, v64);
						v67 = and_r(v45, v66);
						v68 = bic_r(v45, v67);
						v69 = bic_r(v68, v29);
						v70 = any(&v69);
						if v70 {
							v73 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, a0, v19, v23);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, a0, v73);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v69, 80);
							v76 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, v55, v23, splat(5u32 as u32));
							v77 = bsl_w(v69, v76, v30);
							v78 = ia2fb8d2cecfccd37(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a2, a3, v50, v52);
							v79 = i64bb8c7be52631c8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a1, v77, v78);
							v81 = ceq_r(v79, splat(4294967295u32 as u32));
							v82 = and_r(v69, v81);
							v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v31);
							v84 = orr_r(v29, v82);
							v85 = bic_r(v69, v67);
							v86 = bic_r(v85, v84);
							v87 = any(&v86);
							if v87 {
								v99 = i05f7c3d718a83066(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v86, a0, a2, a3, v50, v52, 0u32);
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v86, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v83);
								v104 = orr_r(v84, v102);
								v105 = bic_r(v86, v67);
								v106 = bic_r(v105, v104);
								v107 = any(&v106);
								if v107 {
									v110 = cat_w(v99, R([vdupq_n_u32(0); 1]));
									v111 = fla((cx.fp as u64).wrapping_add(9472), 8);
									v112 = i58f43af4924fc00c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v106, a0, a2, v110, v111);
									v114 = cne_r(v112, splat(1u32 as u32));
									v115 = and_r(v106, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v103);
									v117 = orr_r(v104, v115);
									v118 = bic_r(v106, v67);
									v119 = bic_r(v118, v117);
									v120 = v32;
									v121 = and_r(v119, v120);
									v122 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v125 = and_r(v32, ne64(v33, v122));
									v126 = and_r(v119, v125);
									v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v116);
									v128 = orr_r(v117, v126);
									v129 = bic_r(v119, v67);
									v130 = bic_r(v129, v128);
									v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v34);
									v132 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v32);
									v133 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v134 = bsl_w(v130, v133, v33);
									(v90, v91, v92, v93, v94, v95) = (v128, v77, v127, v132, v134, v131);
									break 'b11;
								} else {
									(v90, v91, v92, v93, v94, v95) = (v104, v77, v103, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v90, v91, v92, v93, v94, v95) = (v84, v77, v83, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v90, v91, v92, v93, v94, v95) = (v29, v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v96 = bic_r(v45, v90);
					v97 = any(&v96);
					if v97 {
						v137 = iddc25ae7bda14ebf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v53, v50, v52);
						v138 = bsl_r(v96, v137, v23);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v96, v138, v50, v52, v53, v60, v64, v90, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v90, v95, v92);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v29, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v29, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c1c3052a9a329b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v22: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v26 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v13, splat(v26 as u32));
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v34 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v34), 1);
					v38 = bsl_r(v29, v37, v14);
					v39 = ceq_r(v38, splat(16u32 as u32));
					v40 = v39;
					v41 = and_r(v29, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v29, v46);
					v48 = bsl_r(v47, v13, v16);
					v49 = orr_r(v17, v47);
					v50 = bic_r(v29, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v50, v55, v38, v43, v48, v49);
						continue 'l1;
					} else {
						(v20, v21) = (v49, v48);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v1, v20);
		return bsl_r(v22, splat(4294967295u32 as u32), v21);
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22eacf4caf8b99c8(cx: Cx) {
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
	i8b695bead5d2a914(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2321f89629675331(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232e57a912564b5c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v16: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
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
		v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
		i435f884455d8a5e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla((cx.fp as u64).wrapping_add(59392), 352);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
		v21 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `rr_string`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i235bb01e66f18b34(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(768), 24);
		v12 = fla((cx.fp as u64).wrapping_add(1536), 24);
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			i75d54c1385f7dd59(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
			v20 = fla((cx.fp as u64).wrapping_add(5120), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
			break 'b3;
		} else {
			i6606d2a17d330ed2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v13, a1);
			v24 = fla((cx.fp as u64).wrapping_add(5120), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v2, 24);
		v28 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v30 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(46u32 as u32));
		v31 = v30;
		v32 = bic_r(v2, v31);
		v33 = fla((cx.fp as u64).wrapping_add(780), 24);
		v34 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v35 = fla((cx.fp as u64).wrapping_add(776), 24);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v39 = orr_r(v30, clt_r(sub_r(v34, v36), splat(2u32 as u32)));
		v40 = v39;
		v41 = bic_r(v2, v40);
		v42 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v43 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v42, cat_w(v43, R([vdupq_n_u32(0); 1]))), v41);
		v49 = orr_r(v39, cne_r(v46, splat((34i64 as i32) as u32)));
		v50 = v49;
		v51 = bic_r(v2, v50);
		v52 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v53 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v57 = lda_u8(add64(v52, cat_w(sub_r(v53, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
		v61 = orr_r(v49, cne_r(v57, splat((34i64 as i32) as u32)));
		v62 = and_r(v2, v61);
		v63 = bic_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			v66 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v63, 24);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u64(v63, v68, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(2312), 24);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v63, add_r(v71, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v74 = fla((cx.fp as u64).wrapping_add(2316), 24);
			v75 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v63, sub_r(v75, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v78 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words1(iota(0)); stj_u8(v63, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v63, 24);
			v81 = i9712f0cfbfc7c15a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v63, v66);
			v82 = bsl_r(v63, v81, splat(if false { u32::MAX } else { 0 }));
			v85 = v82;
			break 'b6;
		} else {
			v85 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v85;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i238c3d256bc28744(cx: Cx) {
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
	i08b3d490460a8f1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i239ec118486d7ffc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(3864), 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23a2b0df62ac34f5(cx: Cx) {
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
	i2a055d875bc200b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23dacf3e487cd321(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v126: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 80);
		v16 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v17 = fla((cx.fp as u64).wrapping_add(9984), 80);
		v18 = (l64(a0)[first(&v2) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v16);
			v25 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		} else {
			idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v18, v16);
			v29 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla((cx.fp as u64).wrapping_add(7472), 80);
			v42 = ld_u32(((cx.fp as u64).wrapping_add(7472)) as *const u8, iota(0), 80);
			v43 = fla((cx.fp as u64).wrapping_add(7468), 80);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i0e3487a3be4a379f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(196u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 1]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla((cx.fp as u64).wrapping_add(7440), 80);
						v77 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = i11115793724d894a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<1, 2>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v106 = fla((cx.fp as u64).wrapping_add(13312), 80);
					v107 = (l64(a0)[first(&v73) & 15] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a0, v105);
						v117 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					} else {
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, v107, v105);
						v121 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2409ab61d1ea4511(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24374bed76498735(cx: Cx) {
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
	icc53d83e9854af1a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2484a82123fb0365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i57ec2382684f90b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i248f9523d9d4ffae(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v75: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 1]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24ec288b1b7ca271(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v24 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v29 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v19, v34);
								v55 = fla((cx.fp as u64).wrapping_add(37632), 80);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								v57 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v19, v34);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v67);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, a4), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v19, v34);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v82);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, cat_w(a5, R([vdupq_n_u32(0); 1]))), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v19, v34);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v98);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<1, 2>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v23);
								v115 = bsl_r(v111, v114, v34);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v115, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2518f02a26a37d22(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253c10dbddb747fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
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
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 1])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25709a38e922258f(cx: Cx) {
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
	id4209800982c53bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2578cea8fee8db3b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i75d54c1385f7dd59(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla((cx.fp as u64).wrapping_add(7168), 24);
			cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		} else {
			i6606d2a17d330ed2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla((cx.fp as u64).wrapping_add(7168), 24);
			cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v27 = fla((cx.fp as u64).wrapping_add(817), 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(816), 56);
		v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i2866070a1fa3475a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(818), 56);
	v48 = i235bb01e66f18b34(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i257df368bcc6bdc9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i573bde501e16ef9f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = i7935a4e114c95c6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i258d68775edd1ef7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v15: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(v11, a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v19);
					v28 = i58a8dec9d4da2ece(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, a0, a1, v27);
					v30 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, v23, 0u32, v12, v28);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v35 = bsl_r(v19, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v19, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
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
		return v15;
	}
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a376f8ef026fe4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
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
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words1(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2616944cffc7453f(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v21: u64;
	let mut v25: R<2>;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: u64;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(6912), 472);
		v9 = fla((cx.fp as u64).wrapping_add(22016), 216);
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(67584), 216);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(67584), &v1, 216);
			break 'b3;
		} else {
			idcd791811c813085(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(67584);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 216), [(v21 as u64); 16], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 472), at((cx.fp as u64).wrapping_add(22016), iota(0), 216), &v1, 216);
		v25 = fla((cx.fp as u64).wrapping_add(7128), 472);
		v27 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v1, splat(((v27 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(28928), 240);
		if v14 {
			i272e013a5d77e561(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, splat64(a1 as u64));
			v34 = fla((cx.fp as u64).wrapping_add(69120), 240);
			cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(69120), &v1, 240);
			break 'b6;
		} else {
			i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, a1);
			v38 = (cx.fp as u64).wrapping_add(69120);
			cpy(at((cx.fp as u64).wrapping_add(28928), iota(0), 240), [(v38 as u64); 16], &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64).wrapping_add(28928), iota(0), 240), &v1, 240);
	v42 = fla((cx.fp as u64).wrapping_add(7132), 472);
	v43 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v43, |j| (((cx.fp as u64).wrapping_add(7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(7136), 472);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(7128)) as *const u8, iota(0), 472);
	v47 = add_r(v46, splat(8u32 as u32));
	v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v47), 1);
	{ let i = words1(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(7140), 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v55 = v1;
	'l7: loop {
		'b12: {
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32(((cx.fp as u64).wrapping_add(7140)) as *const u8, iota(0), 472);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(7132)) as *const u8, iota(0), 472);
				v64 = clt_r(v61, v62);
				v65 = and_r(v55, v64);
				v66 = any(&v65);
				if v66 {
					v69 = ld_u32(((cx.fp as u64).wrapping_add(7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v65, mul_r(v69, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v55 = v65;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v58 = fla((cx.fp as u64).wrapping_add(36864), 472);
		cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(6912), &v1, 472);
		return ;
	}
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i268e7f65c3cb2213(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4f3de8361574e508(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = iacd0c9daa7c1be14(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26c42eb379437716(cx: Cx) {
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
	ie966b824788c8baf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f285e919d36c22(cx: Cx) {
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
	i9f8bba82536603bc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

