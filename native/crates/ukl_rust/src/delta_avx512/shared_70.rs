//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie335096a2d11b473(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v197: u32;
	v8 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(53248);
	i9698089b3dd3cd53(cx, fp.wrapping_add(36352), v8, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v8) & 15] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = iaa5f307f01ec3341(cx, fp.wrapping_add(36352), v8, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = id1ba8af78dbc54b1(cx, fp.wrapping_add(36352), v8, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v8, v105);
			v107 = bic_r(v8, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = fla((fp as u64).wrapping_add(19968), 216);
					v111 = (fp as u64).wrapping_add(19968);
					v112 = (fp as u64).wrapping_add(51200);
					ia645813f61e02c7e(cx, fp.wrapping_add(36352), v107, splat64(v57 as u64), splat64(v75 as u64), v111.wrapping_sub(v112));
					v116 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v118 = (((v72.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v119 = i69bb0c54529c180e(cx, fp.wrapping_add(36352), v107, v57, v118);
					v121 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v98));
					v124 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v121), 1);
					v125 = add_r(v121, splat(4u32 as u32));
					v128 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v125), 1);
					v130 = (((v119.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v131 = cgt_r(v128, splat(0u32 as u32));
					v132 = v131;
					v133 = and_r(v107, v132);
					v134 = any(&v133);
					if v134 {
						v137 = i9471b8c0c505d676(cx, fp.wrapping_add(36352), v133, v110, v98);
						v139 = bsl_r(v133, cne_r(v137, splat(4294967295u32 as u32)), v131);
						v142 = v139;
						break 'b12;
					} else {
						v142 = v131;
						break 'b12;
					}
				}
				'b15: {
					v143 = v142;
					v144 = and_r(v107, v143);
					v145 = any(&v144);
					if v145 {
						v148 = (((v119.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						v149 = v148.wrapping_add(7u32);
						v151 = (v149 & ((!7u32)));
						v154 = bsl_r(v144, add_r(splat(v151 as u32), mul_r(splat(2776u32 as u32), v98)), splat(4294967295u32 as u32));
						v155 = id9ebca369a132131(cx, fp.wrapping_add(36352), v144, v110, v116, v98, splat(0u32 as u32));
						v156 = id9ebca369a132131(cx, fp.wrapping_add(36352), v144, v110, v116, v98, splat(1u32 as u32));
						v157 = ie6c8a2a9a40edbe2(cx, fp.wrapping_add(36352), v144, v110, splat64(v119 as u64), v155, v156, splat64(v119 as u64), v154);
						v160 = v154;
						break 'b15;
					} else {
						v160 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				(v162, v163, v164) = (v107, 0u32, v106);
				'l16: loop {
					v165 = any(&v162);
					if v165 {
						v168 = clt_r(splat(v163 as u32), v128);
						v169 = and_r(v162, v168);
						v170 = any(&v169);
						if v170 {
							'b23: {
								v175 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(v163 as u32))));
								v178 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v169, v175), 1);
								v179 = i96d1945a051b3994(cx, fp.wrapping_add(36352), v169, v110, splat64(v119 as u64), v98, splat(v163 as u32), v178, splat64(v119 as u64), splat(0u32 as u32), v160, false);
								v181 = cne_r(v179, splat(0u32 as u32));
								v182 = and_r(v169, v181);
								v183 = any(&v182);
								if v183 {
									v186 = add_r(v121, splat(12u32 as u32));
									{ let i = words1(v186); stj_u32(v182, v179, |j| ((0u64.wrapping_add((v119 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v190 = orr_r(v164, v182);
									v193 = v190;
									break 'b23;
								} else {
									v193 = v164;
									break 'b23;
								}
							}
							v194 = bic_r(v169, v193);
							v195 = any(&v194);
							if v195 {
								v197 = v163.wrapping_add(1u32);
								(v162, v163, v164) = (v194, v197, v193);
								continue 'l16;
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
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d383a8870ad2d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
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

/// `rr_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f7724a238008ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64, a6: u64, a7: u64) {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 176);
	stj_u64(v1, add64(splat64(a0 as u64), a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 176)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 176);
	stj_u64(v1, add64(splat64(a2 as u64), a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 176)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 176);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 176)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 176);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 176)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 176)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 176);
	i110f41b82ad8dcb7(cx, fp.wrapping_add(13312), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 176);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 176);
	return ;
}

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43d21efae8d81f2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: R<2>, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v735: R<2>;
	let mut v736: u64;
	let mut v737: u64;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: u64;
	let mut v741: u64;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: u64;
	let mut v745: u64;
	let mut v746: R<2>;
	let mut v21: R<1>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<2>;
	let mut v58: u32;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v64: R<1>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v694: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v150: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v703: u32;
	let mut v704: R<1>;
	let mut v701: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v705: u64;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v301: R<1>;
	let mut v718: R<2>;
	let mut v722: R<1>;
	let mut v725: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v271: u32;
	let mut v327: bool;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v329: R<1>;
	let mut v727: u32;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v340: u64;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v245: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v418: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v369: u32;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v656: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v661: R<2>;
	let mut v664: R<1>;
	let mut v668: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v678: R<2>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v690: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v608: u32;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v538: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v551: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v561: R<1>;
	let mut v552: R<1>;
	let mut v592: R<1>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v563: R<1>;
	let mut v590: R<1>;
	'b4: {
		v7 = k;
		v735 = fla((fp as u64).wrapping_add(0), 4);
		v736 = (fp as u64).wrapping_add(0);
		v737 = a4.wrapping_sub(v736);
		v738 = add64(v735, splat64(v737 as u64));
		v739 = fla((fp as u64).wrapping_add(0), 4);
		v740 = (fp as u64).wrapping_add(0);
		v741 = a5.wrapping_sub(v740);
		v742 = add64(v739, splat64(v741 as u64));
		v743 = fla((fp as u64).wrapping_add(0), 4);
		v744 = (fp as u64).wrapping_add(0);
		v745 = a8.wrapping_sub(v744);
		v746 = add64(v743, splat64(v745 as u64));
		v21 = R([vdupq_n_u32(0); 1]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v50, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v70 = any(&v7);
				if v70 {
					v72 = v58.wrapping_add(1u32);
					if v70 {
						if ((v72 < 64u32)) {
							v58 = v72;
							continue 'l3;
						} else {
							(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v103 = any(&v80);
			if v103 {
				v109 = ne64(v81, v54);
				v110 = and_r(v80, v109);
				v111 = any(&v110);
				if v111 {
					(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v110, 0u32, v81, v82, v83, v84, v85, v86, v87, v88, v89, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v128 = any(&v116);
							if v128 {
								v143 = lda_u32(v45, v116);
								v145 = clt_r(splat(v117 as u32), v143);
								v146 = and_r(v116, v145);
								v147 = any(&v146);
								if v147 {
									'b37: {
										v150 = (v117 as u64);
										v154 = ne64(and_r(shr64(v118, (v150 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v155 = and_r(v146, v154);
										v156 = bic_r(v146, v155);
										v157 = bic_r(v156, v119);
										v158 = any(&v157);
										if v158 {
											'b43: {
												v161 = fla((fp as u64).wrapping_add(13056), 4);
												v162 = ifaea67026b4a02a7(cx, fp.wrapping_add(19968), v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13056)) as *const u32).add(16 * r)) }]);
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = i763338dcabbe040f(cx, fp.wrapping_add(19968), v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 1])), v164);
													v188 = v185;
													break 'b43;
												} else {
													v188 = v164;
													break 'b43;
												}
											}
											v189 = v188;
											v190 = and_r(v157, v189);
											v191 = orr_r(v155, v190);
											v192 = bic_r(v157, v191);
											v193 = bic_r(v192, v119);
											v194 = any(&v193);
											if v194 {
												v196 = fla((fp as u64).wrapping_add(13312), 48);
												id37f123da80f6d5e(cx, fp.wrapping_add(32768), v193, a0, a1, splat(v117 as u32), v118, v196);
												v199 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v201 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v203 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v205 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v206 = bsl_w(v193, v199, v120);
												v207 = bsl_w(v193, v201, v121);
												v208 = bsl_r(v193, v203, v122);
												v209 = bsl_r(v193, v205, v123);
												v211 = ceq_r(v209, splat(0u32 as u32));
												v212 = and_r(v193, v211);
												v213 = bsl_r(v212, splat(if false { u32::MAX } else { 0 }), v124);
												v214 = orr_r(v119, v212);
												v215 = bic_r(v193, v191);
												v216 = bic_r(v215, v214);
												v217 = any(&v216);
												if v217 {
													'b69: {
														v220 = i8bbeea0defde4c1a(cx, fp.wrapping_add(19968), v216, v196, v125, v126);
														v221 = bsl_w(v216, v220, v125);
														v222 = ge64(splat64(4294967295u64 as u64), v126);
														v225 = and_r(v222, ge64(splat64(4294967295u64 as u64), v206));
														v226 = and_r(v216, v225);
														v228 = shr64(mul64(v126, v206), (16u64 as u32) % 64);
														v229 = bic_r(v216, v191);
														v230 = bic_r(v229, v226);
														v231 = any(&v230);
														if v231 {
															v235 = ge64(v126, v206);
															v236 = bic_r(v230, v235);
															v237 = bsl_w(v236, v206, v126);
															v238 = bsl_w(v236, v126, v206);
															v240 = ibf4c80cc9448a805(cx, fp.wrapping_add(21504), v230, shr64(v237, (16u64 as u32) % 64), v238);
															v241 = bsl_w(v230, v240, v228);
															v244 = v241;
															break 'b69;
														} else {
															v244 = v228;
															break 'b69;
														}
													}
													'b81: {
														v245 = bsl_w(v216, v244, v126);
														if a7 {
															v250 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u8(v250, v216, and_r(v208, splat(0xff)));
															v253 = add_r(v44, splat(152u32 as u32));
															v257 = add64(a6, cat_w(add_r(v253, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 1])));
															v259 = lt64(splat64(4294967295u64 as u64), v207);
															v260 = bic_r(v216, v259);
															sta_u32(v257, v216, bsl_r(v260, (lo::<1, 2>(v207)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v268 = bsl_w(v216, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v269 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v214, v268, v206, v207, v208, v209, v213, v221, v245, v269);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v214, v118, v206, v207, v208, v209, v213, v125, v126, v127);
													break 'b37;
												}
											} else {
												(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
												break 'b37;
											}
										} else {
											(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
											break 'b37;
										}
									}
									v180 = bic_r(v146, v170);
									v181 = any(&v180);
									if v181 {
										v271 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v271, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
										continue 'l16;
									} else {
										(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v170, v179, v172, v173, v171, v176, v177, v178, v174, v175);
										break 'b26;
									}
								} else {
									(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
									break 'b26;
								}
							} else {
								(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
								break 'b26;
							}
						}
						'b40: {
							v140 = bic_r(v110, v130);
							v141 = any(&v140);
							if v141 {
								v274 = v131;
								v275 = and_r(v140, v274);
								v276 = bic_r(v140, v275);
								v277 = bic_r(v276, v130);
								v278 = any(&v277);
								if v278 {
									v303 = fla((fp as u64).wrapping_add(13056), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13056)).wrapping_add(j as u64 * 48)) as *mut u8);
									v305 = fla((fp as u64).wrapping_add(13064), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13064)).wrapping_add(j as u64 * 48)) as *mut u8);
									v307 = bsl_w(v277, splat64(0u64 as u64), v90);
									v308 = fla((fp as u64).wrapping_add(13072), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13072)).wrapping_add(j as u64 * 48)) as *mut u8);
									v310 = bsl_w(v277, splat64(0u64 as u64), v132);
									v311 = fla((fp as u64).wrapping_add(13080), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13080)).wrapping_add(j as u64 * 48)) as *mut u8);
									v313 = bsl_w(v277, splat64(0u64 as u64), v91);
									v314 = fla((fp as u64).wrapping_add(13088), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13088)).wrapping_add(j as u64 * 48)) as *mut u8);
									v316 = bsl_w(v277, splat64(0u64 as u64), v133);
									v317 = fla((fp as u64).wrapping_add(13096), 48);
									stj_u32(v277, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(13096)).wrapping_add(j as u64 * 48)) as *mut u8);
									v319 = bsl_r(v277, splat(0u32 as u32), v92);
									v320 = fla((fp as u64).wrapping_add(13100), 48);
									stj_u32(v277, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(13100)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v324, v325, v326) = (v277, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v327 = any(&v324);
											if v327 {
												v331 = lda_u32(v45, v324);
												v332 = clt_r(splat(v325 as u32), v331);
												v335 = and_r(v332, ceq_r(v326, R([vdupq_n_u32(0); 1])));
												v336 = and_r(v324, v335);
												v337 = any(&v336);
												if v337 {
													'b70: {
														v340 = (v325 as u64);
														v343 = eq64(and_r(shr64(v134, (v340 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v344 = v343;
														v345 = and_r(v336, v344);
														v346 = any(&v345);
														if v346 {
															v349 = ia5b6d211db3c4304(cx, fp.wrapping_add(19968), v345, a0, a1, splat(v325 as u32));
															v350 = bsl_r(v345, v349, v343);
															v353 = v350;
															break 'b70;
														} else {
															v353 = v343;
															break 'b70;
														}
													}
													'b82: {
														v354 = v353;
														v355 = and_r(v336, v354);
														v356 = any(&v355);
														if v356 {
															v358 = i763338dcabbe040f(cx, fp.wrapping_add(19968), v355, a0, a1, splat(v325 as u32), v134);
															v359 = bsl_r(v355, v358, v353);
															v362 = v359;
															break 'b82;
														} else {
															v362 = v353;
															break 'b82;
														}
													}
													v363 = v362;
													v364 = and_r(v336, v363);
													v365 = bsl_r(v364, splat(if true { u32::MAX } else { 0 }), v326);
													v366 = bic_r(v336, v130);
													v367 = any(&v366);
													if v367 {
														v369 = v325.wrapping_add(1u32);
														(v324, v325, v326) = (v366, v369, v365);
														continue 'l46;
													} else {
														v329 = v365;
														break 'b58;
													}
												} else {
													v329 = v326;
													break 'b58;
												}
											} else {
												v329 = v326;
												break 'b58;
											}
										}
										'b72: {
											if v278 {
												(v372, v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389) = (v277, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v307, v310, v313, v316, v319);
												'l71: loop {
													'b83: {
														v391 = ceq_r(a3, splat(2u32 as u32));
														v392 = and_r(v372, v391);
														v393 = bic_r(v372, v391);
														v394 = any(&v392);
														if v394 {
															v418 = lda_u64(add64(a1, splat64(16u64 as u64)), v392);
															v423 = lda_u8(add64(v418, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v373 as u32)), R([vdupq_n_u32(0); 1]))), v392);
															v424 = v423;
															v427 = v424;
															break 'b83;
														} else {
															v427 = splat(v35 as u32);
															break 'b83;
														}
													}
													'b92: {
														v428 = bsl_r(v393, splat(v373 as u32), v427);
														v429 = lda_u32(v45, v372);
														v430 = cge_r(v428, v429);
														v435 = orr_r(v430, ne64(and_r(shrv64(v134, and_r(lo::<1, 2>(cat_w(v428, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v436 = v435;
														v437 = bic_r(v372, v436);
														v438 = any(&v437);
														if v438 {
															v440 = ia5b6d211db3c4304(cx, fp.wrapping_add(19968), v437, a0, a1, v428);
															v442 = bsl_r(v437, ceq_r(v440, R([vdupq_n_u32(0); 1])), v435);
															v445 = v442;
															break 'b92;
														} else {
															v445 = v435;
															break 'b92;
														}
													}
													'b100: {
														v446 = v445;
														v447 = and_r(v372, v446);
														v448 = bic_r(v372, v447);
														v449 = bic_r(v448, v374);
														v450 = any(&v449);
														if v450 {
															'b102: {
																v452 = v329;
																v453 = and_r(v449, v452);
																v454 = any(&v453);
																if v454 {
																	v476 = i763338dcabbe040f(cx, fp.wrapping_add(19968), v453, a0, a1, v428, v134);
																	v478 = bsl_r(v453, ceq_r(v476, R([vdupq_n_u32(0); 1])), v329);
																	v481 = v478;
																	break 'b102;
																} else {
																	v481 = v329;
																	break 'b102;
																}
															}
															v482 = v481;
															v483 = and_r(v449, v482);
															v484 = orr_r(v447, v483);
															v485 = bic_r(v449, v484);
															v486 = bic_r(v485, v374);
															v487 = any(&v486);
															if v487 {
																v489 = fla((fp as u64).wrapping_add(15616), 48);
																id37f123da80f6d5e(cx, fp.wrapping_add(32768), v486, a0, a1, v428, v134, v489);
																v492 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v494 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v496 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v498 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v500 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v502 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v504 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v505 = bsl_w(v486, v492, v375);
																v506 = bsl_w(v486, v494, v376);
																v507 = bsl_w(v486, v496, v377);
																v508 = bsl_w(v486, v498, v378);
																v509 = bsl_w(v486, v500, v379);
																v510 = bsl_r(v486, v502, v380);
																v511 = bsl_r(v486, v504, v381);
																v513 = ceq_r(v511, splat(0u32 as u32));
																v514 = and_r(v486, v513);
																v515 = bsl_r(v514, splat(if false { u32::MAX } else { 0 }), v382);
																v516 = orr_r(v374, v514);
																v517 = bic_r(v486, v484);
																v518 = bic_r(v517, v516);
																v519 = any(&v518);
																if v519 {
																	'b117: {
																		v522 = fla((fp as u64).wrapping_add(18688), 4);
																		v523 = ifaea67026b4a02a7(cx, fp.wrapping_add(19968), v518, a0, a1, v428, v134, v522);
																		v524 = cne_r(v523, splat(0u32 as u32));
																		v525 = and_r(v524, splat(1));
																		v527 = ceq_r(v383, splat(4294967295u32 as u32));
																		v528 = bic_r(v518, v527);
																		v529 = any(&v528);
																		if v529 {
																			'b120: {
																				v533 = cne_r(a3, splat(1u32 as u32));
																				v534 = bic_r(v528, v533);
																				v535 = any(&v534);
																				if v535 {
																					'b125: {
																						v545 = and_r(v524, ceq_r(v384, R([vdupq_n_u32(0); 1])));
																						v546 = v545;
																						v547 = bic_r(v534, v546);
																						v548 = any(&v547);
																						if v548 {
																							'b126: {
																								v555 = ceq_r(v525, and_r(v384, splat(1)));
																								v556 = v555;
																								v557 = and_r(v547, v556);
																								v558 = any(&v557);
																								if v558 {
																									v565 = fla((fp as u64).wrapping_add(19968), 48);
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(15616), &v557, 48);
																									v567 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v568 = ibf4c80cc9448a805(cx, fp.wrapping_add(22016), v557, v567, splat64(65536u64 as u64));
																									v569 = fla((fp as u64).wrapping_add(19976), 48);
																									v570 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v571 = add64(v568, v570);
																									v573 = lt64(v571, v568);
																									v574 = bic_r(v557, v573);
																									v575 = bsl_w(v574, v571, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(13056), &v557, 48);
																									v577 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v578 = ibf4c80cc9448a805(cx, fp.wrapping_add(22016), v557, v577, splat64(65536u64 as u64));
																									v579 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v580 = add64(v578, v579);
																									v582 = lt64(v580, v578);
																									v583 = bic_r(v557, v582);
																									v586 = bsl_r(v557, lt64(v575, bsl_w(v583, v580, splat64(18446744073709551615u64 as u64))), v555);
																									v589 = v586;
																									break 'b126;
																								} else {
																									v589 = v555;
																									break 'b126;
																								}
																							}
																							v590 = bsl_r(v547, v589, v545);
																							v561 = v590;
																							break 'b125;
																						} else {
																							v561 = v545;
																							break 'b125;
																						}
																					}
																					v563 = bsl_r(v534, and_r(v561, splat(1)), splat((0i64 as i32) as u32));
																					v551 = v563;
																					break 'b120;
																				} else {
																					v551 = splat((0i64 as i32) as u32);
																					break 'b120;
																				}
																			}
																			v552 = bsl_r(v528, v551, splat((1i64 as i32) as u32));
																			v538 = v552;
																			break 'b117;
																		} else {
																			v538 = splat((1i64 as i32) as u32);
																			break 'b117;
																		}
																	}
																	v540 = cne_r(v538, R([vdupq_n_u32(0); 1]));
																	v541 = and_r(v518, v540);
																	v542 = any(&v541);
																	if v542 {
																		v592 = bsl_r(v541, v428, v383);
																		stj_u64(v541, v505, |j| (((fp as u64).wrapping_add(13056)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v541, v506, |j| (((fp as u64).wrapping_add(13064)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v595 = bsl_w(v541, v506, v385);
																		stj_u64(v541, v507, |j| (((fp as u64).wrapping_add(13072)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v597 = bsl_w(v541, v507, v386);
																		stj_u64(v541, v508, |j| (((fp as u64).wrapping_add(13080)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v599 = bsl_w(v541, v508, v387);
																		stj_u64(v541, v509, |j| (((fp as u64).wrapping_add(13088)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v601 = bsl_w(v541, v509, v388);
																		stj_u32(v541, v510, |j| (((fp as u64).wrapping_add(13096)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v603 = bsl_r(v541, v510, v389);
																		stj_u32(v541, v511, |j| (((fp as u64).wrapping_add(13100)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v605 = bsl_r(v541, v524, v384);
																		(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v592, v605, v595, v597, v599, v601, v603);
																		break 'b100;
																	} else {
																		(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v383, v384, v385, v386, v387, v388, v389);
																		break 'b100;
																	}
																} else {
																	(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v383, v384, v385, v386, v387, v388, v389);
																	break 'b100;
																}
															} else {
																(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
																break 'b100;
															}
														} else {
															(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
															break 'b100;
														}
													}
													v473 = bic_r(v372, v457);
													v474 = any(&v473);
													if v474 {
														v608 = v373.wrapping_add(1u32);
														if v474 {
															if ((v608 < 64u32)) {
																(v372, v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389) = (v473, v608, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472);
																continue 'l71;
															} else {
																(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
																break 'b72;
															}
														} else {
															(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
															break 'b72;
														}
													} else {
														(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
														break 'b72;
													}
												}
											} else {
												(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v307, v319, v313, v310, v316, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v412 = bic_r(v277, v396);
										v413 = any(&v412);
										if v413 {
											v617 = ceq_r(v397, splat(4294967295u32 as u32));
											v618 = and_r(v412, v617);
											v619 = bsl_r(v618, splat(if false { u32::MAX } else { 0 }), v398);
											v620 = orr_r(v396, v618);
											v621 = bic_r(v412, v275);
											v622 = bic_r(v621, v620);
											v623 = any(&v622);
											if v623 {
												'b93: {
													v627 = ceq_r(v399, R([vdupq_n_u32(0); 1]));
													v628 = and_r(v622, v627);
													v630 = bsl_r(v628, add_r(v100, splat(1u32 as u32)), v100);
													v631 = i8bbeea0defde4c1a(cx, fp.wrapping_add(19968), v622, v303, v136, v137);
													v632 = bsl_w(v622, v631, v136);
													v633 = ge64(splat64(4294967295u64 as u64), v137);
													v636 = and_r(v633, ge64(splat64(4294967295u64 as u64), v400));
													v637 = and_r(v622, v636);
													v639 = shr64(mul64(v137, v400), (16u64 as u32) % 64);
													v640 = bic_r(v622, v275);
													v641 = bic_r(v640, v637);
													v642 = any(&v641);
													if v642 {
														v646 = ge64(v137, v400);
														v647 = bic_r(v641, v646);
														v648 = bsl_w(v647, v400, v137);
														v649 = bsl_w(v647, v137, v400);
														v651 = ibf4c80cc9448a805(cx, fp.wrapping_add(21504), v641, shr64(v648, (16u64 as u32) % 64), v649);
														v652 = bsl_w(v641, v651, v639);
														v655 = v652;
														break 'b93;
													} else {
														v655 = v639;
														break 'b93;
													}
												}
												'b101: {
													v656 = bsl_w(v622, v655, v137);
													if a7 {
														v661 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v397), R([vdupq_n_u32(0); 1])));
														sta_u8(v661, v622, and_r(v401, splat(0xff)));
														v664 = add_r(v44, splat(152u32 as u32));
														v668 = add64(a6, cat_w(add_r(v664, mul_r(splat(4u32 as u32), v397)), R([vdupq_n_u32(0); 1])));
														v670 = lt64(splat64(4294967295u64 as u64), v402);
														v671 = bic_r(v622, v670);
														sta_u32(v668, v622, bsl_r(v671, (lo::<1, 2>(v402)), splat(4294967295u32 as u32)));
														v678 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 1])));
														sta_u8(v678, v622, and_r(v397, splat(0xff)));
														break 'b101;
													} else {
														break 'b101;
													}
												}
												v684 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v397, R([vdupq_n_u32(0); 1]))), splat(63)));
												v686 = bsl_w(v622, orr_r(v102, v684), v102);
												v688 = bsl_w(v622, orr_r(v134, v684), v134);
												v690 = bsl_r(v622, add_r(v101, splat(1u32 as u32)), v101);
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v620, v688, v403, v404, v619, v632, v656, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v630, v690, v686);
												break 'b40;
											} else {
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v620, v134, v403, v404, v619, v136, v137, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v396, v134, v403, v404, v398, v136, v137, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v301 = bic_r(v110, v281);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v301, v282, v281, v283, v284, v138, v139, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v105 = bic_r(v7, v82);
			v106 = any(&v105);
			if v106 {
				'b29: {
					if a7 {
						if v106 {
							(v703, v704) = (0u32, v101);
							'l34: loop {
								'b47: {
									v705 = (v703 as u64);
									v709 = eq64(and_r(shr64(v102, (v705 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v710 = and_r(v105, v709);
									v711 = any(&v710);
									if v711 {
										v718 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v704), R([vdupq_n_u32(0); 1])));
										sta_u8(v718, v710, splat(((v703 as u8)) as u32));
										v722 = bsl_r(v710, add_r(v704, splat(1u32 as u32)), v704);
										v725 = v722;
										break 'b47;
									} else {
										v725 = v704;
										break 'b47;
									}
								}
								if v106 {
									v727 = v703.wrapping_add(1u32);
									if v106 {
										if ((v727 < 64u32)) {
											(v703, v704) = (v727, v725);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				{ let v: R<2> = v88; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v105, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v105, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v741 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v105, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v741 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v745 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v105, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v745 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v701 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v694 = v701;
				break 'b23;
			} else {
				v694 = v87;
				break 'b23;
			}
		}
		return v694;
	}
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47bc12032095bb1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i1de5d70618a85c39(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4bfcbe3010a4471(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = iec1047835324a095(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4ed2f1997a86d48(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie549eebd2846b22d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v39 = i7a377461558249a5(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i87057725da760e23(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i96b6ade03509e9e4(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i0b2193af1fc4d275(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie571e40abbe3d988(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v16 = clt_r(a2, splat(64u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v16);
		v19 = any(&v17);
		if v19 {
			v22 = lda_u64(add64(a1, splat64(16u64 as u64)), v17);
			v24 = lda_u32(add64(a1, splat64(56u64 as u64)), v17);
			v29 = lda_u8_o(add64(v22, cat_w(add_r(add_r(v24, splat(1960u32 as u32)), a2), R([vdupq_n_u32(0); 1]))), v17);
			v30 = v29;
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v34 = bsl_r(v18, splat(255u32 as u32), v33);
		v36 = cne_r(v34, splat(255u32 as u32));
		v37 = and_r(v0, v36);
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v41 = i595cdc1bfba0ae83(cx, fp.wrapping_add(10240), v38, a0, a1, a2);
			v43 = lda_u64(add64(a1, splat64(24u64 as u64)), v38);
			v45 = lda_u64(add64(a1, splat64(32u64 as u64)), v38);
			v46 = add64(a0, splat64(180u64 as u64));
			v47 = lda_u32(v46, v38);
			v48 = id9ebca369a132131(cx, fp.wrapping_add(17920), v38, a0, v47, v41, splat(2u32 as u32));
			v49 = lda_u32(v46, v38);
			v50 = id9ebca369a132131(cx, fp.wrapping_add(17920), v38, a0, v49, v41, splat(3u32 as u32));
			v51 = i1dae55981a333c35(cx, fp.wrapping_add(10240), v38, a0, v43, v45, v48, v50);
			v52 = bsl_r(v38, v51, v34);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v34;
			break 'b6;
		}
	}
	return v55;
}

/// `wv_below`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58c2b7180f76b50(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v16 = cne_r(a4, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(200u64 as u64));
			v22 = fla((fp as u64).wrapping_add(10752), 56);
			cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v21), &v18, 56);
			v24 = fla((fp as u64).wrapping_add(10804), 56);
			v25 = ld_u32(((fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
			v26 = ceq_r(v25, splat(4u32 as u32));
			v27 = v26;
			v28 = and_r(v18, v27);
			v29 = fla((fp as u64).wrapping_add(10796), 56);
			v30 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
			v33 = bsl_r(v18, and_r(v26, ceq_r(v30, splat(1u32 as u32))), v16);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v16;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = and_r(v1, v37);
	v39 = any(&v38);
	if v39 {
		v42 = lda_u64(add64(a0, splat64(184u64 as u64)), v38);
		v49 = lda_u32_o(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(248u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a2, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a2, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5b88bdbb378db58(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ib4554ef6cddd0f9f(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = ic39916fa34767c21(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = iee3bc93521101f91(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5c1cbfe148cabf7(cx: Cx) {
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
	i26f109f6bcd8cd49(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie614fee6df7f2c37(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, R([{ let r = 0usize; vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = if0cd8e9356ab2ff4(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie617943da28df6be(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v122: R<1>;
	let mut v150: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v285: u64;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v213: bool;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v287: u64;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v247: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v249: u32;
	let mut v277: u32;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(8704);
	v56 = (fp as u64).wrapping_add(45056);
	i9698089b3dd3cd53(cx, fp.wrapping_add(28160), v6, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(8704), 176);
	v60 = (l64(v59)[first(&v6) & 15] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = iaa5f307f01ec3341(cx, fp.wrapping_add(28160), v6, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = id1ba8af78dbc54b1(cx, fp.wrapping_add(28160), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 40);
				v128 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v6, v55, v128);
				v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v6, v55, v131);
				v133 = (((v125 as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v55 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
				if ((v134 == 4294967295u32)) {
					v150 = 0u32;
					break 'b16;
				} else {
					v140 = (fp as u64).wrapping_add(34048);
					v141 = (fp as u64).wrapping_add(46080);
					i1f8be5c7a5fa647d(cx, fp.wrapping_add(37376), v6, v135, v134, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(34048), 80);
					v145 = (l64(v144)[first(&v6) & 15] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 80);
					v148 = (((v140.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v150 = v148;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v150)) {
					(v153, v154, v155) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l19: loop {
						'b23: {
							v156 = add_r(splat(v153 as u32), a30);
							v157 = fla((fp as u64).wrapping_add(24320), 4);
							v285 = (fp as u64).wrapping_add(24320);
							zrow((fp as u64).wrapping_add(24320), &v6, 12);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v160 = fla((fp as u64).wrapping_add(24448), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v162 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v164 = clt_r(v156, splat(v150 as u32));
							v165 = v164;
							v166 = and_r(v6, v165);
							v167 = any(&v166);
							if v167 {
								v179 = i579533a8ab619a71(cx, fp.wrapping_add(28160), v166, v55, v134, v156);
								v180 = bsl_r(v166, v179, v164);
								v183 = v180;
								break 'b23;
							} else {
								v183 = v164;
								break 'b23;
							}
						}
						'b26: {
							v184 = v183;
							v185 = and_r(v6, v184);
							v186 = any(&v185);
							if v186 {
								v188 = ia4d982a551370a78(cx, fp.wrapping_add(28160), v185, splat64(v55 as u64), splat64(v125 as u64), v156, v285);
								v189 = bsl_r(v185, v188, splat(0u32 as u32));
								v192 = v189;
								break 'b26;
							} else {
								v192 = splat(0u32 as u32);
								break 'b26;
							}
						}
						'b30: {
							v193 = and_r(v192, splat(1u32 as u32));
							v196 = add_r(v193, and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)));
							v199 = add_r(v196, and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)));
							v202 = and_r(v183, cne_r(and_r(v192, splat(3u32 as u32)), splat(3u32 as u32)));
							v203 = (fp as u64).wrapping_add(25856);
							v204 = (fp as u64).wrapping_add(31232);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(28160), v6, v199, a30, a31, a27, v203.wrapping_sub(v204));
							v207 = v202;
							v208 = bic_r(v6, v207);
							v209 = bsl_r(v208, splat(0u32 as u32), splat(1u32 as u32));
							v210 = (fp as u64).wrapping_add(26368);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(28160), v6, v209, a30, a31, a27, v210.wrapping_sub(v204));
							v213 = any(&v6);
							if v213 {
								(v215, v216) = (0u32, splat(0u32 as u32));
								'l29: loop {
									'b35: {
										v220 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32(-(((v215 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
										v221 = and_r(v6, v220);
										v222 = any(&v221);
										if v222 {
											v229 = fla((fp as u64).wrapping_add(25856), 8);
											v230 = ld_u32(((fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
											v231 = add_r(v154, v230);
											v233 = bsl_r(v221, add_r(v216, splat(1u32 as u32)), v216);
											v234 = add_r(v231, v216);
											v236 = ((v215 as u64)).wrapping_mul(4u64);
											v287 = v236.wrapping_shl(5u64 as u32);
											v238 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v287 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v239 = cat_w(v238, R([vdupq_n_u32(0); 1]));
											v241 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v234));
											{ let i = words1(v241); stj_u64(v221, v239, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v247 = v233;
											break 'b35;
										} else {
											v247 = v216;
											break 'b35;
										}
									}
									if v213 {
										v249 = v215.wrapping_add(1u32);
										if v213 {
											if ((v249 < 3u32)) {
												(v215, v216) = (v249, v247);
												continue 'l29;
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									} else {
										break 'b30;
									}
								}
							} else {
								break 'b30;
							}
						}
						'b36: {
							v224 = and_r(v6, v207);
							v225 = any(&v224);
							if v225 {
								v257 = fla((fp as u64).wrapping_add(26368), 8);
								v258 = ld_u32(((fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
								v259 = add_r(v155, v258);
								v260 = (fp as u64).wrapping_add(21012);
								v261 = (((v260 as u64)) as *const u32).read_unaligned();
								v262 = i9a52019e73eb9697(cx, fp.wrapping_add(28160), v224, v55, v134, v156, v261);
								v264 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v259));
								{ let i = words1(v264); stj_u64(v224, v262, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v270 = fla((fp as u64).wrapping_add(25860), 8);
						v271 = ld_u32(((fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
						v272 = add_r(v154, v271);
						v273 = fla((fp as u64).wrapping_add(26372), 8);
						v274 = ld_u32(((fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
						v275 = add_r(v155, v274);
						if v213 {
							v277 = v153.wrapping_add(a31);
							if v213 {
								if ((v277 < v150)) {
									(v153, v154, v155) = (v277, v272, v275);
									continue 'l19;
								} else {
									(v169, v170) = (v272, v275);
									break 'b20;
								}
							} else {
								(v169, v170) = (v272, v275);
								break 'b20;
							}
						} else {
							(v169, v170) = (v272, v275);
							break 'b20;
						}
					}
				} else {
					(v169, v170) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b20;
				}
			}
			v172 = (words1(v169)[first(&v6) & 15] as u32);
			v173 = i1cd7cd12da34dc63(cx, fp.wrapping_add(28160), v6, v129, v172, a30, a31, a27);
			v174 = (words1(v170)[first(&v6) & 15] as u32);
			v175 = i1cd7cd12da34dc63(cx, fp.wrapping_add(28160), v6, v132, v174, a30, a31, a27);
			return ;
		}
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie625f28ae00be32c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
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
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-3)) }]), splat(v11 as u32)));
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

