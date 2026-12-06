//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_ranks_inner`, called.
pub(super) unsafe extern "C" fn ib323523e6379fdd3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v248: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(98304), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(115200);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(98304), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(98304), v6[0], v6[1], v59);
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
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					i1feb2da086cea5a7(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v67, v70, true);
					v108 = fla((fp as u64).wrapping_add(118272), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(118272), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i2ce91dbc5485a937(cx, fp.wrapping_add(98304), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(101376), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(101376), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v125 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v126);
					v128 = fla((fp as u64).wrapping_add(38144), 104);
					v130 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v130);
					v132 = fla((fp as u64).wrapping_add(98304), 64);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v134 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v136 = lda_u32_o(add64(v134, splat64(4u64 as u64)), v102);
					v137 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v131 as u64); i3eb6b9a96c79df94(cx, fp.wrapping_add(98304), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v136[0], v136[1]) };
					v139 = fla((fp as u64).wrapping_add(124416), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(124416), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v143 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v145 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v147 = lda_u32_o(add64(v123, splat64(20u64 as u64)), v102);
					v149 = clt_r(v93, v147);
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						{ let c0: R<4> = splat64(v127 as u64); i8bd6a83a302906ef(cx, fp.wrapping_add(98304), v150[0], v150[1], v105[0], v105[1], v105[2], v105[3], v113[0], v113[1], v113[2], v113[3], v128[0], v128[1], v128[2], v128[3], c0[0], c0[1], c0[2], c0[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v158 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v160 = lda_u32_o(add64(v158, splat64(0u64 as u64)), v102);
					v162 = clt_r(v93, v160);
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v167 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(98328), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(98348), 64);
						v171 = ld_u32(((fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
						v172 = fla((fp as u64).wrapping_add(100864), 4);
						{ let v: R<4> = v167; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v169; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v171; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v179 = fla((fp as u64).wrapping_add(44800), 4);
						v248 = (fp as u64).wrapping_add(44800);
						cpyw((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(100864), &v163, 16);
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v182 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v184 = lda_u32_o(add64(v182, splat64(0u64 as u64)), v163);
						v185 = id1062abffa704353(cx, fp.wrapping_add(98304), v163[0], v163[1], v248, v184[0], v184[1], v93[0], v93[1]);
						sta_u32_o(add64(v123, cat_w(add_r(v125, mul_r(splat(4u32 as u32), v185)), R([vdupq_n_u32(0); 2]))), v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = fla((fp as u64).wrapping_add(45312), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v195 = fla((fp as u64).wrapping_add(114176), 216);
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(114176), &v102, 216);
				v197 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
				v198 = fla((fp as u64).wrapping_add(52224), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(114176), &v102, 216);
				v202 = ld_u32(((fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v102);
				v210 = clt_r(v93, mul_r(v203, v207));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(68352), 480);
					{ let c0: R<4> = splat64(v127 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v216 = fla((fp as u64).wrapping_add(135680), 480);
					cpyb((fp as u64).wrapping_add(68352), (fp as u64).wrapping_add(135680), &v211, 480);
					v218 = fla((fp as u64).wrapping_add(59136), 288);
					{ let c0: R<4> = splat64(v127 as u64); ic9121f2a90b078c8(cx, fp.wrapping_add(98304), v211[0], v211[1], v128[0], v128[1], v128[2], v128[3], v214[0], v214[1], v214[2], v214[3], c0[0], c0[1], c0[2], c0[3]) };
					v220 = fla((fp as u64).wrapping_add(126464), 288);
					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(126464), &v211, 288);
					v222 = fla((fp as u64).wrapping_add(83712), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(83712), (fp as u64).wrapping_add(114176), &v211, 216);
					v225 = ld_u32(((fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
					v226 = fla((fp as u64).wrapping_add(90624), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(90624), (fp as u64).wrapping_add(114176), &v211, 216);
					v230 = ld_u32(((fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v231 = add_r(v225, v230);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v211, 64);
					v233 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v235 = lda_u32_o(add64(v233, splat64(4u64 as u64)), v211);
					v237 = { let c0: R<2> = mul_r(v231, v235); i23ab7fdd1311beb2(cx, fp.wrapping_add(98304), v211[0], v211[1], v218[0], v218[1], v218[2], v218[3], c0[0], c0[1], v93[0], v93[1]) };
					sta_u32_o(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 2]))), v211, v93);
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

/// `delta_set_grid`, called.
pub(super) unsafe extern "C" fn ib3e0811abc375680(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a2: u32) {
	let k = R([k_0, k_1]);
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `intern_place`, called.
pub(super) unsafe extern "C" fn ib3fd177f7ebf67ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					ide66375f73fed603(cx, fp.wrapping_add(3072), v2[0], v2[1], a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `claim`, called.
pub(super) unsafe extern "C" fn ib470aa57809f3971(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = { let c0: R<4> = add64(v26, splat64(((a2 as u64)) as u64)); idb7e7f4cebd769e7(cx, fp.wrapping_add(2560), v17[0], v17[1], a0, a1, c0[0], c0[1], c0[2], c0[3]) };
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe extern "C" fn ib4a3e89fe944b49f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = 0i64;
		v26 = (l64(a0)[first(&v1) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = and_r(a1, splat(255u32 as u32));
				v34 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v38 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
				v39 = and_r(v1, v38);
				v40 = any(&v39);
				if v40 {
					v47 = lda_u64(add64(a0, splat64(232u64 as u64)), v39);
					v48 = add64(a0, splat64(192u64 as u64));
					v49 = lda_u64(v48, v39);
					v50 = lda_u64(v48, v39);
					v52 = lda_u32(add64(a0, splat64(200u64 as u64)), v39);
					v53 = add_r(splat(4u32 as u32), v32);
					v55 = lda_u32_o(add64(v50, splat64(324u64 as u64)), v39);
					v62 = lda_u32_o(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v55, v52), v53))), R([vdupq_n_u32(0); 2]))), v39);
					v67 = lda_u64_o(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v62)), R([vdupq_n_u32(0); 2]))), v39);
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
					v84 = lda_u32_o(add64(v80, splat64(324u64 as u64)), v73);
					v91 = lda_u32_o(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v73);
					v92 = i407e05a7abbfbfe0(cx, fp.wrapping_add(12288), v73[0], v73[1], v77[0], v77[1], v77[2], v77[3], v91[0], v91[1], v32[0], v32[1]);
					v93 = add64(a0, splat64(184u64 as u64));
					v94 = lda_u64(v93, v73);
					v95 = lda_u64(v76, v73);
					v99 = lda_u32_o(add64(v95, cat_w(add_r(v92, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
					v100 = id283bf94ed8b0df3(cx, fp.wrapping_add(12288), v73[0], v73[1], v94[0], v94[1], v94[2], v94[3], v99[0], v99[1]);
					v101 = lda_u64(v76, v73);
					v103 = cat_w(add_r(v92, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v105 = lda_u32_o(add64(v101, v103), v73);
					v109 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v110 = and_r(v73, v109);
					v111 = bic_r(v73, v109);
					v112 = any(&v110);
					if v112 {
						v115 = lda_u64(v93, v110);
						v117 = { let c0: R<4> = add64(a0, splat64(208u64 as u64)); id14236360099ae1f(cx, fp.wrapping_add(12288), v110[0], v110[1], v115[0], v115[1], v115[2], v115[3], c0[0], c0[1], c0[2], c0[3], v100[0], v100[1]) };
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
						v128 = fla((fp as u64).wrapping_add(17920), 56);
						cpy(at((fp as u64).wrapping_add(17920), iota(0), 56), l64(v127), &v124, 56);
						v130 = ld_u64(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
						v131 = fla((fp as u64).wrapping_add(17952), 56);
						v132 = ld_u32(((fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
						v137 = lda_u32_o(add64(v130, mul64(cat_w(add_r(v132, v121), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v124);
						v138 = i6a70a98ab3f6635d(cx, fp.wrapping_add(20480), v124[0], v124[1], a0[0], a0[1], a0[2], a0[3], v137[0], v137[1]);
						v139 = lda_u64(v78, v124);
						v140 = lda_u64(v78, v124);
						v141 = lda_u32(v81, v124);
						v142 = add_r(splat(4u32 as u32), v32);
						v144 = lda_u32_o(add64(v140, splat64(324u64 as u64)), v124);
						v151 = lda_u32_o(add64(v139, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v144, v141), v142))), R([vdupq_n_u32(0); 2]))), v124);
						v152 = i6df3337434839141(cx, fp.wrapping_add(12288), v124[0], v124[1], v138[0], v138[1], v138[2], v138[3], v151[0], v151[1], v34[0], v34[1]);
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
						v166 = lda_u32_o(add64(v163, splat64(324u64 as u64)), v159);
						v173 = lda_u32_o(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v164), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v159);
						v174 = v173;
						v175 = lda_u64(v76, v159);
						v177 = lda_u32_o(add64(v175, v103), v159);
						v180 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
						v181 = v180;
						v182 = and_r(v159, v181);
						v183 = any(&v182);
						if v183 {
							v186 = lda_u64(v76, v182);
							v188 = lda_u32_o(add64(v186, v103), v182);
							v192 = bsl_r(v182, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v180);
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
						v199 = bsl_r(v197, sub_r(R([vdupq_n_u32(0); 2]), v174), v174);
						v200 = lda_u64(v78, v159);
						v201 = lda_u64(v78, v159);
						v202 = lda_u32(v81, v159);
						v203 = add_r(splat(4u32 as u32), v32);
						v205 = lda_u32_o(add64(v201, splat64(324u64 as u64)), v159);
						v212 = lda_u32_o(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v205, v202), v203))), R([vdupq_n_u32(0); 2]))), v159);
						v213 = lda_u64(v93, v159);
						v214 = add64(a0, splat64(208u64 as u64));
						v215 = ie67e4187c760d161(cx, fp.wrapping_add(12288), v159[0], v159[1], v213[0], v213[1], v213[2], v213[3], v214[0], v214[1], v214[2], v214[3], v100[0], v100[1]);
						v217 = cne_r(and_r(v212, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v220 = and_r(v217, cne_r(v215, splat(4294967295u32 as u32)));
						v221 = and_r(v159, v220);
						v222 = any(&v221);
						if v222 {
							v224 = i56da4c39cea315b6(cx, fp.wrapping_add(12288), v221[0], v221[1], a0[0], a0[1], a0[2], a0[3], v214[0], v214[1], v214[2], v214[3], v215[0], v215[1], v212[0], v212[1], v34[0], v34[1]);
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
						v236 = lda_u32_o(add64(v234, v103), v231);
						v239 = { let c0: R<2> = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)); i78b99ea166ba1bf6(cx, fp.wrapping_add(12288), v231[0], v231[1], a0[0], a0[1], a0[2], a0[3], v100[0], v100[1], c0[0], c0[1], v199[0], v199[1]) };
						v240 = lda_u64(v93, v231);
						v241 = iacb3e86cc8c5cbc8(cx, fp.wrapping_add(12288), v231[0], v231[1], a0[0], a0[1], a0[2], a0[3], v240[0], v240[1], v240[2], v240[3], v100[0], v100[1], v239[0], v239[1], v212[0], v212[1], v34[0], v34[1]);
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
			v42 = if4c0fa7de0966562(cx, fp.wrapping_add(0), v1[0], v1[1], v26, a1[0], a1[1]);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn ib4b2e00b45f282c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i59de282018d9dde1(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i44362b04a234a108(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_head_header_inner`, called.
pub(super) unsafe extern "C" fn ib4bf780233b1b00a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v122: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v146: u32;
	let mut v141: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v173: u32;
	let mut v199: u32;
	let mut v194: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: u32;
	let mut v244: u32;
	let mut v226: u32;
	let mut v252: u32;
	let mut v247: u32;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v265: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v274: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v293: u32;
	let mut v297: u32;
	let mut v279: u32;
	let mut v305: u32;
	let mut v300: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v318: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v327: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v344: u32;
	let mut v346: u32;
	let mut v350: u32;
	let mut v332: u32;
	let mut v358: u32;
	let mut v353: u32;
	let mut v360: u32;
	let mut v361: u64;
	let mut v362: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v371: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v393: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v397: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v385: u32;
	let mut v411: u32;
	let mut v406: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: u32;
	let mut v418: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v433: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: u32;
	let mut v456: u32;
	let mut v438: u32;
	let mut v464: u32;
	let mut v459: u32;
	let mut v466: u32;
	let mut v467: u64;
	let mut v468: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v486: u64;
	let mut v499: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v503: u32;
	let mut v505: u32;
	let mut v509: u32;
	let mut v491: u32;
	let mut v512: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v516: u32;
	let mut v519: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v534: u64;
	let mut v539: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20992), v13[0], v13[1]);
	v70 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v13[0], v13[1], a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v13[0], v13[1], v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v96 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v13, v116);
			v118 = bic_r(v13, v117);
			v119 = any(&v118);
			if v119 {
				'b14: {
					v121 = v86.wrapping_add(16u64);
					v122 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v128 = v83.wrapping_add(52u64);
							v129 = (((v128 as u64)) as *const u32).read_unaligned();
							v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v129);
							v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v134 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v138 = v132.wrapping_add(128u32.wrapping_mul(v134.wrapping_mul(8u32).wrapping_add(0u32)));
							if v119 {
								v146 = 0u32;
								'l15: loop {
									v148 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v148);
									v150 = 4u32.wrapping_mul(v146);
									v153 = v149.wrapping_add(((344u32.wrapping_add(v150) as u64)));
									v154 = (((v128 as u64)) as *const u32).read_unaligned();
									v155 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v154);
									v159 = (((v155.wrapping_add(((v138.wrapping_add(v150) as u64))) as u64)) as *const u32).read_unaligned();
									(((v153 as u64)) as *mut u32).write_unaligned(v159);
									if v119 {
										v173 = v146.wrapping_add(1u32);
										if v119 {
											if ((v173 < 32u32)) {
												v146 = v173;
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
						v162 = v83.wrapping_add(20u64);
						v163 = (((v162 as u64)) as *const u32).read_unaligned();
						v164 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v163);
						v165 = (((v162 as u64)) as *const u32).read_unaligned();
						v166 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v165);
						v168 = (((v166.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v164, v168);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v141 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v141.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v181 = v83.wrapping_add(52u64);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v182);
							v185 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v187 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v191 = v185.wrapping_add(128u32.wrapping_mul(v187.wrapping_mul(8u32).wrapping_add(1u32)));
							if v119 {
								v199 = 0u32;
								'l26: loop {
									v201 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v201);
									v203 = 4u32.wrapping_mul(v199);
									v206 = v202.wrapping_add(((344u32.wrapping_add(v203) as u64)));
									v207 = (((v181 as u64)) as *const u32).read_unaligned();
									v208 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v207);
									v212 = (((v208.wrapping_add(((v191.wrapping_add(v203) as u64))) as u64)) as *const u32).read_unaligned();
									(((v206 as u64)) as *mut u32).write_unaligned(v212);
									if v119 {
										v226 = v199.wrapping_add(1u32);
										if v119 {
											if ((v226 < 32u32)) {
												v199 = v226;
												continue 'l26;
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
							} else {
								break 'b27;
							}
						}
						v215 = v83.wrapping_add(24u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v218);
						v221 = (((v219.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v217, v221);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v194 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v194.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v234 = v83.wrapping_add(52u64);
							v235 = (((v234 as u64)) as *const u32).read_unaligned();
							v236 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v235);
							v238 = (((v236.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v240 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v244 = v238.wrapping_add(128u32.wrapping_mul(v240.wrapping_mul(8u32).wrapping_add(2u32)));
							if v119 {
								v252 = 0u32;
								'l39: loop {
									v254 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v255 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v254);
									v256 = 4u32.wrapping_mul(v252);
									v259 = v255.wrapping_add(((344u32.wrapping_add(v256) as u64)));
									v260 = (((v234 as u64)) as *const u32).read_unaligned();
									v261 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v260);
									v265 = (((v261.wrapping_add(((v244.wrapping_add(v256) as u64))) as u64)) as *const u32).read_unaligned();
									(((v259 as u64)) as *mut u32).write_unaligned(v265);
									if v119 {
										v279 = v252.wrapping_add(1u32);
										if v119 {
											if ((v279 < 32u32)) {
												v252 = v279;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v268 = v83.wrapping_add(28u64);
						v269 = (((v268 as u64)) as *const u32).read_unaligned();
						v270 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v269);
						v271 = (((v268 as u64)) as *const u32).read_unaligned();
						v272 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v271);
						v274 = (((v272.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v270, v274);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v247 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v247.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v287 = v83.wrapping_add(52u64);
							v288 = (((v287 as u64)) as *const u32).read_unaligned();
							v289 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v288);
							v291 = (((v289.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v293 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v297 = v291.wrapping_add(128u32.wrapping_mul(v293.wrapping_mul(8u32).wrapping_add(3u32)));
							if v119 {
								v305 = 0u32;
								'l52: loop {
									v307 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v307);
									v309 = 4u32.wrapping_mul(v305);
									v312 = v308.wrapping_add(((344u32.wrapping_add(v309) as u64)));
									v313 = (((v287 as u64)) as *const u32).read_unaligned();
									v314 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v313);
									v318 = (((v314.wrapping_add(((v297.wrapping_add(v309) as u64))) as u64)) as *const u32).read_unaligned();
									(((v312 as u64)) as *mut u32).write_unaligned(v318);
									if v119 {
										v332 = v305.wrapping_add(1u32);
										if v119 {
											if ((v332 < 32u32)) {
												v305 = v332;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v321 = v83.wrapping_add(32u64);
						v322 = (((v321 as u64)) as *const u32).read_unaligned();
						v323 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v322);
						v324 = (((v321 as u64)) as *const u32).read_unaligned();
						v325 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v324);
						v327 = (((v325.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v323, v327);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v300 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v300.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v340 = v83.wrapping_add(52u64);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v341);
							v344 = (((v342.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v346 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v350 = v344.wrapping_add(128u32.wrapping_mul(v346.wrapping_mul(8u32).wrapping_add(4u32)));
							if v119 {
								v358 = 0u32;
								'l65: loop {
									v360 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v361 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v360);
									v362 = 4u32.wrapping_mul(v358);
									v365 = v361.wrapping_add(((344u32.wrapping_add(v362) as u64)));
									v366 = (((v340 as u64)) as *const u32).read_unaligned();
									v367 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v366);
									v371 = (((v367.wrapping_add(((v350.wrapping_add(v362) as u64))) as u64)) as *const u32).read_unaligned();
									(((v365 as u64)) as *mut u32).write_unaligned(v371);
									if v119 {
										v385 = v358.wrapping_add(1u32);
										if v119 {
											if ((v385 < 32u32)) {
												v358 = v385;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v374 = v83.wrapping_add(36u64);
						v375 = (((v374 as u64)) as *const u32).read_unaligned();
						v376 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v375);
						v377 = (((v374 as u64)) as *const u32).read_unaligned();
						v378 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v377);
						v380 = (((v378.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v376, v380);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v353 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v353.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v393 = v83.wrapping_add(52u64);
							v394 = (((v393 as u64)) as *const u32).read_unaligned();
							v395 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v394);
							v397 = (((v395.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v399 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v403 = v397.wrapping_add(128u32.wrapping_mul(v399.wrapping_mul(8u32).wrapping_add(5u32)));
							if v119 {
								v411 = 0u32;
								'l78: loop {
									v413 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v414 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v413);
									v415 = 4u32.wrapping_mul(v411);
									v418 = v414.wrapping_add(((344u32.wrapping_add(v415) as u64)));
									v419 = (((v393 as u64)) as *const u32).read_unaligned();
									v420 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v419);
									v424 = (((v420.wrapping_add(((v403.wrapping_add(v415) as u64))) as u64)) as *const u32).read_unaligned();
									(((v418 as u64)) as *mut u32).write_unaligned(v424);
									if v119 {
										v438 = v411.wrapping_add(1u32);
										if v119 {
											if ((v438 < 32u32)) {
												v411 = v438;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v427 = v83.wrapping_add(40u64);
						v428 = (((v427 as u64)) as *const u32).read_unaligned();
						v429 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v428);
						v430 = (((v427 as u64)) as *const u32).read_unaligned();
						v431 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v430);
						v433 = (((v431.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v429, v433);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v406 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v406.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v446 = v83.wrapping_add(52u64);
							v447 = (((v446 as u64)) as *const u32).read_unaligned();
							v448 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v447);
							v450 = (((v448.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v452 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v456 = v450.wrapping_add(128u32.wrapping_mul(v452.wrapping_mul(8u32).wrapping_add(6u32)));
							if v119 {
								v464 = 0u32;
								'l91: loop {
									v466 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v467 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v466);
									v468 = 4u32.wrapping_mul(v464);
									v471 = v467.wrapping_add(((344u32.wrapping_add(v468) as u64)));
									v472 = (((v446 as u64)) as *const u32).read_unaligned();
									v473 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v472);
									v477 = (((v473.wrapping_add(((v456.wrapping_add(v468) as u64))) as u64)) as *const u32).read_unaligned();
									(((v471 as u64)) as *mut u32).write_unaligned(v477);
									if v119 {
										v491 = v464.wrapping_add(1u32);
										if v119 {
											if ((v491 < 32u32)) {
												v464 = v491;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v480 = v83.wrapping_add(44u64);
						v481 = (((v480 as u64)) as *const u32).read_unaligned();
						v482 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v481);
						v483 = (((v480 as u64)) as *const u32).read_unaligned();
						v484 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v483);
						v486 = (((v484.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v482, v486);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v459 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v459.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v499 = v83.wrapping_add(52u64);
						v500 = (((v499 as u64)) as *const u32).read_unaligned();
						v501 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v500);
						v503 = (((v501.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v505 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v509 = v503.wrapping_add(128u32.wrapping_mul(v505.wrapping_mul(8u32).wrapping_add(7u32)));
						if v119 {
							v512 = 0u32;
							'l103: loop {
								v514 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v515 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v514);
								v516 = 4u32.wrapping_mul(v512);
								v519 = v515.wrapping_add(((344u32.wrapping_add(v516) as u64)));
								v520 = (((v499 as u64)) as *const u32).read_unaligned();
								v521 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v520);
								v525 = (((v521.wrapping_add(((v509.wrapping_add(v516) as u64))) as u64)) as *const u32).read_unaligned();
								(((v519 as u64)) as *mut u32).write_unaligned(v525);
								if v119 {
									v539 = v512.wrapping_add(1u32);
									if v119 {
										if ((v539 < 32u32)) {
											v512 = v539;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v528 = v83.wrapping_add(48u64);
					v529 = (((v528 as u64)) as *const u32).read_unaligned();
					v530 = ie1a04c412fb097b9(cx, fp.wrapping_add(20992), v118[0], v118[1], v67, v529);
					v531 = (((v528 as u64)) as *const u32).read_unaligned();
					v532 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v118[0], v118[1], v74, v531);
					v534 = (((v532.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20992), v118[0], v118[1], v530, v534);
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

/// `own_print`, called.
pub(super) unsafe extern "C" fn ib4da5887dac5ae3a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i9ebaee229329e0e3(cx, fp.wrapping_add(9728), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v30[0], v30[1]);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn ib545cf1c191d9b83(cx: Cx) {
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
	ia618530d9bab0dc8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe extern "C" fn ib56a913fc106bd21(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ie92756ba60690654(cx, fp.wrapping_add(4096), v16[0], v16[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 0u32, v19[0], v19[1]);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe extern "C" fn ib56b3ea266f3adf5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
pub(super) unsafe extern "C" fn ib5803e7705469601(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(83968), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(83968), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(83968), v6[0], v6[1], v59);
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
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					i1feb2da086cea5a7(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v67, v70, true);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i2ce91dbc5485a937(cx, fp.wrapping_add(83968), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v129 as u64); i3eb6b9a96c79df94(cx, fp.wrapping_add(83968), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v134[0], v134[1]) };
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						{ let c0: R<4> = splat64(v125 as u64); i536cde39205724f1(cx, fp.wrapping_add(83968), v153[0], v153[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						{ let c0: R<4> = splat64(v125 as u64); i03f6a07e8b7e96c8(cx, fp.wrapping_add(83968), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v157[0], v157[1], v157[2], v157[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					{ let c0: R<4> = splat64(v125 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(83968), v182[0], v182[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					{ let c0: R<4> = splat64(v125 as u64); let c1: R<2> = bsl_r(v193, v141, v143); i96dea997893b57be(cx, fp.wrapping_add(83968), v182[0], v182[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v185[0], v185[1], v185[2], v185[3], c1[0], c1[1], v93[0], v93[1]) };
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

/// `wave_head_clear_items_inner`, called.
pub(super) unsafe extern "C" fn ib5d09e00b11bb277(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ia8d7edf6c6877bb2(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe extern "C" fn ib5feb35d9641ed6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v9: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v181: u64;
	let mut v183: u32;
	let mut v187: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(38912), v9[0], v9[1]);
	v59 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v9[0], v9[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v9[0], v9[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = v81.wrapping_add(360u64);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v9, v103);
			v105 = bic_r(v9, v104);
			v106 = any(&v105);
			if v106 {
				v109 = cne_r(v96, splat(0u32 as u32));
				v110 = and_r(v105, v109);
				v111 = orr_r(v104, v110);
				v112 = bic_r(v105, v111);
				v113 = any(&v112);
				if v113 {
					'b14: {
						v116 = (fp as u64).wrapping_add(19968);
						v117 = (fp as u64).wrapping_add(26880);
						i74b7b1a1f67c88e7(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v70, v73, true);
						v119 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
						v123 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v125 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v126 = (fp as u64).wrapping_add(33792);
						v127 = v70.wrapping_add(4u64);
						v128 = (((v127 as u64)) as *const u32).read_unaligned();
						v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v128);
						v130 = (fp as u64).wrapping_add(35840);
						i9bfe04c43c9cc5c3(cx, fp.wrapping_add(38912), v112[0], v112[1], v129, v125);
						v132 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v132 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
						core::ptr::copy((v130 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
						v136 = (((v130.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v137 = (((v127 as u64)) as *const u32).read_unaligned();
						v138 = ie1a04c412fb097b9(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v137);
						v140 = (((v123.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v140 != 0u32)) {
							v144 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v126 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
							v146 = (((v144 as u64)) as *const u64).read_unaligned();
							{ let a = [(v146.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v112); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v151 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						v155 = (((v153.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v155 != 0u32)))) {
							i99422046e1c81cd2(cx, fp.wrapping_add(38912), v112[0], v112[1], v116, v138);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v163 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v164 = ie1a04c412fb097b9(cx, fp.wrapping_add(38912), v112[0], v112[1], v56, v163);
						id8ab8d0687bb20e7(cx, fp.wrapping_add(38912), v112[0], v112[1], v116, v126, v138, v164);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v167 = (((v151 as u64)) as *const u64).read_unaligned();
						v169 = (((v167.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v169 != 0u32)))) {
							v173 = v81.wrapping_add(372u64);
							v175 = (((v138.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v173 as u64)) as *mut u32).write_unaligned(((v175 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
					v181 = (((v151 as u64)) as *const u64).read_unaligned();
					v183 = (((v181.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v183 != 0u32)) {
						v187 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v187)));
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
	}
}

/// `po_entry`, called.
pub(super) unsafe extern "C" fn ib604d8bc28c2f38f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v62: R<2>;
	let mut v67: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v105: u32;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	'b3: {
		v1 = k;
		v128 = fla((fp as u64).wrapping_add(0), 4);
		v129 = (fp as u64).wrapping_add(0);
		v130 = a3.wrapping_sub(v129);
		v131 = add64(v128, splat64(v130 as u64));
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a4.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v21 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = ic20a76ab36b50b32(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], v23[2], v23[3], v25[0], v25[1], v25[2], v25[3], a2[0], a2[1]);
		v27 = ib06a2937320f98ce(cx, fp.wrapping_add(31232), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v21[0], v21[1], v26[0], v26[1]);
		v28 = fla((fp as u64).wrapping_add(27904), 80);
		v29 = (l64(a0)[first(&v1) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			ib0ec11232fe36986(cx, fp.wrapping_add(31232), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v27[0], v27[1]);
			v36 = fla((fp as u64).wrapping_add(39936), 80);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		} else {
			icf939e100a32448a(cx, fp.wrapping_add(31232), v1[0], v1[1], v29, v27[0], v27[1]);
			v40 = fla((fp as u64).wrapping_add(39936), 80);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		}
	}
	'b7: {
		v43 = { let c0: R<2> = splat(5u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(31232), v1[0], v1[1], v28[0], v28[1], v28[2], v28[3], v26[0], v26[1], c0[0], c0[1]) };
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = lda_u64(a1, v1);
		v47 = i71d0a59e07f1b254(cx, fp.wrapping_add(11776), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v48 = i6e568d29ed083069(cx, fp.wrapping_add(11776), v1[0], v1[1], v46[0], v46[1], v46[2], v46[3], v43[0], v43[1], v43[2], v43[3], v47[0], v47[1]);
		v50 = cne_r(v48, splat(4294967295u32 as u32));
		v51 = and_r(v1, v50);
		v52 = bic_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lo::<2, 4>(v43);
			v56 = add64(a1, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v59 = lda_u32_o(add64(v57, splat64(320u64 as u64)), v52);
			(v64, v65, v66) = (v52, 0u32, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v67 = any(&v64);
					if v67 {
						v77 = clt_r(splat(v65 as u32), v59);
						v80 = and_r(v77, ceq_r(v66, splat(4294967295u32 as u32)));
						v81 = and_r(v64, v80);
						v82 = any(&v81);
						if v82 {
							v85 = cne_r(v55, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v81, v86);
							v88 = lda_u64(v56, v87);
							v95 = lda_u32(add64(v88, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v65).wrapping_add(0u32))) as u64)) as u64)), v87);
							v98 = and_r(v85, ceq_r(v95, v55));
							v99 = and_r(v81, v98);
							v100 = bsl_r(v99, splat(v65 as u32), v66);
							v101 = bic_r(v81, v51);
							v102 = any(&v101);
							if v102 {
								v105 = v65.wrapping_add(1u32);
								(v64, v65, v66) = (v101, v105, v100);
								continue 'l6;
							} else {
								v69 = v100;
								break 'b12;
							}
						} else {
							v69 = v66;
							break 'b12;
						}
					} else {
						v69 = v66;
						break 'b12;
					}
				}
				v71 = ceq_r(v69, splat(4294967295u32 as u32));
				v72 = and_r(v52, v71);
				v73 = orr_r(v51, v72);
				v74 = bic_r(v52, v73);
				v75 = any(&v74);
				if v75 {
					v108 = lda_u64(v56, v74);
					v109 = mul_r(splat(8u32 as u32), v69);
					v115 = lda_u32_o(add64(v108, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
					{ let v = v115; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v74, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v117 = lda_u64(v56, v74);
					v123 = lda_u32_o(add64(v117, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
					{ let v = v123; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v74, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v125 = bsl_r(v74, v69, splat(4294967295u32 as u32));
					v62 = v125;
					break 'b7;
				} else {
					v62 = splat(4294967295u32 as u32);
					break 'b7;
				}
			}
		} else {
			v62 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v62;
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn ib61d7245d36490cf(cx: Cx) {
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
	i4e35825927ec126e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rows_init`, called.
pub(super) unsafe extern "C" fn ib644a232e9c543f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words2(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	{ let c0: R<2> = add_r(a1, splat(24u32 as u32)); if67aab689df0d722(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, c0[0], c0[1], a2[0], a2[1], a4, 8u32) };
	return ;
}

/// `layer_kills`, called.
pub(super) unsafe extern "C" fn ib6a7d2f54ad14742(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: R<2>;
	let mut v79: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v87: R<2>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i492ba099d9e2db9f(cx, fp.wrapping_add(5120), v3[0], v3[1], a0, a1[0], a1[1], a1[2], a1[3]);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = { let c0: R<2> = splat(5u32 as u32); i295c02ac955b880b(cx, fp.wrapping_add(6656), v26[0], v26[1], v19, 0u32, v22[0], v22[1], c0[0], c0[1], 0u64) };
			v34 = add_r(splat(v30 as u32), (lo::<2, 4>(v31)));
			v35 = { let c0: R<2> = splat(3u32 as u32); i295c02ac955b880b(cx, fp.wrapping_add(6656), v26[0], v26[1], v19, 0u32, v22[0], v22[1], c0[0], c0[1], 0u64) };
			v38 = add_r(v34, (lo::<2, 4>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1))));
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = { let c0: R<2> = splat(1u32 as u32); i295c02ac955b880b(cx, fp.wrapping_add(6656), v55[0], v55[1], v17, 0u32, v60[0], v60[1], c0[0], c0[1], 0u64) };
							v71 = clt_r((lo::<2, 4>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = { let c0: R<2> = splat(1u32 as u32); i295c02ac955b880b(cx, fp.wrapping_add(6656), v50[0], v50[1], v17, 0u32, v44[0], v44[1], c0[0], c0[1], 0u64) };
						v83 = bsl_r(v50, ceq_r((lo::<2, 4>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `wv_xval`, called.
pub(super) unsafe extern "C" fn ib6a9164fc39e3a04(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = ic80aa298f45e2f8d(cx, fp.wrapping_add(10240), v1[0], v1[1], a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

