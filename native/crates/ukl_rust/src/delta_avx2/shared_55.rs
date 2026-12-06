//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if105889608f1faca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v187: u64;
	let mut v190: u32;
	let mut v196: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(99840);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (cx.fp as u64).wrapping_add(19968);
					v106 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v67, v70, false);
					v108 = (cx.fp as u64).wrapping_add(102400);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (cx.fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v115);
					v117 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v116, v112);
					v119 = (cx.fp as u64).wrapping_add(86016);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v124);
					v126 = (cx.fp as u64).wrapping_add(37632);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v128);
					v130 = (cx.fp as u64).wrapping_add(82944);
					core::ptr::copy((v113 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
					v132 = (((v130 as u64)) as *const u64).read_unaligned();
					v134 = (((v132.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v135 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v129, v105, v134);
					v137 = (cx.fp as u64).wrapping_add(108544);
					core::ptr::copy((v137 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
					core::ptr::copy((v135 as u64) as *const u8, (v126 as u64) as *mut u8, 104);
					v141 = (((v135.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v135.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v144 = (cx.fp as u64).wrapping_add(82944);
					core::ptr::copy((v105 as u64) as *const u8, (v144 as u64) as *mut u8, 208);
					v146 = (cx.fp as u64).wrapping_add(83128);
					v147 = (((v146 as u64)) as *const u64).read_unaligned();
					v149 = (((v147.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v93, splat(v149.wrapping_add(8u32) as u32));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((cx.fp as u64).wrapping_add(44288), 280);
						i89d7bbafd1d0cea4(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v153, v105, v125);
						v159 = fla((cx.fp as u64).wrapping_add(107008), 280);
						cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(107008), &v153, 280);
						if9984674b2b2ed95(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v153, v125, splat64(v126 as u64), v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = (cx.fp as u64).wrapping_add(53248);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v105);
				v166 = (cx.fp as u64).wrapping_add(98304);
				core::ptr::copy((v166 as u64) as *const u8, (v164 as u64) as *mut u8, 216);
				v168 = (((v164 as u64)) as *const u32).read_unaligned();
				v169 = (cx.fp as u64).wrapping_add(60160);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v105);
				core::ptr::copy((v166 as u64) as *const u8, (v169 as u64) as *mut u8, 216);
				v173 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v174 = v168.wrapping_add(v173);
				core::ptr::copy((v113 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
				v176 = (((v130 as u64)) as *const u64).read_unaligned();
				v178 = (((v176.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v181 = clt_r(v93, splat(v174.wrapping_mul(v178) as u32));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					'b17: {
						v185 = (cx.fp as u64).wrapping_add(67072);
						ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v182, v105, v125);
						v187 = (cx.fp as u64).wrapping_add(119808);
						core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 472);
						v190 = (((v123.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						if ((v190 != 0u32)) {
							v196 = v143;
							break 'b17;
						} else {
							v196 = v141;
							break 'b17;
						}
					}
					id3936b8606d3b119(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v182, v125, v126, v185, v196, v93);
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

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if164694fc7b1475d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u32;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v183: R<2>;
	let mut v186: u64;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(100352);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = (cx.fp as u64).wrapping_add(19968);
					v108 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v55, v69, v72, true);
					v110 = (cx.fp as u64).wrapping_add(102912);
					core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
					v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v115 = (cx.fp as u64).wrapping_add(33280);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v55, v117);
					v119 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v118, v114);
					v121 = (cx.fp as u64).wrapping_add(86528);
					core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 64);
					core::ptr::copy((v119 as u64) as *const u8, (v115 as u64) as *mut u8, 64);
					v125 = (((v119.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v127 = (((v119.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v119.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v55, v130);
					v132 = (cx.fp as u64).wrapping_add(37632);
					v134 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v55, v134);
					v136 = (cx.fp as u64).wrapping_add(83456);
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v138 = (((v136 as u64)) as *const u64).read_unaligned();
					v140 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v141 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v104, v135, v107, v140);
					v143 = (cx.fp as u64).wrapping_add(109056);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
					core::ptr::copy((v141 as u64) as *const u8, (v132 as u64) as *mut u8, 104);
					v147 = (((v141.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v149 = (((v141.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v151 = (((v141.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v153 = (((v136 as u64)) as *const u64).read_unaligned();
					v155 = (((v153.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v157 = (((v125.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((v157 < v155)) {
						v163 = v155;
						break 'b12;
					} else {
						v163 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v165 = clt_r(v95, splat(v163 as u32));
					v166 = and_r(v104, v165);
					v167 = bic_r(v104, v165);
					v168 = any(&v166);
					if v168 {
						core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
						v171 = (((v136 as u64)) as *const u64).read_unaligned();
						v172 = (cx.fp as u64).wrapping_add(83480);
						v173 = (((v172 as u64)) as *const u32).read_unaligned();
						v174 = (cx.fp as u64).wrapping_add(83500);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = fla((cx.fp as u64).wrapping_add(86016), 16);
						stj_u64(v166, splat64(v171 as u64), |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v166, splat(v173 as u32), |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v166, splat(v175 as u32), |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v183 = fla((cx.fp as u64).wrapping_add(44544), 16);
						cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(86016), &v166, 16);
						core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
						v186 = (((v136 as u64)) as *const u64).read_unaligned();
						v188 = (((v186.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						i73c1df04ca3c07a6(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v166, v183, splat64(v125 as u64), 24u32, splat64(v125 as u64), v127, splat(v129 as u32), splat(v188 as u32), v95);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v192 = any(&v167);
				if v192 {
					v194 = (cx.fp as u64).wrapping_add(54016);
					ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v167, v107, v131);
					v196 = (cx.fp as u64).wrapping_add(120320);
					core::ptr::copy((v196 as u64) as *const u8, (v194 as u64) as *mut u8, 472);
					v198 = (cx.fp as u64).wrapping_add(45056);
					i088781d79775d1f5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v167, v132, v194, v131);
					v200 = (cx.fp as u64).wrapping_add(111104);
					core::ptr::copy((v200 as u64) as *const u8, (v198 as u64) as *mut u8, 280);
					v202 = (cx.fp as u64).wrapping_add(69120);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v167, v107);
					v204 = (cx.fp as u64).wrapping_add(98816);
					core::ptr::copy((v204 as u64) as *const u8, (v202 as u64) as *mut u8, 216);
					v206 = (((v202 as u64)) as *const u32).read_unaligned();
					v207 = (cx.fp as u64).wrapping_add(76032);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v167, v107);
					core::ptr::copy((v204 as u64) as *const u8, (v207 as u64) as *mut u8, 216);
					v211 = (((v207.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v212 = v206.wrapping_add(v211);
					core::ptr::copy((v115 as u64) as *const u8, (v136 as u64) as *mut u8, 64);
					v214 = (((v136 as u64)) as *const u64).read_unaligned();
					v216 = (((v214.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v217 = v212.wrapping_mul(v216);
					ibd21e638897c3f8c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v167, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, splat(v163 as u32)));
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

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1f8176fc39a66f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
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
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (cx.fp as u64).wrapping_add(9984);
				ic06946fa760e9f1d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, a2);
				v38 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 240);
				v40 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, v36);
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
					v76 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, v29);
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
				v107 = i2f7e5f082746742e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v15, a0, v29, v72.wrapping_add(v73));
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

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if205395949783bb0(cx: Cx) {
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
	i732688d26d120874(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if27933ba662ff539(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v36: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (cx.fp as u64).wrapping_add(7680);
			v16 = (cx.fp as u64).wrapping_add(7168);
			v17 = (cx.fp as u64).wrapping_add(7424);
			v18 = (cx.fp as u64).wrapping_add(10240);
			icc13932f57a37166(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v16, v17);
			v20 = (cx.fp as u64).wrapping_add(29184);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
			core::ptr::copy((v18 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a0, v10, v27);
				v29 = (cx.fp as u64).wrapping_add(19712);
				if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a0, v28);
				v31 = (cx.fp as u64).wrapping_add(31744);
				core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 80);
				v33 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, v29, v27, a2);
				v25 = v33;
				break 'b3;
			} else {
				v35 = (((v16 as u64)) as *const u32).read_unaligned();
				v36 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v15, v35, a2);
				v25 = v36;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if27d46399c9106bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if294bad9bd281b4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v187: u64;
	let mut v190: u32;
	let mut v196: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(99840);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (cx.fp as u64).wrapping_add(19968);
					v106 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v67, v70, true);
					v108 = (cx.fp as u64).wrapping_add(102400);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (cx.fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v115);
					v117 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v116, v112);
					v119 = (cx.fp as u64).wrapping_add(86016);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v124);
					v126 = (cx.fp as u64).wrapping_add(37632);
					v128 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v53, v128);
					v130 = (cx.fp as u64).wrapping_add(82944);
					core::ptr::copy((v113 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
					v132 = (((v130 as u64)) as *const u64).read_unaligned();
					v134 = (((v132.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v135 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v129, v105, v134);
					v137 = (cx.fp as u64).wrapping_add(108544);
					core::ptr::copy((v137 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
					core::ptr::copy((v135 as u64) as *const u8, (v126 as u64) as *mut u8, 104);
					v141 = (((v135.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v135.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v144 = (cx.fp as u64).wrapping_add(82944);
					core::ptr::copy((v105 as u64) as *const u8, (v144 as u64) as *mut u8, 208);
					v146 = (cx.fp as u64).wrapping_add(83128);
					v147 = (((v146 as u64)) as *const u64).read_unaligned();
					v149 = (((v147.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v93, splat(v149.wrapping_add(8u32) as u32));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((cx.fp as u64).wrapping_add(44288), 280);
						i89d7bbafd1d0cea4(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v153, v105, v125);
						v159 = fla((cx.fp as u64).wrapping_add(107008), 280);
						cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(107008), &v153, 280);
						if9984674b2b2ed95(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v153, v125, splat64(v126 as u64), v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = (cx.fp as u64).wrapping_add(53248);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v105);
				v166 = (cx.fp as u64).wrapping_add(98304);
				core::ptr::copy((v166 as u64) as *const u8, (v164 as u64) as *mut u8, 216);
				v168 = (((v164 as u64)) as *const u32).read_unaligned();
				v169 = (cx.fp as u64).wrapping_add(60160);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v102, v105);
				core::ptr::copy((v166 as u64) as *const u8, (v169 as u64) as *mut u8, 216);
				v173 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v174 = v168.wrapping_add(v173);
				core::ptr::copy((v113 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
				v176 = (((v130 as u64)) as *const u64).read_unaligned();
				v178 = (((v176.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v181 = clt_r(v93, splat(v174.wrapping_mul(v178) as u32));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					'b17: {
						v185 = (cx.fp as u64).wrapping_add(67072);
						ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v182, v105, v125);
						v187 = (cx.fp as u64).wrapping_add(119808);
						core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 472);
						v190 = (((v123.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						if ((v190 != 0u32)) {
							v196 = v143;
							break 'b17;
						} else {
							v196 = v141;
							break 'b17;
						}
					}
					id3936b8606d3b119(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v182, v125, v126, v185, v196, v93);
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

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bc19618c077277(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if30d4032965f8c8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v463: u64;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v289: bool;
	let mut v460: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v317: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v410: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v430: R<2>;
	let mut v431: i64;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v447: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i446d9206781476ac(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v49 = cne_r(and_r(v46, splat(65535u32 as u32)), splat(21u32 as u32));
		v50 = and_r(v1, v49);
		v51 = any(&v50);
		if v51 {
			sta_u32(a3, v50, a2);
			(v56, v57) = (v50, 4u32);
			break 'b3;
		} else {
			(v56, v57) = (v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v58 = bic_r(v1, v56);
		v59 = any(&v58);
		if v59 {
			v61 = add64(a0, splat64(8u64 as u64));
			v62 = lda_u64(v61, v58);
			v63 = add64(a0, splat64(32u64 as u64));
			v64 = lda_u64(v61, v58);
			v65 = i9c4994bac629c0de(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i446d9206781476ac(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
							v95 = bsl_r(v87, R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v72);
							v97 = ceq_r(v95, splat(26u32 as u32));
							v98 = and_r(v87, v97);
							v100 = ceq_r(v73, splat(0u32 as u32));
							v101 = and_r(v98, v100);
							v102 = bic_r(v98, v100);
							v104 = bsl_r(v102, v75, bsl_r(v101, v71, v74));
							v105 = bsl_r(v98, v104, v75);
							v107 = bsl_r(v98, add_r(v73, splat(1u32 as u32)), v73);
							v108 = bic_r(v87, v56);
							v109 = any(&v108);
							if v109 {
								v112 = i0a9e26e1ed56a8ff(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
								(v70, v71, v72, v73, v74, v75) = (v108, v112, v95, v107, v104, v105);
								continue 'l6;
							} else {
								(v78, v79) = (v107, v105);
								break 'b12;
							}
						} else {
							(v78, v79) = (v73, v75);
							break 'b12;
						}
					} else {
						(v78, v79) = (v73, v75);
						break 'b12;
					}
				}
				'b17: {
					v81 = cne_r(v78, splat(1u32 as u32));
					v82 = and_r(v58, v81);
					v83 = any(&v82);
					if v83 {
						sta_u32(a3, v82, a2);
						v116 = bsl_r(v82, splat(5u32 as u32), splat(v57 as u32));
						v117 = orr_r(v56, v82);
						(v120, v121) = (v117, v116);
						break 'b17;
					} else {
						(v120, v121) = (v56, splat(v57 as u32));
						break 'b17;
					}
				}
				v122 = bic_r(v58, v120);
				v123 = any(&v122);
				if v123 {
					'b22: {
						v125 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, a0, v79, 29u32);
						v127 = cne_r(v125, splat(4294967295u32 as u32));
						v128 = and_r(v122, v127);
						v129 = any(&v128);
						if v129 {
							sta_u32(a3, v128, v79);
							v133 = bsl_r(v128, splat(6u32 as u32), v121);
							v134 = orr_r(v120, v128);
							(v137, v138) = (v134, v133);
							break 'b22;
						} else {
							(v137, v138) = (v120, v121);
							break 'b22;
						}
					}
					v139 = bic_r(v122, v137);
					v140 = any(&v139);
					if v140 {
						'b27: {
							v142 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, a2, 28u32);
							v144 = cne_r(v142, splat(4294967295u32 as u32));
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								sta_u32(a3, v145, a2);
								v150 = bsl_r(v145, splat(7u32 as u32), v138);
								v151 = orr_r(v137, v145);
								(v154, v155) = (v151, v150);
								break 'b27;
							} else {
								(v154, v155) = (v137, v138);
								break 'b27;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = any(&v156);
						if v157 {
							v159 = fla((cx.fp as u64).wrapping_add(1792), 4);
							v463 = (cx.fp as u64).wrapping_add(1792);
							v160 = ib3736981cd787090(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, v79, v463, a3);
							v162 = cne_r(v160, splat(4294967295u32 as u32));
							v163 = and_r(v156, v162);
							v164 = bsl_r(v163, v160, v155);
							v165 = orr_r(v154, v163);
							v166 = bic_r(v156, v165);
							v167 = any(&v166);
							if v167 {
								'b34: {
									v170 = add64(a0, splat64(168u64 as u64));
									v171 = lda_u64(v170, v166);
									v172 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v173 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									iebb5464177731659(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a1, 0u32, v171, v172, v173, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v175 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a0, v79, 30u32);
									v177 = cne_r(v175, splat(4294967295u32 as u32));
									v178 = and_r(v166, v177);
									v179 = any(&v178);
									if v179 {
										v182 = i6595e74fbd831eca(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, a1, a2, splat((-1i64 as i32) as u32), v175, a3);
										v184 = cne_r(v182, splat(4294967295u32 as u32));
										v185 = and_r(v178, v184);
										v186 = bsl_r(v185, v182, v164);
										v187 = orr_r(v165, v185);
										(v190, v191) = (v187, v186);
										break 'b34;
									} else {
										(v190, v191) = (v165, v164);
										break 'b34;
									}
								}
								v192 = bic_r(v166, v190);
								v193 = any(&v192);
								if v193 {
									v195 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, a0, a2, 27u32);
									v197 = ceq_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v192, v197);
									v199 = bsl_r(v198, splat(4294967295u32 as u32), v191);
									v200 = orr_r(v190, v198);
									v201 = bic_r(v192, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = i446d9206781476ac(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v201, a0, v195);
											v208 = cne_r(and_r(v205, splat(65535u32 as u32)), splat(23u32 as u32));
											v209 = and_r(v201, v208);
											v210 = any(&v209);
											if v210 {
												sta_u32(a3, v209, v195);
												v214 = bsl_r(v209, splat(8u32 as u32), v199);
												v215 = orr_r(v200, v209);
												(v218, v219) = (v215, v214);
												break 'b41;
											} else {
												(v218, v219) = (v200, v199);
												break 'b41;
											}
										}
										v220 = bic_r(v201, v218);
										v221 = any(&v220);
										if v221 {
											v223 = lda_u64(v61, v220);
											v224 = lda_u64(v61, v220);
											v225 = i9c4994bac629c0de(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, v223, v63, v224, v195);
											(v228, v229, v230, v231, v232, v233, v234, v235) = (v220, v225, v218, splat(v8 as u32), splat((0i64 as i32) as u32), v219, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v236 = any(&v228);
													if v236 {
														v244 = cne_r(v229, splat(4294967295u32 as u32));
														v245 = and_r(v228, v244);
														v246 = any(&v245);
														if v246 {
															'b54: {
																v249 = i1bd02a1f7a2e7972(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v245, a0, v229);
																v251 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
																v252 = and_r(v245, v251);
																v253 = bic_r(v245, v252);
																v254 = bic_r(v253, v230);
																v255 = any(&v254);
																if v255 {
																	'b55: {
																		v258 = i446d9206781476ac(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v254, a0, v229);
																		v260 = bsl_r(v254, and_r(v258, splat(65535u32 as u32)), v231);
																		v262 = ceq_r(v260, splat(25u32 as u32));
																		v263 = and_r(v254, v262);
																		v264 = bic_r(v254, v262);
																		v265 = any(&v263);
																		if v265 {
																			v278 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																			v279 = i432a86c73609be43(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v263, a0, a1, a2, v232, v278, v229, a3);
																			v281 = cne_r(v279, splat(4294967295u32 as u32));
																			v282 = and_r(v263, v281);
																			v283 = bsl_r(v282, v279, v233);
																			v284 = orr_r(v230, v282);
																			(v287, v288) = (v283, v284);
																			break 'b55;
																		} else {
																			(v287, v288) = (v233, v230);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v289 = any(&v264);
																		if v289 {
																			'b65: {
																				v292 = ceq_r(v260, splat(26u32 as u32));
																				v293 = and_r(v264, v292);
																				v294 = bic_r(v264, v292);
																				v295 = any(&v293);
																				if v295 {
																					'b66: {
																						v307 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v229, 33u32);
																						v309 = ceq_r(v307, splat(4294967295u32 as u32));
																						v310 = and_r(v293, v309);
																						v311 = any(&v310);
																						if v311 {
																							sta_u32(a3, v310, v229);
																							v320 = bsl_r(v310, splat(9u32 as u32), v287);
																							v321 = orr_r(v288, v310);
																							(v324, v325) = (v321, v320);
																							break 'b66;
																						} else {
																							(v324, v325) = (v288, v287);
																							break 'b66;
																						}
																					}
																					v326 = bic_r(v293, v252);
																					v327 = bic_r(v326, v324);
																					v328 = any(&v327);
																					if v328 {
																						'b78: {
																							v330 = i446d9206781476ac(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v327, a0, v307);
																							v332 = bsl_r(v327, and_r(v330, splat(65535u32 as u32)), v234);
																							v334 = cne_r(v332, splat(25u32 as u32));
																							v335 = and_r(v327, v334);
																							v336 = any(&v335);
																							if v336 {
																								sta_u32(a3, v335, v307);
																								v340 = bsl_r(v335, splat(10u32 as u32), v325);
																								v341 = orr_r(v324, v335);
																								(v344, v345) = (v341, v340);
																								break 'b78;
																							} else {
																								(v344, v345) = (v324, v325);
																								break 'b78;
																							}
																						}
																						v346 = bic_r(v327, v252);
																						v347 = bic_r(v346, v344);
																						v348 = any(&v347);
																						if v348 {
																							v351 = lda_u64(add64(a0, splat64(184u64 as u64)), v347);
																							v352 = i432a86c73609be43(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v347, a0, a1, a2, v232, v351, v307, a3);
																							v354 = cne_r(v352, splat(4294967295u32 as u32));
																							v355 = and_r(v347, v354);
																							v356 = bsl_r(v355, v352, v345);
																							v357 = orr_r(v344, v355);
																							(v314, v315, v316) = (v356, v357, v332);
																							break 'b65;
																						} else {
																							(v314, v315, v316) = (v345, v344, v332);
																							break 'b65;
																						}
																					} else {
																						(v314, v315, v316) = (v325, v324, v234);
																						break 'b65;
																					}
																				} else {
																					(v314, v315, v316) = (v287, v288, v234);
																					break 'b65;
																				}
																			}
																			v317 = any(&v294);
																			if v317 {
																				'b77: {
																					v361 = ceq_r(v260, splat(27u32 as u32));
																					v362 = and_r(v294, v361);
																					v363 = bic_r(v294, v361);
																					v364 = any(&v362);
																					if v364 {
																						'b79: {
																							v367 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v362, a0, v229, 35u32);
																							v369 = ceq_r(v367, splat(4294967295u32 as u32));
																							v370 = and_r(v362, v369);
																							v371 = any(&v370);
																							if v371 {
																								sta_u32(a3, v370, v229);
																								v380 = bsl_r(v370, splat(11u32 as u32), v314);
																								v381 = orr_r(v315, v370);
																								(v384, v385) = (v381, v380);
																								break 'b79;
																							} else {
																								(v384, v385) = (v315, v314);
																								break 'b79;
																							}
																						}
																						v386 = bic_r(v362, v252);
																						v387 = bic_r(v386, v384);
																						v388 = any(&v387);
																						if v388 {
																							v390 = lda_u64(v170, v387);
																							v391 = sx64(v232);
																							v392 = ((-1i64 as i32) as i64);
																							v394 = lda_u64(add64(a0, splat64(192u64 as u64)), v387);
																							v395 = i0da2a24c3433b891(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v367);
																							iebb5464177731659(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a1, 1u32, v390, v172, v391, v392, v394, v395);
																							if v388 {
																								(v399, v400, v401, v402, v403) = (v387, 0u32, v235, v385, v384);
																								'l88: loop {
																									'b91: {
																										if ((v400 == 0u32)) {
																											v408 = bsl_r(v399, splat(34u32 as u32), v401);
																											v412 = v408;
																											break 'b91;
																										} else {
																											v410 = bsl_r(v399, splat(36u32 as u32), v401);
																											v412 = v410;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v413 = (words1(v412)[first(&v399) & 7] as u32);
																										v414 = if89c73eebccf9a0d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v399, a0, v229, v413);
																										v416 = ceq_r(v414, splat(4294967295u32 as u32));
																										v417 = and_r(v399, v416);
																										v418 = any(&v417);
																										if v418 {
																											sta_u32(a3, v417, v229);
																											v421 = bsl_r(v417, splat(12u32 as u32), v402);
																											v422 = orr_r(v403, v417);
																											(v425, v426) = (v422, v421);
																											break 'b94;
																										} else {
																											(v425, v426) = (v403, v402);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v427 = bic_r(v399, v425);
																										v428 = any(&v427);
																										if v428 {
																											v430 = lda_u64(v170, v427);
																											v431 = (v400 as i64);
																											iebb5464177731659(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a1, 2u32, v430, v172, v391, v392, splat64(v431 as u64), cat_w(v414, R([vdupq_n_u32(0); 1])));
																											v434 = i2e207ce10c806a99(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, a1, v414, a3);
																											v436 = cne_r(v434, splat(4294967295u32 as u32));
																											v437 = and_r(v427, v436);
																											v438 = bsl_r(v437, v434, v426);
																											v439 = orr_r(v425, v437);
																											(v442, v443) = (v439, v438);
																											break 'b97;
																										} else {
																											(v442, v443) = (v425, v426);
																											break 'b97;
																										}
																									}
																									v444 = bic_r(v399, v442);
																									v445 = any(&v444);
																									if v445 {
																										v447 = v400.wrapping_add(1u32);
																										if v445 {
																											if ((v447 < 2u32)) {
																												(v399, v400, v401, v402, v403) = (v444, v447, v412, v443, v442);
																												continue 'l88;
																											} else {
																												(v374, v375, v376) = (v443, v442, v412);
																												break 'b77;
																											}
																										} else {
																											(v374, v375, v376) = (v443, v442, v412);
																											break 'b77;
																										}
																									} else {
																										(v374, v375, v376) = (v443, v442, v412);
																										break 'b77;
																									}
																								}
																							} else {
																								(v374, v375, v376) = (v385, v384, v235);
																								break 'b77;
																							}
																						} else {
																							(v374, v375, v376) = (v385, v384, v235);
																							break 'b77;
																						}
																					} else {
																						(v374, v375, v376) = (v314, v315, v235);
																						break 'b77;
																					}
																				}
																				v377 = any(&v363);
																				if v377 {
																					sta_u32(a3, v363, v229);
																					v456 = bsl_r(v363, splat(13u32 as u32), v374);
																					v457 = orr_r(v375, v363);
																					(v298, v299, v300, v301) = (v457, v456, v316, v376);
																					break 'b62;
																				} else {
																					(v298, v299, v300, v301) = (v375, v374, v316, v376);
																					break 'b62;
																				}
																			} else {
																				(v298, v299, v300, v301) = (v315, v314, v316, v235);
																				break 'b62;
																			}
																		} else {
																			(v298, v299, v300, v301) = (v288, v287, v234, v235);
																			break 'b62;
																		}
																	}
																	v302 = bic_r(v254, v252);
																	v303 = bic_r(v302, v298);
																	v305 = bsl_r(v303, add_r(v232, splat((1i64 as i32) as u32)), v232);
																	(v268, v269, v270, v271, v272, v273) = (v298, v260, v305, v299, v300, v301);
																	break 'b54;
																} else {
																	(v268, v269, v270, v271, v272, v273) = (v230, v231, v232, v233, v234, v235);
																	break 'b54;
																}
															}
															v274 = bic_r(v245, v268);
															v275 = any(&v274);
															if v275 {
																v460 = i0a9e26e1ed56a8ff(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v274, a0, v195, v229);
																(v228, v229, v230, v231, v232, v233, v234, v235) = (v274, v460, v268, v269, v270, v271, v272, v273);
																continue 'l44;
															} else {
																(v238, v239) = (v268, v271);
																break 'b49;
															}
														} else {
															(v238, v239) = (v230, v233);
															break 'b49;
														}
													} else {
														(v238, v239) = (v230, v233);
														break 'b49;
													}
												}
												v240 = bic_r(v220, v238);
												v241 = bsl_r(v240, splat(4294967295u32 as u32), v239);
												v68 = v241;
												break 'b7;
											}
										} else {
											v68 = v219;
											break 'b7;
										}
									} else {
										v68 = v199;
										break 'b7;
									}
								} else {
									v68 = v191;
									break 'b7;
								}
							} else {
								v68 = v164;
								break 'b7;
							}
						} else {
							v68 = v155;
							break 'b7;
						}
					} else {
						v68 = v138;
						break 'b7;
					}
				} else {
					v68 = v121;
					break 'b7;
				}
			}
		} else {
			v68 = splat(v57 as u32);
			break 'b7;
		}
	}
	return v68;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if344573cb2a06d5e(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if358ed5a0e981404(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32_o(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, splat(v19 as u32));
					v36 = i82515b1fbf27127c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if38a800dcfe21e0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v153: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v227: u32;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v244: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v264: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v274: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v332: R<1>;
	let mut v338: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v392: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v398: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				'b12: {
					v114 = v79.wrapping_add(20u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v115.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v122 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v122);
						v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v126 = 320u32.wrapping_add(v125);
						v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
						v133 = v130;
						break 'b12;
					} else {
						v133 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v135 = clt_r(v102, splat(v133 as u32));
					v136 = and_r(v111, v135);
					v137 = any(&v136);
					if v137 {
						v139 = v76.wrapping_add(8u64);
						v140 = (((v139 as u64)) as *const u32).read_unaligned();
						v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v62, v140);
						v142 = (((v139 as u64)) as *const u32).read_unaligned();
						v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v62, v142);
						v145 = (((v143.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v147 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v147, 1, v136, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v153 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v159 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v159);
						v162 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v163 = 320u32.wrapping_add(v162);
						v165 = (((v160.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v167 = v163.wrapping_sub(v165).checked_div(4u32).unwrap_or(0);
						v170 = v167;
						break 'b18;
					} else {
						v170 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v172 = clt_r(v102, splat(v170 as u32));
					v173 = and_r(v111, v172);
					v174 = any(&v173);
					if v174 {
						v176 = v76.wrapping_add(12u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v173, v62, v177);
						v179 = (((v176 as u64)) as *const u32).read_unaligned();
						v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v173, v62, v179);
						v182 = (((v180.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v184 = add_r(splat(v182 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v178 as u64))) as *mut u8, v184, 1, v173, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v190 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v190.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v196 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = 320u32.wrapping_add(v199);
						v202 = (((v197.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v204 = v200.wrapping_sub(v202).checked_div(4u32).unwrap_or(0);
						v207 = v204;
						break 'b24;
					} else {
						v207 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v209 = clt_r(v102, splat(v207 as u32));
					v210 = and_r(v111, v209);
					v211 = any(&v210);
					if v211 {
						v213 = v76.wrapping_add(16u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v210, v62, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v210, v62, v216);
						v219 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v221 = add_r(splat(v219 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v215 as u64))) as *mut u8, v221, 1, v210, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v227 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v227.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v233 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v234 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v233);
						v236 = (((v234.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v237 = 320u32.wrapping_add(v236);
						v239 = (((v234.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v241 = v237.wrapping_sub(v239).checked_div(4u32).unwrap_or(0);
						v244 = v241;
						break 'b30;
					} else {
						v244 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v246 = clt_r(v102, splat(v244 as u32));
					v247 = and_r(v111, v246);
					v248 = any(&v247);
					if v248 {
						v250 = v76.wrapping_add(20u64);
						v251 = (((v250 as u64)) as *const u32).read_unaligned();
						v252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, v62, v251);
						v253 = (((v250 as u64)) as *const u32).read_unaligned();
						v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, v62, v253);
						v256 = (((v254.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v258 = add_r(splat(v256 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v252 as u64))) as *mut u8, v258, 1, v247, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v264 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v264.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v270 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v270);
						v273 = (((v271.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v274 = 320u32.wrapping_add(v273);
						v276 = (((v271.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v278 = v274.wrapping_sub(v276).checked_div(4u32).unwrap_or(0);
						v281 = v278;
						break 'b36;
					} else {
						v281 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v283 = clt_r(v102, splat(v281 as u32));
					v284 = and_r(v111, v283);
					v285 = any(&v284);
					if v285 {
						v287 = v76.wrapping_add(24u64);
						v288 = (((v287 as u64)) as *const u32).read_unaligned();
						v289 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v284, v62, v288);
						v290 = (((v287 as u64)) as *const u32).read_unaligned();
						v291 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v284, v62, v290);
						v293 = (((v291.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v289 as u64))) as *mut u8, v295, 1, v284, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v301 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v307 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v308 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v307);
						v310 = (((v308.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v311 = 320u32.wrapping_add(v310);
						v313 = (((v308.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v315 = v311.wrapping_sub(v313).checked_div(4u32).unwrap_or(0);
						v318 = v315;
						break 'b42;
					} else {
						v318 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v320 = clt_r(v102, splat(v318 as u32));
					v321 = and_r(v111, v320);
					v322 = any(&v321);
					if v322 {
						v324 = v76.wrapping_add(28u64);
						v325 = (((v324 as u64)) as *const u32).read_unaligned();
						v326 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v321, v62, v325);
						v327 = (((v324 as u64)) as *const u32).read_unaligned();
						v328 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v321, v62, v327);
						v330 = (((v328.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v332 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v326 as u64))) as *mut u8, v332, 1, v321, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v338 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v338.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v344 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v345 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v344);
						v347 = (((v345.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v348 = 320u32.wrapping_add(v347);
						v350 = (((v345.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v352 = v348.wrapping_sub(v350).checked_div(4u32).unwrap_or(0);
						v355 = v352;
						break 'b48;
					} else {
						v355 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v357 = clt_r(v102, splat(v355 as u32));
					v358 = and_r(v111, v357);
					v359 = any(&v358);
					if v359 {
						v361 = v76.wrapping_add(32u64);
						v362 = (((v361 as u64)) as *const u32).read_unaligned();
						v363 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v358, v62, v362);
						v364 = (((v361 as u64)) as *const u32).read_unaligned();
						v365 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v358, v62, v364);
						v367 = (((v365.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v363 as u64))) as *mut u8, v369, 1, v358, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v375 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v375.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v381 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v382 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v62, v381);
						v384 = (((v382.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v385 = 320u32.wrapping_add(v384);
						v387 = (((v382.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v389 = v385.wrapping_sub(v387).checked_div(4u32).unwrap_or(0);
						v392 = v389;
						break 'b54;
					} else {
						v392 = 0u32;
						break 'b54;
					}
				}
				v394 = clt_r(v102, splat(v392 as u32));
				v395 = and_r(v111, v394);
				v396 = any(&v395);
				if v396 {
					v398 = v76.wrapping_add(36u64);
					v399 = (((v398 as u64)) as *const u32).read_unaligned();
					v400 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v395, v62, v399);
					v401 = (((v398 as u64)) as *const u32).read_unaligned();
					v402 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v395, v62, v401);
					v404 = (((v402.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v406 = add_r(splat(v404 as u32), mul_r(splat(4u32 as u32), v102));
					stg_u32_o((0u64.wrapping_add((v400 as u64))) as *mut u8, v406, 1, v395, splat(0u32 as u32));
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

/// `wv_seeds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b81521031e514c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

