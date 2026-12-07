//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34c892e6b4faf8cb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v54: u32;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v102: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v124: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: R<1>;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	v11 = k;
	v54 = 0u32;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(44032);
	ic086693179f2f1dc(cx, fp.wrapping_add(27136), v11, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v11) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = if762121b01fc084b(cx, fp.wrapping_add(27136), v11, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id2ad57e00e046617(cx, fp.wrapping_add(27136), v11, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v102 = v78.wrapping_add(24u64);
			v103 = (((v102 as u64)) as *const u32).read_unaligned();
			v104 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v11, v63, v103);
			v106 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v107 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v11, v63, v106);
			v109 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v111 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v113 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v114 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v11, v63, v113);
			v115 = (fp as u64).wrapping_add(19712);
			v116 = (fp as u64).wrapping_add(30720);
			i27403fcc039bc34a(cx, fp.wrapping_add(27136), v11, v78, v104, v107, 8u32, v109, v111, v114, v115.wrapping_sub(v116));
			v119 = fla((fp as u64).wrapping_add(19712), 56);
			v120 = (l64(v119)[first(&v11) & 15] as u64);
			core::ptr::copy((v120 as u64) as *const u8, (v115 as u64) as *mut u8, 56);
			v124 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v129 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v131 = cge_r(v124, splat(v129 as u32));
			v132 = and_r(v11, v131);
			v133 = bic_r(v11, v132);
			v134 = any(&v133);
			if v134 {
				v137 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v133, v63, v137);
				v140 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v133, v63, v140);
				v143 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v124), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v133, v147), 1);
				v151 = (((v81 as u64)) as *const u32).read_unaligned();
				v154 = cne_r(R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v155 = and_r(v133, v154);
				v156 = orr_r(v132, v155);
				v157 = bic_r(v133, v156);
				v158 = any(&v157);
				if v158 {
					v161 = v78.wrapping_add(20u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v157, v63, v162);
					v164 = i17c7a9cec624595d(cx, fp.wrapping_add(27136), v157, splat64(v138 as u64), v163, v141, v124, v151, 3u32);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v157, v166);
					v168 = orr_r(v156, v167);
					v169 = bic_r(v157, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = i0f0c87884f887b77(cx, fp.wrapping_add(27136), v169, splat64(v138 as u64), v141, v124, v151);
							v174 = v173;
							v175 = and_r(v169, v174);
							v176 = bic_r(v169, v174);
							v177 = any(&v175);
							if v177 {
								v181 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v182 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v181);
								v185 = v182;
								break 'b16;
							} else {
								v185 = v56;
								break 'b16;
							}
						}
						'b19: {
							v186 = any(&v176);
							if v186 {
								v189 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v190 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v189);
								v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
								v194 = v191;
								break 'b19;
							} else {
								v194 = splat64(v185 as u64);
								break 'b19;
							}
						}
						'b22: {
							v195 = and_r(v150, splat(268435455u32 as u32));
							v196 = v78.wrapping_add(8u64);
							v197 = (((v196 as u64)) as *const u32).read_unaligned();
							v198 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v169, v63, v197);
							v199 = v78.wrapping_add(12u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v169, v63, v200);
							v202 = (((v161 as u64)) as *const u32).read_unaligned();
							v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v169, v63, v202);
							v204 = (((v102 as u64)) as *const u32).read_unaligned();
							v205 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v169, v63, v204);
							v206 = i75d78036d09f446c(cx, fp.wrapping_add(27136), v169, splat64(v63 as u64), v138, splat64(v198 as u64), v201, v203, v205, v115, v141, v124, v164, 3u32);
							if v177 {
								v208 = (((v196 as u64)) as *const u32).read_unaligned();
								v209 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v208);
								v210 = (((v199 as u64)) as *const u32).read_unaligned();
								v211 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v210);
								v212 = (((v161 as u64)) as *const u32).read_unaligned();
								v213 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v212);
								v214 = (((v102 as u64)) as *const u32).read_unaligned();
								v215 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v214);
								v217 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v218 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v175, v63, v217);
								v219 = i0140d62a4e725835(cx, fp.wrapping_add(27136), v175, splat64(v63 as u64), v138, splat64(v209 as u64), v211, v213, v215, v115, v141, v124, v164, 3u32, v218, v195);
								v222 = v219;
								break 'b22;
							} else {
								v222 = splat(v54 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v186 {
								v224 = (((v196 as u64)) as *const u32).read_unaligned();
								v225 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v224);
								v226 = (((v199 as u64)) as *const u32).read_unaligned();
								v227 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v226);
								v228 = (((v161 as u64)) as *const u32).read_unaligned();
								v229 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v228);
								v230 = (((v102 as u64)) as *const u32).read_unaligned();
								v231 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v230);
								v233 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v176, v63, v233);
								v235 = i0140d62a4e725835(cx, fp.wrapping_add(27136), v176, splat64(v63 as u64), v138, splat64(v225 as u64), v227, v229, v231, v115, v141, v124, v164, 3u32, v234, v195);
								v236 = bsl_r(v176, v235, v222);
								v239 = v236;
								break 'b25;
							} else {
								v239 = v222;
								break 'b25;
							}
						}
						v240 = add_r(v195, v239);
						(v242, v243) = (v169, v240);
						'l26: loop {
							v244 = any(&v242);
							if v244 {
								v248 = clt_r(v243, add_r(v195, v206));
								v249 = and_r(v242, v248);
								v250 = any(&v249);
								if v250 {
									i97c5af0c84e00913(cx, fp.wrapping_add(27136), v249, v194, v243);
									v254 = bic_r(v249, v168);
									v255 = any(&v254);
									if v255 {
										v258 = add_r(v243, splat(1u32 as u32));
										(v242, v243) = (v254, v258);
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

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34dd1f43507f3fcd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v169: i64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v232: R<1>;
	let mut v229: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v259: u64;
	let mut v260: u32;
	let mut v265: u32;
	let mut v268: u32;
	let mut v209: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v279: u32;
	let mut v212: u64;
	let mut v245: u32;
	let mut v271: u32;
	let mut v272: u32;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v321: u32;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v324: u32;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: u32;
	let mut v334: u32;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v348: u32;
	let mut v346: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: bool;
	let mut v370: u32;
	let mut v371: u32;
	let mut v377: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v601: u64;
	let mut v602: u64;
	let mut v411: R<1>;
	let mut v414: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: bool;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v471: u64;
	let mut v472: u64;
	let mut v473: u32;
	let mut v482: u32;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v529: R<1>;
	let mut v530: u32;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v489: u32;
	let mut v533: R<2>;
	let mut v535: u64;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v550: bool;
	let mut v593: u32;
	let mut v554: u32;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v564: u32;
	let mut v565: R<1>;
	let mut v567: R<2>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v582: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(8704);
	v76 = (fp as u64).wrapping_add(46592);
	ic086693179f2f1dc(cx, fp.wrapping_add(29696), v16, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(8704), 176);
	v80 = (l64(v79)[first(&v16) & 15] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = if762121b01fc084b(cx, fp.wrapping_add(29696), v16, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = id2ad57e00e046617(cx, fp.wrapping_add(29696), v16, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v73) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v16, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 15] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v157);
					if v106 {
						if v106 {
							v184 = v158.wrapping_add(328u64);
							v185 = (((v184 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v185 as u32)))) {
								v164 = 0u32;
								'l25: loop {
									'b32: {
										v169 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v170 = (v169 as u32);
										v171 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v105, 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v174 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v176 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v178 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v180 = (l64(v171)[first(&v105) & 15] as u64);
										v181 = i1d65ab002303f956(cx, fp.wrapping_add(31232), v105, v155, v170, 0u32, v180);
										if ((v181 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v181 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v200 = v155.wrapping_add(((v181.wrapping_add(8u32) as u64)));
												v201 = v155.wrapping_add(376u64);
												v202 = (((v201 as u64)) as *const u64).read_unaligned();
												(((v200 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
												(((v201 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v209 = v164.wrapping_add(1u32);
										if v106 {
											v212 = (((v184 as u64)) as *const u64).read_unaligned();
											if ((v209 < ((v212 as u32)))) {
												v164 = v209;
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v16);
				if v162 {
					'b31: {
						if v162 {
							(v222, v223, v224) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v229 = (((base_on(&v222, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v223)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v229 == 4294967295u32)) {
										v238 = orr_r(v224, v222);
										v241 = v238;
										break 'b41;
									} else {
										v241 = v224;
										break 'b41;
									}
								}
								v242 = bic_r(v222, v241);
								v243 = any(&v242);
								if v243 {
									v245 = v223.wrapping_add(1u32);
									if v243 {
										if ((v245 < 9u32)) {
											(v222, v223, v224) = (v242, v245, v241);
											continue 'l30;
										} else {
											v232 = v241;
											break 'b31;
										}
									} else {
										v232 = v241;
										break 'b31;
									}
								} else {
									v232 = v241;
									break 'b31;
								}
							}
						} else {
							v232 = v50;
							break 'b31;
						}
					}
					v233 = bic_r(v16, v232);
					v234 = any(&v233);
					if v234 {
						'b50: {
							v253 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v253 as u64) as *mut u8, 176);
							v255 = (((v93 as u64)) as *const u64).read_unaligned();
							v257 = icf4e1a1928d3c175(cx, fp.wrapping_add(36352), v233, v253, ((v255 as u32)));
							v259 = (((v257.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v260 = (v259 as u32);
							v265 = (((v147.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v260)) as u64))) as u64)) as *const u32).read_unaligned();
							v268 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v234 {
								if ((0u32 < v260)) {
									(v271, v272) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v273 = add_r(splat(v271 as u32), a30);
											v274 = clt_r(v273, splat(v260 as u32));
											v275 = v274;
											v276 = and_r(v233, v275);
											v277 = any(&v276);
											if v277 {
												v291 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v273), splat(0u32 as u32))));
												v294 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v276, v291), 1);
												v297 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v276, v155, (lo::<1, 2>(v294)));
												v299 = bsl_r(v276, ceq_r(v297, splat(4294967295u32 as u32)), v274);
												v302 = v299;
												break 'b63;
											} else {
												v302 = v274;
												break 'b63;
											}
										}
										v303 = v302;
										v304 = bic_r(v233, v303);
										v306 = i761eaf2154378788(cx, fp.wrapping_add(29696), v233, bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v307 = v272.wrapping_add(v306);
										if v234 {
											v309 = v271.wrapping_add(a31);
											if v234 {
												if ((v309 < v260)) {
													(v271, v272) = (v309, v307);
													continue 'l55;
												} else {
													v279 = v307;
													break 'b50;
												}
											} else {
												v279 = v307;
												break 'b50;
											}
										} else {
											v279 = v307;
											break 'b50;
										}
									}
								} else {
									v279 = 0u32;
									break 'b50;
								}
							} else {
								v279 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v280 = and_r(v233, v104);
							v281 = any(&v280);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v279);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v321 = (((v118 as u64)) as *const u32).read_unaligned();
							if v281 {
								v324 = if9ec517055c42799(cx, fp.wrapping_add(29696), v280, v155, v321);
								v325 = bsl_r(v280, splat(v324 as u32), splat(0u32 as u32));
								v328 = v325;
								break 'b68;
							} else {
								v328 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v328)[last(&v280)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v334 = (((v118 as u64)) as *const u32).read_unaligned();
							v336 = i4fd51acd4af05c4b(cx, fp.wrapping_add(29696), v233, v155, v321);
							v338 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v339 = (v338 as u32);
							if ((v339 == 0u32)) {
								v348 = 0u32;
								break 'b78;
							} else {
								v346 = (((v155.wrapping_add(((v339.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v348 = v346;
								break 'b78;
							}
						}
						'b81: {
							if ((v336 != v348)) {
								v352 = 32u32.wrapping_add(4u32.wrapping_mul(v336));
								v355 = v352;
								break 'b81;
							} else {
								v355 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v356 = v155.wrapping_add(352u64);
							v357 = (((v356 as u64)) as *const u64).read_unaligned();
							v358 = 384u64.wrapping_add(v357);
							v360 = v358.wrapping_add(((v355 as u64)));
							v361 = v321.wrapping_sub(v334);
							v362 = (v361 as u64);
							v366 = i413b360c1f28e939(cx, fp.wrapping_add(29696), v233, v101, 13u32, v360.wrapping_add(v362.wrapping_mul(((v268 as u64)))));
							if v366 {
								v370 = 1u32;
								break 'b84;
							} else {
								v370 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v371 = i369c4255b66f3e74(cx, fp.wrapping_add(29696), v233, v370, a30, a31, a27);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v371);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v377 = (((v118 as u64)) as *const u32).read_unaligned();
						if ((v377 == 0u32)) {
							return ;
						} else {
							if v234 {
								'b94: {
									if ((v355 != 0u32)) {
										i4d1cd55cf9408ee5(cx, fp.wrapping_add(29696), v233, v155, v336, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v389 = (((v356 as u64)) as *const u64).read_unaligned();
									v391 = 384u32.wrapping_add(((v389 as u32)));
									if v234 {
										if ((0u32 < v260)) {
											(v393, v394, v395) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v396 = add_r(splat(v393 as u32), a30);
													v397 = clt_r(v396, splat(v260 as u32));
													v398 = v397;
													v399 = and_r(v233, v398);
													v400 = any(&v399);
													if v400 {
														v411 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v396), splat(0u32 as u32))));
														v414 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v399, v411), 1);
														v417 = bsl_r(v399, (lo::<1, 2>(v414)), splat(0u32 as u32));
														v418 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v399, v155, v417);
														v419 = bsl_r(v399, v418, splat(4294967295u32 as u32));
														v421 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v396));
														v424 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v399, v421), 1);
														v425 = bsl_r(v399, v424, splat(0u32 as u32));
														(v428, v429, v430) = (v419, v425, v417);
														break 'b107;
													} else {
														(v428, v429, v430) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v433 = and_r(v397, ceq_r(v428, splat(4294967295u32 as u32)));
													v434 = bic_r(v233, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = (fp as u64).wrapping_add(26624);
													v437 = (fp as u64).wrapping_add(32768);
													i9098b59116e3a2de(cx, fp.wrapping_add(29696), v233, v435, a30, a31, a27, v436.wrapping_sub(v437));
													v440 = (fp as u64).wrapping_add(27136);
													i9098b59116e3a2de(cx, fp.wrapping_add(29696), v233, v429, a30, a31, a27, v440.wrapping_sub(v437));
													v444 = clt_r(v394, splat(v334 as u32));
													v445 = and_r(v233, v444);
													v446 = bic_r(v233, v444);
													v447 = sub_r(splat(v334 as u32), v394);
													v448 = fla((fp as u64).wrapping_add(26628), 8);
													v449 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v451 = clt_r(v447, v449);
													v452 = bic_r(v445, v451);
													v453 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v455 = bsl_r(v446, splat(0u32 as u32), bsl_r(v452, v453, v447));
													if v281 {
														(v461, v462) = (v280, 0u32);
														'l110: loop {
															v463 = any(&v461);
															if v463 {
																v466 = clt_r(splat(v462 as u32), v455);
																v467 = and_r(v461, v466);
																v468 = any(&v467);
																if v468 {
																	v471 = v155.wrapping_add(376u64);
																	v472 = (((v471 as u64)) as *const u64).read_unaligned();
																	v473 = (v472 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v462) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v473);
																	v482 = (((v155.wrapping_add(((v473.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v471 as u64)) as *mut u64).write_unaligned(((v482 as u64)));
																	v485 = bic_r(v467, v232);
																	v486 = any(&v485);
																	if v486 {
																		v489 = v462.wrapping_add(1u32);
																		(v461, v462) = (v485, v489);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v400 {
														'b124: {
															v492 = fla((fp as u64).wrapping_add(26624), 8);
															v493 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v494 = add_r(v394, v493);
															v496 = cne_r(v428, splat(4294967295u32 as u32));
															v497 = bic_r(v399, v496);
															v499 = clt_r(v494, splat(v334 as u32));
															v500 = and_r(v497, v499);
															v501 = bic_r(v497, v499);
															v502 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v503 = add_r(splat(1u32 as u32), v502);
															v507 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v503.0[r], v500.0[r]) }]);
															v512 = bsl_r(v497, bsl_r(v501, add_r(splat(v391 as u32), mul_r(sub_r(v494, splat(v334 as u32)), splat(v268 as u32))), v507), v428);
															v513 = fla((fp as u64).wrapping_add(27136), 8);
															v514 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v515 = add_r(v395, v514);
															v516 = add_r(v512, splat(4u32 as u32));
															{ let i = words1(v516); stj_u32(v399, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v400 {
																(v529, v530) = (v399, 0u32);
																'l123: loop {
																	v533 = add64(add64(splat64(v155 as u64), cat_w(v512, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v535 = (2u32.wrapping_mul(v530) as u64);
																	{ let i = words1(v512); stj_u16(v529, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v535 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v538 = bic_r(v529, v232);
																	v539 = any(&v538);
																	if v539 {
																		v554 = v530.wrapping_add(1u32);
																		if v539 {
																			if ((v554 < 4u32)) {
																				(v529, v530) = (v538, v554);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v541 = bic_r(v399, v232);
															v542 = add_r(v512, splat(24u32 as u32));
															{ let i = words1(v542); stj_u32(v541, splat(9u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v546 = add_r(v512, splat(28u32 as u32));
															{ let i = words1(v546); stj_u32(v541, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v550 = any(&v541);
															if v550 {
																v562 = 0u32;
																'l135: loop {
																	v563 = add_r(v512, splat(32u32 as u32));
																	v564 = 4u32.wrapping_mul(v562);
																	v565 = add_r(v563, splat(v564 as u32));
																	v567 = add64(splat64(v155 as u64), cat_w(v565, R([vdupq_n_u32(0); 1])));
																	v569 = ibbfd490972229234(cx, fp.wrapping_add(29696), v541, v147, v260, v265, add_r(v515, v429), v562);
																	v570 = ibbfd490972229234(cx, fp.wrapping_add(29696), v541, v147, v260, v265, v515, v562);
																	{ let i = words1(v565); stj_u32(v541, sub_r(v569, v570), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v550 {
																		v582 = v562.wrapping_add(1u32);
																		if v550 {
																			if ((v582 < 9u32)) {
																				v562 = v582;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words1(v512); stj_u32(v541, v430, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v577 = and_r(v541, v433);
														v578 = any(&v577);
														if v578 {
															i651d50547d935c90(cx, fp.wrapping_add(29696), v577, v155, v512);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v522 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v523 = add_r(v394, v522);
												v524 = fla((fp as u64).wrapping_add(27140), 8);
												v525 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v526 = add_r(v395, v525);
												if v234 {
													v593 = v393.wrapping_add(a31);
													if v234 {
														if ((v593 < v260)) {
															(v393, v394, v395) = (v593, v523, v526);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v281 {
									v601 = v155.wrapping_add(368u64);
									v602 = (((v601 as u64)) as *const u64).read_unaligned();
									(((v601 as u64)) as *mut u64).write_unaligned(v602.wrapping_add(((v321 as u64))));
									if ((v321 > v334)) {
										(((v356 as u64)) as *mut u64).write_unaligned(((v391.wrapping_add(v361.wrapping_mul(v268)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34f62d4f2aae5844(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v27 = clt_r(a4, a3);
		v28 = and_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v31 = fla((fp as u64).wrapping_add(1280), 32);
			v33 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v28);
			v34 = fla((fp as u64).wrapping_add(2304), 24);
			v35 = (l64(v33)[first(&v28) & 15] as u64);
			v36 = (fp as u64).wrapping_add(2304);
			v37 = (fp as u64).wrapping_add(11264);
			ibb040642fb02d1f6(cx, fp.wrapping_add(8704), v28, v35, a4, v36.wrapping_sub(v37));
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v28, 24);
			v41 = fla((fp as u64).wrapping_add(7680), 32);
			v42 = add64(splat64(a5 as u64), v41);
			v43 = add64(v42, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v28, 24);
			stj_u8(v28, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v28, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v28, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v54 = v28;
			break 'b3;
		} else {
			v54 = v12;
			break 'b3;
		}
	}
	v55 = bic_r(v4, v54);
	v56 = any(&v55);
	if v56 {
		'b8: {
			v58 = sub_r(a4, a3);
			v60 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v62 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v64 = ceq_r(v58, splat(0u32 as u32));
			v65 = and_r(v55, v64);
			v66 = any(&v65);
			if v66 {
				v69 = fla((fp as u64).wrapping_add(1280), 32);
				v70 = 328u32.wrapping_add(v60);
				v71 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v65, 24);
				stj_u64(v65, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v74 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v65, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v76 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v65, splat(v70 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v78 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v65, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v80 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v65, 24);
				v82 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v65, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v65, 24);
				v85 = bsl_r(v65, splat(320u32 as u32), splat(4294967295u32 as u32));
				v86 = fla((fp as u64).wrapping_add(7680), 32);
				v87 = add64(splat64(a5 as u64), v86);
				v88 = add64(v87, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v65, 24);
				stj_u8(v65, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v65, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v65, v85, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v97 = orr_r(v54, v65);
				(v100, v101) = (v97, v85);
				break 'b8;
			} else {
				(v100, v101) = (v54, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v102 = bic_r(v55, v100);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v106 = ceq_r(v58, splat(1u32 as u32));
				v107 = and_r(v102, v106);
				v108 = any(&v107);
				if v108 {
					v111 = fla((fp as u64).wrapping_add(1280), 32);
					v112 = 328u32.wrapping_add(v60);
					v113 = v112.wrapping_add(v62);
					v114 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v107, 24);
					stj_u64(v107, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v107, splat(v112 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v119 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v107, splat(v113 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v123 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v107, 24);
					v125 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v107, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v107, 24);
					v128 = bsl_r(v107, splat(324u32 as u32), v101);
					v129 = fla((fp as u64).wrapping_add(7680), 32);
					v130 = add64(splat64(a5 as u64), v129);
					v131 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v107, 24);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v107, v128, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v140 = orr_r(v100, v107);
					v143 = v140;
					break 'b13;
				} else {
					v143 = v100;
					break 'b13;
				}
			}
			v144 = bic_r(v102, v143);
			v145 = any(&v144);
			if v145 {
				'b18: {
					v147 = sub_r(v58, splat(2u32 as u32));
					v148 = R([{ let r = 0usize; vshlq_u32(v147.0[r], vdupq_n_s32(-1)) }]);
					v150 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v148));
					v151 = and_r(v147, splat(1));
					v153 = add_r(v150, mul_r(splat(4u32 as u32), v151));
					v156 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v144, v153), 1);
					v157 = ceq_r(v151, splat(1u32 as u32));
					v158 = v157;
					v159 = bic_r(v144, v158);
					v161 = add_r(v150, bsl_r(v159, splat(0u32 as u32), splat(4u32 as u32)));
					v162 = ceq_r(v156, splat(4294967295u32 as u32));
					v163 = and_r(v162, splat(1));
					v168 = cne_r(bsl_r(v159, and_r(orr_r(v162, ceq_r(v156, splat(4294967294u32 as u32))), splat(1)), v163), R([vdupq_n_u32(0); 1]));
					v170 = ceq_r(v168, R([vdupq_n_u32(0); 1]));
					v171 = and_r(v144, v170);
					v172 = any(&v171);
					if v172 {
						v175 = fla((fp as u64).wrapping_add(1280), 32);
						v176 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v171, 24);
						stj_u64(v171, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v179 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v171, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v181 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v171, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v183 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v171, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v185 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v171, 24);
						v187 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(9472), &v171, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v171, 24);
						v190 = fla((fp as u64).wrapping_add(7680), 32);
						v191 = add64(splat64(a5 as u64), v190);
						v192 = add64(v191, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v171, 24);
						stj_u8(v171, and_r(v168, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v171, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v171, v161, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v201 = orr_r(v143, v171);
						v204 = v201;
						break 'b18;
					} else {
						v204 = v143;
						break 'b18;
					}
				}
				v205 = bic_r(v144, v204);
				v206 = any(&v205);
				if v206 {
					'b23: {
						v208 = fla((fp as u64).wrapping_add(3840), 56);
						v209 = fla((fp as u64).wrapping_add(5632), 56);
						v210 = (l64(a0)[first(&v205) & 15] as u64);
						v212 = eq64(a0, splat64(v210 as u64));
						v213 = bic_r(v205, v212);
						v214 = any(&v213);
						if v214 {
							v217 = (fp as u64).wrapping_add(5632);
							v218 = (fp as u64).wrapping_add(12288);
							i50b95e17f4b8826a(cx, fp.wrapping_add(8704), v205, a0, v148, v217.wrapping_sub(v218));
							break 'b23;
						} else {
							v222 = (fp as u64).wrapping_add(5632);
							v223 = (fp as u64).wrapping_add(12288);
							if4a75f525aa815f5(cx, fp.wrapping_add(8704), v205, v210, v148, v222.wrapping_sub(v223));
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v205, 56);
					v228 = and_r(v205, v158);
					v229 = bic_r(v205, v158);
					v230 = fla((fp as u64).wrapping_add(3890), 56);
					v231 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v232 = and_r(v231, splat(1));
					v233 = fla((fp as u64).wrapping_add(3888), 56);
					v234 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v237 = cne_r(bsl_r(v229, and_r(v234, splat(1)), v232), R([vdupq_n_u32(0); 1]));
					v238 = orr_r(v157, v162);
					v239 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v229, v208, add64(v208, splat64(24u64 as u64)))), &v205, 24);
					v243 = fla((fp as u64).wrapping_add(7680), 32);
					v244 = add64(splat64(a5 as u64), v243);
					v245 = add64(v244, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v205, 24);
					stj_u8(v205, and_r(v237, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v205, and_r(v238, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v205, v161, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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
	} else {
		return ;
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353834ba33c0eb90(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v21: R<1>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v184: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v179: bool;
	let mut v190: u64;
	let mut v192: u32;
	let mut v197: u32;
	let mut v241: bool;
	let mut v204: u32;
	let mut v247: bool;
	let mut v214: u32;
	let mut v222: u32;
	let mut v253: bool;
	let mut v231: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v270: u64;
	v21 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(39936);
	ic086693179f2f1dc(cx, fp.wrapping_add(23040), v21, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v21) & 15] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = if762121b01fc084b(cx, fp.wrapping_add(23040), v21, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = id2ad57e00e046617(cx, fp.wrapping_add(23040), v21, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(16u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v21, v121);
			v123 = bic_r(v21, v122);
			v124 = any(&v123);
			if v124 {
				v127 = cne_r(v114, splat(0u32 as u32));
				v128 = and_r(v123, v127);
				v129 = orr_r(v122, v128);
				v130 = bic_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b16: {
						v135 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v135);
						v138 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v138 != 0u32)) {
							'b17: {
								(((v136.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
								v154 = v136.wrapping_add(352u64);
								v156 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v156 != 0u32)) {
									v184 = 1u32;
									break 'b17;
								} else {
									v184 = 0u32;
									break 'b17;
								}
							}
							'b24: {
								(((v154 as u64)) as *mut u32).write_unaligned(v184);
								(((v136.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v190 = v136.wrapping_add(364u64);
								v192 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v192 == 1u32)) {
									v197 = 0u32;
									break 'b24;
								} else {
									v197 = 1u32;
									break 'b24;
								}
							}
							'b32: {
								(((v190 as u64)) as *mut u32).write_unaligned(v197);
								(((v136.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v131 {
									v204 = 0u32;
									'l31: loop {
										(((v136.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v204)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v131 {
											v214 = v204.wrapping_add(1u32);
											if v131 {
												if ((v214 < 16u32)) {
													v204 = v214;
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
							if v131 {
								v222 = 0u32;
								'l43: loop {
									(((v136.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v131 {
										v231 = v222.wrapping_add(1u32);
										if v131 {
											if ((v231 < 8u32)) {
												v222 = v231;
												continue 'l43;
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
						} else {
							break 'b16;
						}
					}
					v161 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v161);
					v164 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v167 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v166);
					v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v170 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v169);
					v171 = i198fe9e806c60ef8(cx, fp.wrapping_add(23040), v130, v162, v167, v136, v170, v164);
					v173 = (((v162.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v174 = 4u32.wrapping_add(v173);
					v179 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v174).wrapping_mul(v171)) as u64)));
					if ((!v179)) {
						return ;
					} else {
						if v131 {
							v241 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 4u32, 384u64);
							if ((!v241)) {
								return ;
							} else {
								if v131 {
									v247 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 6u32, 384u64);
									if ((!v247)) {
										return ;
									} else {
										if v131 {
											v253 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 7u32, 328u64);
											if ((!v253)) {
												return ;
											} else {
												if v131 {
													v260 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v261 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v260);
													v263 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v264 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v263);
													v266 = (((v88.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v267 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v266);
													v269 = (((v88.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v270 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v269);
													(((v261.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v171);
													(((v261.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v264.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v267.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v267.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i354a1a284628e55f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i357313f143dab8fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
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
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v73 = i4a32b83d0df66435(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(16 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i7909830c8ea7eb38(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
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
									v104 = fla((fp as u64).wrapping_add(10496), 48);
									i9dc82b180ae382d2(cx, fp.wrapping_add(27136), v100, a0, a1, splat(v29 as u32), v103, v104);
									v107 = ld_u64(((fp as u64).wrapping_add(10496).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(44u64)) as *const u8, iota(0), 48);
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
											v124 = ie816619f9a6977e6(cx, fp.wrapping_add(14336), v118, v104, v122, v123);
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
												v145 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(15872), v135, shr64(v142, (16u64 as u32) % 64), v143);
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

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3599846889776303(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3618b0345a45211f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3643fac84770aaf7(cx: Cx) {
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
	i9c22a8fa762ba3f5(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i364d929fd64a2c4f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v5, v55);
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
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v98, v48, v102);
				id6dba1216e557066(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3656a1ed2fadc472(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
										i83ee3fcd87a51726(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										ife9c4f19459aa930(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = ieb39edfc00e0012d(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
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

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3672ea096e0ad785(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i922f5364bad5fde4(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i367eb4a41a6a0acc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u64) {
	let mut v0: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v26 = add64(v24, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369c4255b66f3e74(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(15));
		v11 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
		v12 = a2.checked_div(16u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(v17 as u32), v11, v20); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r]) }]);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r]) }]);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(16u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36eb1334d1e3747b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v5 = i3b09093d76825c07(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			ife9c4f19459aa930(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = ic0bec5de8be05445(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36fb50211fde5405(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i68222e4c17e4ecbf(cx, fp.wrapping_add(2560), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3702e24d8842fbd2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v14 = lda_u32(add64(a0, splat64(24u64 as u64)), v0);
		v16 = cne_r(v14, splat(0u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add64(a0, splat64(32u64 as u64));
			v23 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v25 = lda_u32(add64(a0, splat64(20u64 as u64)), v17);
			v30 = lda_u32_o(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v17);
			v31 = ie2c2e78657ff1e06(cx, fp.wrapping_add(9216), v17, v21, v30, a2);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v18);
		if v35 {
			v37 = lda_u64(a0, v18);
			v39 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
			v41 = i1b83606d16d627f7(cx, fp.wrapping_add(10752), v18, v37, add_r(v39, splat(40u32 as u32)), a1, a2);
			v43 = bsl_w(v18, v41, v34);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v34;
			break 'b6;
		}
	}
	return v46;
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37183ff6f987171f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v56: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 15] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v39 = (fp as u64).wrapping_add(6656);
							v40 = (fp as u64).wrapping_add(18432);
							i83ee3fcd87a51726(cx, fp.wrapping_add(9728), v22, a0, v12, v39.wrapping_sub(v40));
							break 'b9;
						} else {
							v44 = (fp as u64).wrapping_add(6656);
							v45 = (fp as u64).wrapping_add(18432);
							ife9c4f19459aa930(cx, fp.wrapping_add(9728), v22, v32, v12, v44.wrapping_sub(v45));
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v56 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v56, v27);
						continue 'l1;
					} else {
						v16 = v27;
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
		return v16;
	}
}

