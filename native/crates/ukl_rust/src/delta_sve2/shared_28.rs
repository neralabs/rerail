//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5d0b065aa3eb8cf5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<4>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	i9c8e94a77e689ade(cx, fp.wrapping_add(65536), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(65536), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(65536), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(85504);
					i9ed72104f9283721(cx, fp.wrapping_add(65536), v106, v56, v71, v74, false, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 7] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					i38313b6d2cd22a0f(cx, fp.wrapping_add(65536), v106, v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 7] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v130);
					v133 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					ib9499d5681ff19f1(cx, fp.wrapping_add(65536), v106, v134, v109, v139, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(38144), 104);
					v145 = (l64(v144)[first(&v106) & 7] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v148 = (((v135 as u64)) as *const u64).read_unaligned();
					v150 = (((v148.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v97, splat(v150 as u32));
					v153 = and_r(v106, v152);
					v154 = any(&v153);
					if v154 {
						i222b8bc74cf7b187(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						i053aaa0a443ac5c5(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					i617a369256cc3906(cx, fp.wrapping_add(65536), v106, v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 7] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					i617a369256cc3906(cx, fp.wrapping_add(65536), v106, v109, v169.wrapping_sub(v162));
					v172 = fla((fp as u64).wrapping_add(45568), 20);
					v173 = (l64(v172)[first(&v106) & 7] as u64);
					core::ptr::copy((v173 as u64) as *const u8, (v169 as u64) as *mut u8, 20);
					v176 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v177 = v168.wrapping_add(v176);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v179 = (((v135 as u64)) as *const u64).read_unaligned();
					v181 = (((v179.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v184 = clt_r(v97, splat(v177.wrapping_mul(v181) as u32));
					v185 = and_r(v106, v184);
					v186 = any(&v185);
					if v186 {
						v188 = (fp as u64).wrapping_add(46336);
						v189 = (fp as u64).wrapping_add(90624);
						ie56186a2b7da61d0(cx, fp.wrapping_add(65536), v185, v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 7] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						i2d15933702d8e9c6(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(65536), v106, v117);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v200 = (((v135 as u64)) as *const u64).read_unaligned();
					v202 = (((v200.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v205 = v202.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v107 {
						if ((1u32 < v205)) {
							v207 = 1u32;
							'l21: loop {
								v208 = v207.wrapping_mul(2u32);
								if v107 {
									if ((v208 < v205)) {
										v207 = v208;
										continue 'l21;
									} else {
										v210 = v208;
										break 'b20;
									}
								} else {
									v210 = v208;
									break 'b20;
								}
							}
						} else {
							v210 = 1u32;
							break 'b20;
						}
					} else {
						v210 = 1u32;
						break 'b20;
					}
				}
				v213 = clt_r(v97, splat(v198.wrapping_mul(v210) as u32));
				v214 = and_r(v106, v213);
				v215 = any(&v214);
				if v215 {
					v227 = (fp as u64).wrapping_add(55552);
					v228 = (fp as u64).wrapping_add(90624);
					ie56186a2b7da61d0(cx, fp.wrapping_add(65536), v214, v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 7] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					i46524ff140165d90(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5d4641cbde141291(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v376: bool;
	let mut v308: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v395: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v401: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v410: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v543: R<2>;
	let mut v333: u32;
	let mut v356: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v441: bool;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v458: u64;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v456: bool;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v541: R<2>;
	let mut v482: u64;
	let mut v484: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v493: R<2>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(50688);
	i9c8e94a77e689ade(cx, fp.wrapping_add(33792), v17, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(7936), 176);
	v76 = (l64(v75)[first(&v17) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = ifdfb7ef6cf0b2619(cx, fp.wrapping_add(33792), v17, a3, a27);
	v80 = ceq_r(v78, splat(4294967295u32 as u32));
	v81 = and_r(v17, v80);
	v82 = bic_r(v17, v81);
	v83 = any(&v82);
	if v83 {
		v85 = (words2(v78)[first(&v82) & 7] as u32);
		v86 = ic93f8619d93b61f5(cx, fp.wrapping_add(33792), v82, a3, v85);
		v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v82);
		v89 = mul_r(v78, v88);
		v92 = add64(splat64(a1 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v82);
		v95 = mul_r(v78, v94);
		v97 = add64(splat64(a2 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
		v101 = mul_r(v78, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v104 = add64(splat64(a4 as u64), v103);
		v105 = add64(splat64(a5 as u64), v103);
		v107 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v101.0[r], v82.0[r]); r += 1; } R(_o) };
		v108 = cne_r(v107, splat(0u32 as u32));
		v109 = v108;
		v110 = bic_r(v82, v109);
		v112 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v101.0[r], v110.0[r]); r += 1; } R(_o) };
		v115 = orr_r(v108, cne_r(v112, splat(0u32 as u32)));
		v116 = and_r(v82, v115);
		v117 = orr_r(v81, v116);
		v118 = bic_r(v82, v117);
		v119 = any(&v118);
		if v119 {
			v124 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
			v125 = lda_u32(a3, v118);
			v130 = lda_u32_o(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v125), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v118);
			v132 = cge_r(v124, v130);
			v133 = and_r(v118, v132);
			v134 = orr_r(v117, v133);
			v135 = bic_r(v118, v134);
			v136 = any(&v135);
			if v136 {
				v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v141 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v140);
				v143 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v144 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v143);
				v146 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v147 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v146);
				v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v150 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v149);
				v152 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v153 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v152);
				v155 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v156 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v155);
				v157 = add64(v153, splat64(324u64 as u64));
				v158 = lda_u32(v157, v135);
				v165 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v135);
				v168 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v169 = and_r(v135, v168);
				v170 = orr_r(v134, v169);
				v171 = bic_r(v135, v170);
				v172 = any(&v171);
				if v172 {
					'b11: {
						v175 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v171, v95), 1);
						v177 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v171, v95), 1);
						v178 = (words2(v175)[first(&v171) & 7] as u32);
						v179 = ic705dfdcf67fdde9(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
						v180 = lda_u32(v157, v171);
						v187 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v124), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
						v188 = i15af50fa3127a620(cx, fp.wrapping_add(33792), v171, v141, v187, v175);
						v189 = add64(v156, splat64(320u64 as u64));
						v190 = lda_u32(v189, v171);
						v191 = sub_r(v190, splat(1u32 as u32));
						v193 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v194 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v193);
						v196 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v197 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v196);
						v199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v200 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v199);
						v201 = fla((fp as u64).wrapping_add(22784), 56);
						v202 = (l64(v194)[first(&v171) & 7] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v171, v204);
						v206 = (l64(v197)[first(&v171) & 7] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v171, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v171) & 7] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v171, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v92)[first(&v171) & 7] as u64);
							v220 = (words2(v177)[first(&v171) & 7] as u32);
							v221 = (fp as u64).wrapping_add(22784);
							v222 = (fp as u64).wrapping_add(37376);
							i41bf0eb8fe6d0836(cx, fp.wrapping_add(33792), v171, v219, v194, v197, 5u32, v220, 2u32, v200, v221.wrapping_sub(v222));
							break 'b11;
						} else {
							v226 = (l64(v92)[first(&v171) & 7] as u64);
							v227 = (words2(v177)[first(&v171) & 7] as u32);
							v228 = (fp as u64).wrapping_add(22784);
							v229 = (fp as u64).wrapping_add(37376);
							i1c573199502ecbeb(cx, fp.wrapping_add(33792), v171, v226, v202, v206, 5u32, v227, 2u32, v211, v228.wrapping_sub(v229));
							break 'b11;
						}
					}
					v234 = ld_u32(((fp as u64).wrapping_add(22784).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v235 = lda_u32(v157, v171);
					v242 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v235, v124), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
					v243 = v242;
					v244 = i5a47d9cbee868f34(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
					v245 = cne_r(v244, splat(4294967295u32 as u32));
					v246 = (words2(v177)[first(&v171) & 7] as u32);
					v247 = i67da7a9336211add(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178, v246);
					v248 = i46266d4bbb12e197(cx, fp.wrapping_add(33792), v171, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247);
					v249 = and_r(v248, v191);
					(v251, v252, v253, v254, v255) = (v171, 0u32, v249, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v256 = any(&v251);
							if v256 {
								v262 = cle_r(splat(v252 as u32), v191);
								v263 = and_r(v251, v262);
								v264 = any(&v263);
								if v264 {
									'b22: {
										v267 = add64(v156, splat64(384u64 as u64));
										v270 = add64(v267, cat_w(mul_r(splat(16u32 as u32), v253), R([vdupq_n_u32(0); 2])));
										v271 = { let mut b = bits(&v263); let mut o = [0; 8]; if b != 0 { let a = l64(v270);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v273 = ceq_r(v271, splat(0u32 as u32));
										v274 = and_r(v263, v273);
										v275 = any(&v274);
										if v275 {
											v279 = { let mut b = bits(&v274); let mut o = [0; 8]; if b != 0 { let a = l64(v270); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v124, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v280 = bsl_r(v274, v279, v271);
											v283 = v280;
											break 'b22;
										} else {
											v283 = v271;
											break 'b22;
										}
									}
									'b29: {
										v285 = ceq_r(v283, splat(0u32 as u32));
										v286 = and_r(v263, v285);
										v287 = any(&v286);
										if v287 {
											v289 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v254);
											v290 = lda_u32(v189, v286);
											v292 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v290));
											v294 = lda_u32(add64(v156, splat64(324u64 as u64)), v286);
											v297 = add_r(v292, mul_r(mul_r(splat(8u32 as u32), v294), v253));
											(v306, v307) = (v286, 0u32);
											'l28: loop {
												'b41: {
													v308 = any(&v306);
													if v308 {
														v316 = lda_u32(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v306);
														v318 = clt_r(splat(v307 as u32), v316);
														v319 = and_r(v306, v318);
														v320 = any(&v319);
														if v320 {
															v326 = add64(v156, cat_w(add_r(v297, splat(8u32.wrapping_mul(v307) as u32)), R([vdupq_n_u32(0); 2])));
															v327 = i24699b80ea12f07e(cx, fp.wrapping_add(33792), v319, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v307);
															sta_u64(v326, v319, v327);
															v329 = bic_r(v319, v170);
															v330 = any(&v329);
															if v330 {
																v333 = v307.wrapping_add(1u32);
																(v306, v307) = (v329, v333);
																continue 'l28;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v310 = bic_r(v286, v170);
												v311 = orr_r(v255, v310);
												(v300, v301) = (v311, v289);
												break 'b29;
											}
										} else {
											(v300, v301) = (v255, v254);
											break 'b29;
										}
									}
									'b42: {
										v302 = bic_r(v263, v300);
										v303 = bic_r(v302, v170);
										v304 = any(&v303);
										if v304 {
											v336 = sub_r(v283, splat(1u32 as u32));
											v337 = (words2(v175)[first(&v303) & 7] as u32);
											v338 = (words2(v177)[first(&v303) & 7] as u32);
											v339 = i88038c21971f93af(cx, fp.wrapping_add(33792), v303, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247, v336, v337, v338);
											v340 = v339;
											v341 = and_r(v303, v340);
											v342 = orr_r(v300, v341);
											v343 = bic_r(v303, v342);
											v344 = bic_r(v343, v170);
											v347 = bsl_r(v344, and_r(add_r(v253, splat(1u32 as u32)), v191), v253);
											(v350, v351) = (v342, v347);
											break 'b42;
										} else {
											(v350, v351) = (v300, v253);
											break 'b42;
										}
									}
									v352 = bic_r(v263, v350);
									v353 = bic_r(v352, v170);
									v354 = any(&v353);
									if v354 {
										v356 = v252.wrapping_add(1u32);
										(v251, v252, v253, v254, v255) = (v353, v356, v351, v301, v350);
										continue 'l12;
									} else {
										(v258, v259) = (v351, v301);
										break 'b17;
									}
								} else {
									(v258, v259) = (v253, v254);
									break 'b17;
								}
							} else {
								(v258, v259) = (v253, v254);
								break 'b17;
							}
						}
						if v172 {
							'b27: {
								v359 = v245;
								v360 = and_r(v171, v359);
								v361 = bic_r(v171, v359);
								v362 = any(&v360);
								if v362 {
									v365 = add64(v156, splat64(384u64 as u64));
									v370 = add64(v365, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
									{ let mut b = bits(&v360); if b != 0 { let a = l64(v370); let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									v375 = v259;
									break 'b27;
								} else {
									v375 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v376 = any(&v361);
								if v376 {
									'b43: {
										v378 = and_r(v247, splat(2147483647u32 as u32));
										v380 = add_r(mul_r(v177, splat(8u32 as u32)), v378);
										v382 = lda_u32_o(add64(v150, splat64(324u64 as u64)), v361);
										v388 = lda_u32_o(add64(v150, cat_w(add_r(add_r(v382, mul_r(splat(128u32 as u32), v380)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v361);
										v389 = cne_r(v388, splat(0u32 as u32));
										v390 = v389;
										v391 = and_r(v361, v390);
										v392 = any(&v391);
										if v392 {
											v401 = add64(v156, splat64(384u64 as u64));
											v406 = add64(v401, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
											v407 = iecfeb982f743b644(cx, fp.wrapping_add(33792), v391, splat64(v71 as u64), v141, v150, v201, v153, v124);
											{ let mut b = bits(&v391); if b != 0 { let a = l64(v406); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v407))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v414 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
									v415 = and_r(v361, v414);
									v416 = bic_r(v361, v414);
									v417 = bsl_r(v415, splat(if false { u32::MAX } else { 0 }), v375);
									v418 = any(&v416);
									if v418 {
										'b56: {
											v422 = and_r(v389, cne_r(v234, splat(0u32 as u32)));
											v423 = and_r(v416, v422);
											v424 = bic_r(v416, v422);
											v425 = any(&v423);
											if v425 {
												v428 = fla((fp as u64).wrapping_add(28416), 128);
												v429 = idd64ec13bd5f8861(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v428);
												v430 = i8c3922ade997188e(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v150, v201, v378, v428, v429);
												v432 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v433 = and_r(v423, v432);
												v434 = bic_r(v423, v432);
												v435 = ceq_r(v430, splat(0u32 as u32));
												v436 = bsl_r(v433, v435, v417);
												v437 = any(&v434);
												if v437 {
													'b63: {
														v443 = v435;
														v444 = and_r(v434, v443);
														v445 = bic_r(v434, v443);
														v446 = any(&v444);
														if v446 {
															'b66: {
																v449 = ceq_r(v179, splat(4294967295u32 as u32));
																v450 = v449;
																v451 = bic_r(v444, v450);
																v452 = any(&v451);
																if v452 {
																	v458 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v458 as u64) as *mut u8, 176);
																	v466 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v451);
																	v467 = ie873620c5e26244a(cx, fp.wrapping_add(41472), v451, splat64(v458 as u64), v156, v258, v429, v466);
																	v469 = bsl_r(v451, ceq_r(v467, splat(4294967295u32 as u32)), v449);
																	v472 = v469;
																	break 'b66;
																} else {
																	v472 = v449;
																	break 'b66;
																}
															}
															v473 = bsl_r(v444, v472, v436);
															v455 = v473;
															break 'b63;
														} else {
															v455 = v436;
															break 'b63;
														}
													}
													v456 = any(&v445);
													if v456 {
														'b72: {
															v476 = ceq_r(and_r(v430, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v477 = v476;
															v478 = and_r(v445, v477);
															v479 = any(&v478);
															if v479 {
																v482 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v482 as u64) as *mut u8, 176);
																v484 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v478, 56);
																v486 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v487 = fla((fp as u64).wrapping_add(39456), 56);
																v488 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v493 = lda_u32_o(add64(v486, mul64(cat_w(add_r(v488, v378), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v478);
																v494 = ie57194e366189d18(cx, fp.wrapping_add(41984), v478, v482, v493);
																v496 = sub_r(and_r(v430, splat(268435455u32 as u32)), splat(1u32 as u32));
																v498 = lda_u64_o(add64(v494, splat64(600u64 as u64)), v478);
																v504 = lda_u32_o(add64(v494, add64(v498, cat_w(mul_r(splat(4u32 as u32), v496), R([vdupq_n_u32(0); 2])))), v478);
																v506 = bsl_r(v478, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v476);
																v509 = v506;
																break 'b72;
															} else {
																v509 = v476;
																break 'b72;
															}
														}
														v510 = bsl_r(v445, v509, v455);
														v440 = v510;
														break 'b56;
													} else {
														v440 = v455;
														break 'b56;
													}
												} else {
													v440 = v436;
													break 'b56;
												}
											} else {
												v440 = v417;
												break 'b56;
											}
										}
										v441 = any(&v424);
										if v441 {
											'b69: {
												v512 = ceq_r(v179, splat(4294967295u32 as u32));
												v513 = v512;
												v514 = bic_r(v424, v513);
												v515 = any(&v514);
												if v515 {
													v521 = lda_u32_o(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v514);
													v522 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v522 as u64) as *mut u8, 176);
													v530 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v514);
													v531 = ie873620c5e26244a(cx, fp.wrapping_add(41472), v514, splat64(v522 as u64), v156, v258, v521, v530);
													v532 = cne_r(v531, splat(4294967295u32 as u32));
													v533 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
													v534 = and_r(v532, splat(1));
													v537 = bsl_r(v514, ceq_r(v534, and_r(v533, splat(1))), v512);
													v540 = v537;
													break 'b69;
												} else {
													v540 = v512;
													break 'b69;
												}
											}
											v541 = bsl_r(v424, v540, v440);
											v395 = v541;
											break 'b38;
										} else {
											v395 = v440;
											break 'b38;
										}
									} else {
										v395 = v417;
										break 'b38;
									}
								} else {
									v395 = v375;
									break 'b38;
								}
							}
							v397 = ceq_r(v395, R([vdupq_n_u32(0); 2]));
							v398 = and_r(v171, v397);
							v399 = any(&v398);
							if v399 {
								v543 = lda_u32(v157, v398);
								sta_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v543, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v398, splat(1879048191u32 as u32));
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
	} else {
		return ;
	}
}

/// `order_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5dceb77151df8276(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(47104);
	i9c8e94a77e689ade(cx, fp.wrapping_add(30208), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(30208), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(30208), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(24576), 144);
				v104 = (fp as u64).wrapping_add(24576);
				v105 = (fp as u64).wrapping_add(44544);
				ia6180065c933a007(cx, fp.wrapping_add(30208), v100, v50, v65, v68, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v111 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v113 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v100, v50, v113);
				v115 = v114.wrapping_add(352u64);
				(((v115 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v111, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v100)] as u64));
				v119 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v100) as u64 * 144)) as *const u32).read_unaligned();
				ic98336ae960e8ddb(cx, fp.wrapping_add(30208), v100, v114, v119);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `po_holds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5e100f3274b490e2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v51: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v22: R<2>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = id1ed4f08e78b8e17(cx, fp.wrapping_add(10752), v3, a0, a1, splat(a2 as u32));
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 4);
					v51 = (fp as u64).wrapping_add(9984);
					{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v27, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v27, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v33 = i385836b3575fb2e9(cx, fp.wrapping_add(10752), v27, a0, a1, splat(a2 as u32), v15, v51);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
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
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5e1533c7a583bc51(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `room_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5e72ed78d5069526(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i97f9860cc6d03b79(cx, fp.wrapping_add(3584), v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = add_r(v55, v54); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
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

/// `rr_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5e95c1103a3a9ee8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = i26e818860fd504d8(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = i26e818860fd504d8(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5e9f8b5a96e1ebbe(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i4da8236d3dc64b3f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5ec2b8f1a07d559e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5ef205a33750b25c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ie470cf37058f3b0d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f03b557e0a17bf3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f3dba2b2fda3893(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (fp as u64).wrapping_add(19968);
				v106 = (fp as u64).wrapping_add(58880);
				i6109f43b296b50a5(cx, fp.wrapping_add(38912), v101, v51, v66, v69, false, v105.wrapping_sub(v106));
				v110 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v66.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				v115 = (fp as u64).wrapping_add(35840);
				v116 = (fp as u64).wrapping_add(41984);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(38912), v101, v113, v110, v115.wrapping_sub(v116));
				v120 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v122 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v124 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v125 = (((v111 as u64)) as *const u32).read_unaligned();
				v126 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v125);
				v127 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v101) as u64 * 64)) as *const u32).read_unaligned();
				i610aaff779de7cab(cx, fp.wrapping_add(38912), v101, v104, v120, 12u32, v120, v127, v124, v110, v92);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f48be0d311f5e98(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i27f15abb2b41be45(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f6e90650a6c6626(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_krel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f8809048eb8bd54(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = cne_r(a2, splat(4294967295u32 as u32));
		v17 = and_r(v14, splat(if ((a3 < 64u32)) { u32::MAX } else { 0 }));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = add_r(a2, splat(2200u32 as u32));
		v21 = 8u32.wrapping_mul(a3);
		v22 = add_r(v20, splat(v21 as u32));
		v25 = ldg_u64_o(base_on(&v18, 0u64.wrapping_add((a1 as u64))), ix_on(v18, v22), 1);
		v26 = any(&v19);
		if v26 {
			v28 = i19bff0384550b6c3(cx, fp.wrapping_add(8704), v19, a0, v13, a4, 5u32);
			v29 = bsl_w(v19, v28, v25);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v25;
			break 'b3;
		}
	}
	return v32;
}

/// `ch_kkind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5faf58d215f411ae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = cne_r(a2, splat(4294967295u32 as u32));
		v17 = and_r(v14, clt_r(a3, splat(64u32 as u32)));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = add_r(a2, splat(1688u32 as u32));
		v22 = add_r(v20, mul_r(splat(8u32 as u32), a3));
		v25 = ldg_u64_o(base_on(&v18, 0u64.wrapping_add((a1 as u64))), ix_on(v18, v22), 1);
		v26 = any(&v19);
		if v26 {
			v28 = i19bff0384550b6c3(cx, fp.wrapping_add(8704), v19, a0, v13, a4, 4u32);
			v29 = bsl_w(v19, v28, v25);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v25;
			break 'b3;
		}
	}
	return v32;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5fc74eb4ad32d007(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	i8700638f15d95730(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i8b1c1eabb9d53f55(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i246713b663bf5553(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5fe90da4f40278c1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	if3cae8b433580da7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i600265dfe308eb6d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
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
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `killed_above`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i60405eb09dc1c95f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = i2e7d03c969e0f45f(cx, fp.wrapping_add(2048), v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = ie739bbc666c67366(cx, fp.wrapping_add(2048), v37, add64(a0, splat64((((v25 as u64)).wrapping_mul(80u64)) as u64)), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `intern_made_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i60467c726523d7c6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i2e56494a82ca7e92(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6047c1e16706af86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: u32;
	let mut v59: u32;
	let mut v66: R<2>;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: bool;
	let mut v81: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v71: R<2>;
	let mut v100: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v24 = v18.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a1)) as u64)));
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v30 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((v18.wrapping_add(((v30.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v24 as u64)) as *const u32).read_unaligned();
		v40 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v35)) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = v40.wrapping_add(48u32);
		v45 = (((v18.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v45)) {
			(v48, v49, v50, v51) = (v41, v7, 0u32, v17);
			'l3: loop {
				'b12: {
					'b9: {
						v55 = (((v18.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v59 = (((v18.wrapping_add(((v48.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v59.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v59 & 255u32)) == 255u32)) {
								'b13: {
									if ((v55 == v34)) {
										break 'b13;
									} else {
										v81 = i943bc8b79a839938(cx, fp.wrapping_add(3584), v3, a0, v55, v34, true);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v71 = orr_r(v49, v3);
								(v94, v95, v96) = (v71, v48, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((v18.wrapping_add(((v48.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = v48.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88))));
					(v94, v95, v96) = (v49, v92, v51);
					break 'b12;
				}
				v97 = bic_r(v3, v94);
				v98 = any(&v97);
				if v98 {
					v100 = v50.wrapping_add(1u32);
					if v98 {
						if ((v100 < v45)) {
							(v48, v49, v50, v51) = (v95, v94, v100, v96);
							continue 'l3;
						} else {
							(v64, v65) = (v94, v96);
							break 'b4;
						}
					} else {
						(v64, v65) = (v94, v96);
						break 'b4;
					}
				} else {
					(v64, v65) = (v94, v96);
					break 'b4;
				}
			}
		} else {
			(v64, v65) = (v7, v17);
			break 'b4;
		}
	}
	v66 = bic_r(v3, v64);
	return (if any(&v66) { false } else { v65 });
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i604a805c2aa214a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v1);
				v21 = lda_u32_o(add64(v18, cat_w(a2, R([vdupq_n_u32(0); 2]))), v1);
				v23 = ceq_r(v21, splat(2u32 as u32));
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v32 = lda_u64(v17, v24);
					v36 = lda_u32_o(add64(v32, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
					v37 = ia29e55402230ac20(cx, fp.wrapping_add(10240), v24, a0, a1, v36);
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = any(&v25);
			if v41 {
				v43 = lda_u64(v17, v25);
				v47 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
				v48 = cat_w(v47, R([vdupq_n_u32(0); 2]));
				v52 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
				v57 = bsl_w(v25, orr_r(v48, shl64(cat_w(v52, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v40);
				v30 = v57;
				break 'b5;
			} else {
				v30 = v40;
				break 'b5;
			}
		} else {
			v28 = i170192b05cbaed33(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i607ab1bba6c76c4c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i100d83ad96da7ae3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6095ad22454fe153(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i60a3b8f333ee1fa6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i0cb481c452b3aae3(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i0cb481c452b3aae3(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i60a70778ea56c0f8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

