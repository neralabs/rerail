//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1af2600f18522922(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(14336);
		ief93e876a038bd56(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v17 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v24);
		v26 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v25, v21);
		v28 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v34);
		v36 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v3, v35, v14, v40);
		v43 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b0c9fcae71e317b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v144: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v8, v59);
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
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = v70.wrapping_add(60u64);
					v106 = (((v105 as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v126 = clt_r(v93, splat(v124 as u32));
					v127 = and_r(v102, v126);
					v128 = any(&v127);
					if v128 {
						v130 = v67.wrapping_add(8u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = i3da52405010071fc(cx, fp.wrapping_add(20480), v127, v53, v131);
						v133 = (((v130 as u64)) as *const u32).read_unaligned();
						v134 = i3da52405010071fc(cx, fp.wrapping_add(20480), v127, v53, v133);
						v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
						stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v144 = (((v105 as u64)) as *const u32).read_unaligned();
					if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v150 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v151 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v53, v150);
						v153 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v154 = 320u32.wrapping_add(v153);
						v156 = (((v151.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v158 = v154.wrapping_sub(v156).checked_div(4u32).unwrap_or(0);
						v161 = v158;
						break 'b18;
					} else {
						v161 = 0u32;
						break 'b18;
					}
				}
				v163 = clt_r(v93, splat(v161 as u32));
				v164 = and_r(v102, v163);
				v165 = any(&v164);
				if v165 {
					v167 = v67.wrapping_add(16u64);
					v168 = (((v167 as u64)) as *const u32).read_unaligned();
					v169 = i3da52405010071fc(cx, fp.wrapping_add(20480), v164, v53, v168);
					v170 = (((v167 as u64)) as *const u32).read_unaligned();
					v171 = i3da52405010071fc(cx, fp.wrapping_add(20480), v164, v53, v170);
					v173 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v175 = add_r(splat(v173 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v169 as u64))) as *mut u8, v175, 1, v164, splat(0u32 as u32));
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

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b427f5d9a696f50(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v41: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v461: u64;
	let mut v462: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: u32;
	let mut v315: R<2>;
	let mut v198: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v266: bool;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v274: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v453: u32;
	let mut v209: u32;
	let mut v305: u32;
	let mut v280: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v222: u32;
	let mut v281: bool;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v287: R<1>;
	let mut v285: R<1>;
	let mut v349: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v360: R<1>;
	let mut v361: R<2>;
	let mut v299: R<1>;
	let mut v297: R<1>;
	let mut v353: R<1>;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v357: u32;
	let mut v445: u32;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v376: bool;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: bool;
	let mut v386: bool;
	let mut v437: u32;
	let mut v393: R<1>;
	let mut v391: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v402: R<1>;
	let mut v400: i32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: R<2>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(24576), v10);
	v69 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v138 = (v135 == 4u32);
						if v138 {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													v165 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v166 = 8u32.wrapping_mul(v165);
																v171 = v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v198 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b76: {
																				if ((!v179)) {
																					v209 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v178) <= v162)) {
																						v209 = 2u32;
																						break 'b76;
																					} else {
																						v209 = 7u32;
																						break 'b76;
																					}
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned(v209);
																			break 'b67;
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
															if ((v160 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v123 {
															v222 = v165.wrapping_add(1u32);
															if v123 {
																if ((v222 < v137)) {
																	v165 = v222;
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v41, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v232, v233, v234) = (v146, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v232);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245, v246) = (v232, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v247 = i94f8f1d6a620abeb(cx, fp.wrapping_add(24576), v243, v128, v131, v244, v133, v135);
														if ((v247 != v233)) {
															(v260, v261) = (v245, v246);
															break 'b57;
														} else {
															v266 = any(&v243);
															if v266 {
																'b85: {
																	v274 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v244).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v274 != 6u32)) {
																		v280 = 1u32;
																		break 'b85;
																	} else {
																		v280 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v281 = (v274 == 6u32);
																	if v281 {
																		v287 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v285 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v287 = v285;
																		break 'b99;
																	}
																}
																'b107: {
																	v288 = v287;
																	v289 = bic_r(v243, v288);
																	v293 = bsl_r(v243, add_r(v245, add_r(splat(v280 as u32), bsl_r(v289, splat(0u32 as u32), splat(1u32 as u32)))), v245);
																	if v281 {
																		v299 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v297 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v299 = v297;
																		break 'b107;
																	}
																}
																v300 = v299;
																v301 = and_r(v243, v300);
																v303 = bsl_r(v301, add_r(v246, splat(1u32 as u32)), v246);
																(v260, v261) = (v293, v303);
																break 'b57;
															} else {
																(v260, v261) = (v245, v246);
																break 'b57;
															}
														}
													}
													v262 = bic_r(v243, v147);
													v263 = any(&v262);
													if v263 {
														v305 = v244.wrapping_add(1u32);
														if v263 {
															if ((v305 < v137)) {
																(v243, v244, v245, v246) = (v262, v305, v260, v261);
																continue 'l42;
															} else {
																(v250, v251) = (v261, v260);
																break 'b39;
															}
														} else {
															(v250, v251) = (v261, v260);
															break 'b39;
														}
													} else {
														(v250, v251) = (v261, v260);
														break 'b39;
													}
												}
											} else {
												(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v252 = bic_r(v232, v147);
										v253 = any(&v252);
										if v253 {
											'b60: {
												if v138 {
													(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v250)[last(&v252)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v325 = ceq_r(v251, splat(0u32 as u32));
											v326 = and_r(v252, v325);
											v327 = bic_r(v252, v326);
											v328 = bic_r(v327, v147);
											v329 = any(&v328);
											if v329 {
												v335 = (((v80.wrapping_add((((2u32.wrapping_add(v233) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v336 = i3da52405010071fc(cx, fp.wrapping_add(24576), v328, v66, v335);
												v337 = (words1(v251)[first(&v328) & 7] as u32);
												v338 = i61c26c658a3d0c78(cx, fp.wrapping_add(24576), v328, v336, v337);
												v340 = ceq_r(v338, splat(4294967295u32 as u32));
												v341 = bic_r(v328, v340);
												v342 = bsl_r(v341, v338, splat(268435455u32 as u32));
												if v329 {
													(v345, v346, v347, v348) = (v328, 0u32, v342, v234);
													'l96: loop {
														'b106: {
															v349 = any(&v345);
															if v349 {
																if ((0u32 < v137)) {
																	(v353, v354, v355, v356) = (v345, 0u32, v347, v348);
																	'l108: loop {
																		'b115: {
																			v357 = i94f8f1d6a620abeb(cx, fp.wrapping_add(24576), v353, v128, v131, v354, v133, v135);
																			if ((v357 != v233)) {
																				(v370, v371) = (v355, v356);
																				break 'b115;
																			} else {
																				v376 = any(&v353);
																				if v376 {
																					'b126: {
																						v378 = 8u32.wrapping_mul(v354);
																						v384 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v385 = (v384 != 6u32);
																						v386 = (v384 == 6u32);
																						if v386 {
																							v393 = splat(if v386 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v391 = bsl_r(v353, splat(if ((v384 == 7u32)) { u32::MAX } else { 0 }), splat(if v386 { u32::MAX } else { 0 }));
																							v393 = v391;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v394 = (v346 != 0u32);
																						if v394 {
																							v397 = and_r(ceq_r(v393, R([vdupq_n_u32(0); 1])), splat(1));
																							v402 = v397;
																							break 'b131;
																						} else {
																							v400 = (((!v385)) as i32);
																							v402 = splat(v400 as u32);
																							break 'b131;
																						}
																					}
																					v404 = cne_r(v402, R([vdupq_n_u32(0); 1]));
																					v405 = and_r(v353, v404);
																					v406 = bic_r(v353, v405);
																					v407 = bic_r(v406, v147);
																					v408 = any(&v407);
																					if v408 {
																						'b139: {
																							'b138: {
																								if v394 {
																									if v385 {
																										(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v407)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v407)] as u32));
																							break 'b139;
																						}
																						v430 = cne_r(v355, splat(268435455u32 as u32));
																						v431 = and_r(v407, v430);
																						v433 = bsl_r(v431, add_r(v355, splat(1u32 as u32)), v355);
																						v435 = bsl_w(v431, add64(v356, splat64(1u64 as u64)), v356);
																						(v370, v371) = (v433, v435);
																						break 'b115;
																					} else {
																						(v370, v371) = (v355, v356);
																						break 'b115;
																					}
																				} else {
																					(v370, v371) = (v355, v356);
																					break 'b115;
																				}
																			}
																		}
																		v372 = bic_r(v353, v147);
																		v373 = any(&v372);
																		if v373 {
																			v437 = v354.wrapping_add(1u32);
																			if v373 {
																				if ((v437 < v137)) {
																					(v353, v354, v355, v356) = (v372, v437, v370, v371);
																					continue 'l108;
																				} else {
																					(v360, v361) = (v370, v371);
																					break 'b106;
																				}
																			} else {
																				(v360, v361) = (v370, v371);
																				break 'b106;
																			}
																		} else {
																			(v360, v361) = (v370, v371);
																			break 'b106;
																		}
																	}
																} else {
																	(v360, v361) = (v347, v348);
																	break 'b106;
																}
															} else {
																(v360, v361) = (v347, v348);
																break 'b106;
															}
														}
														v362 = bic_r(v345, v147);
														v363 = any(&v362);
														if v363 {
															v445 = v346.wrapping_add(1u32);
															if v363 {
																if ((v445 < 2u32)) {
																	(v345, v346, v347, v348) = (v362, v445, v360, v361);
																	continue 'l96;
																} else {
																	v315 = v361;
																	break 'b52;
																}
															} else {
																v315 = v361;
																break 'b52;
															}
														} else {
															v315 = v361;
															break 'b52;
														}
													}
												} else {
													v315 = v234;
													break 'b52;
												}
											} else {
												v315 = v234;
												break 'b52;
											}
										} else {
											v315 = v234;
											break 'b52;
										}
									}
									if v253 {
										v453 = v233.wrapping_add(1u32);
										if v253 {
											if ((v453 < 8u32)) {
												(v232, v233, v234) = (v252, v453, v315);
												continue 'l28;
											} else {
												v237 = v315;
												break 'b29;
											}
										} else {
											v237 = v315;
											break 'b29;
										}
									} else {
										v237 = v315;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v461 = v131.wrapping_add(344u64);
							v462 = (((v461 as u64)) as *const u64).read_unaligned();
							(((v461 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v462 as u64), v237))[last(&v238)] as u64));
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
	}
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4ee2b6e4ed6905(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: u32;
	let mut v76: i64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v81: u32;
	let mut v82: i64;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v85: R<1>;
	let mut v91: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v224: R<2>;
	let mut v1492: u64;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v162: u32;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v283: bool;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v304: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v414: bool;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v391: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v348: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v428: bool;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v361: u32;
	let mut v362: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v375: u32;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v386: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v1267: R<1>;
	let mut v1268: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v1272: R<1>;
	let mut v1278: R<1>;
	let mut v1284: R<1>;
	let mut v1290: R<1>;
	let mut v1296: R<1>;
	let mut v1302: R<1>;
	let mut v1308: R<1>;
	let mut v1314: R<1>;
	let mut v1318: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v388: u32;
	let mut v442: bool;
	let mut v445: R<1>;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v466: R<1>;
	let mut v464: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v1490: u64;
	let mut v452: R<2>;
	let mut v1491: u64;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v1330: R<1>;
	let mut v1336: R<1>;
	let mut v1342: R<1>;
	let mut v1348: R<1>;
	let mut v1350: R<2>;
	let mut v1355: R<1>;
	let mut v1361: R<1>;
	let mut v1367: R<1>;
	let mut v1373: R<1>;
	let mut v1374: u32;
	let mut v1375: R<1>;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: u32;
	let mut v471: R<1>;
	let mut v659: R<2>;
	let mut v1493: u64;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v1378: bool;
	let mut v472: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: bool;
	let mut v1380: R<1>;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v481: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v474: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v1392: R<2>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1383: R<1>;
	let mut v1384: bool;
	let mut v490: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v1404: R<2>;
	let mut v1405: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1415: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1481: R<1>;
	let mut v1485: R<1>;
	let mut v1487: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v515: R<1>;
	let mut v516: u32;
	let mut v517: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v711: u32;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v1264: u32;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1438: bool;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v518: bool;
	let mut v717: bool;
	let mut v1442: R<1>;
	let mut v1444: R<1>;
	let mut v1450: R<1>;
	let mut v1456: R<1>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1464: R<1>;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1474: R<1>;
	let mut v510: u32;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v520: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v531: u64;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v521: R<1>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v733: R<2>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v1476: u32;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v558: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v560: R<1>;
	let mut v753: R<2>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v552: u32;
	let mut v570: u64;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: u32;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v581: u32;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v791: R<1>;
	let mut v792: u32;
	let mut v793: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v794: bool;
	let mut v595: R<1>;
	let mut v596: u32;
	let mut v597: R<1>;
	let mut v815: bool;
	let mut v796: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v598: bool;
	let mut v819: R<1>;
	let mut v822: R<1>;
	let mut v797: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v607: bool;
	let mut v600: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v900: R<1>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v831: u64;
	let mut v832: u32;
	let mut v834: bool;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v920: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v837: u32;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v927: R<1>;
	let mut v921: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v964: R<1>;
	let mut v967: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: bool;
	let mut v928: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: bool;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1059: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v850: u32;
	let mut v973: R<2>;
	let mut v974: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: bool;
	let mut v981: R<1>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<2>;
	let mut v1075: R<1>;
	let mut v1081: R<1>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1097: R<1>;
	let mut v1102: R<1>;
	let mut v1103: u32;
	let mut v1104: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v988: R<2>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1105: bool;
	let mut v644: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v998: R<1>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1034: R<1>;
	let mut v1037: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: bool;
	let mut v1107: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v1011: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1150: R<2>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<2>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v1109: R<1>;
	let mut v1112: R<1>;
	let mut v1114: R<2>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1131: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v656: u32;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1177: R<1>;
	let mut v1179: R<2>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: bool;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: bool;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1196: R<1>;
	let mut v1200: R<1>;
	let mut v1206: R<1>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1214: R<1>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1222: R<1>;
	let mut v1223: bool;
	let mut v1235: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1241: bool;
	let mut v1261: u32;
	let mut v1244: R<1>;
	let mut v1247: R<1>;
	let mut v1248: bool;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1255: R<1>;
	let mut v1258: R<1>;
	'b4: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v56 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v57 = fla((fp as u64).wrapping_add(8704), 56);
		v58 = i1d3a63fdadc4118c(cx, fp.wrapping_add(23040), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v57);
		v60 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
		v61 = and_r(v25, v60);
		v62 = bic_r(v25, v61);
		v63 = any(&v62);
		if v63 {
			v65 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
			v66 = fla((fp as u64).wrapping_add(8712), 56);
			v67 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
			v68 = fla((fp as u64).wrapping_add(8752), 56);
			v69 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
			v70 = i91d7734367c174b1(cx, fp.wrapping_add(23040), v62, a0, a1, v65, v67);
			v71 = ief26ff6469110003(cx, fp.wrapping_add(23040), v62, splat64(a1 as u64), v57);
			v72 = i8b608c5a8c51bedb(cx, fp.wrapping_add(23040), v62, splat64(a0 as u64), splat64(a1 as u64), v57);
			v73 = ib798bd5e5b5af700(cx, fp.wrapping_add(23040), v62, splat64(a1 as u64), v57);
			v75 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 as i64);
			v78 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 as i64);
			v81 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 as i64);
			(v87, v88, v89, v90) = (v62, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v91 = any(&v87);
					if v91 {
						v128 = clt_r(splat(v88 as u32), v69);
						v129 = and_r(v87, v128);
						v130 = any(&v129);
						if v130 {
							'b14: {
								v133 = i99bb09bf86fb25f8(cx, fp.wrapping_add(23040), v129, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v88 as u32));
								v134 = ibb2f50613f149b10(cx, fp.wrapping_add(23040), v129, splat64(a0 as u64), splat64(a1 as u64), v57, v133);
								v135 = i882deb46eed78ebe(cx, fp.wrapping_add(23040), v129, a1, v134);
								v137 = ceq_r(v135, R([vdupq_n_u32(0); 1]));
								v138 = and_r(v129, v137);
								v139 = any(&v138);
								if v139 {
									v143 = bsl_r(v138, add_r(v89, splat(1u32 as u32)), v89);
									v144 = fla((fp as u64).wrapping_add(8748), 56);
									v145 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v146 = cgt_r(v145, splat(0u32 as u32));
									v147 = v146;
									v148 = and_r(v138, v147);
									v149 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v152 = and_r(v146, ceq_r(v143, v149));
									v153 = and_r(v138, v152);
									v154 = bsl_r(v153, splat(v88 as u32), v90);
									(v157, v158) = (v143, v154);
									break 'b14;
								} else {
									(v157, v158) = (v89, v90);
									break 'b14;
								}
							}
							v159 = bic_r(v129, v61);
							v160 = any(&v159);
							if v160 {
								v162 = v88.wrapping_add(1u32);
								(v87, v88, v89, v90) = (v159, v162, v157, v158);
								continue 'l3;
							} else {
								(v93, v94) = (v157, v158);
								break 'b9;
							}
						} else {
							(v93, v94) = (v89, v90);
							break 'b9;
						}
					} else {
						(v93, v94) = (v89, v90);
						break 'b9;
					}
				}
				'b15: {
					v95 = fla((fp as u64).wrapping_add(8732), 56);
					v96 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v97 = ceq_r(v96, splat(0u32 as u32));
					v98 = ceq_r(v70, R([vdupq_n_u32(0); 1]));
					v99 = and_r(v97, v98);
					v100 = v99;
					v101 = and_r(v62, v100);
					v102 = fla((fp as u64).wrapping_add(8748), 56);
					v103 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
					v106 = and_r(v99, ceq_r(v103, add_r(v93, splat(1u32 as u32))));
					v107 = add_r(a4, splat(0u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v107, 1, v62, (lo::<1, 2>(v65)));
					v112 = add_r(a4, splat(4u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v112, 1, v62, (lo::<1, 2>(v67)));
					v117 = add_r(a4, splat(8u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					v120 = lo::<1, 2>(v71);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v62, v120);
					v122 = add_r(a4, splat(12u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					if ((v56 == 4294967295u32)) {
						v167 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v63 {
							v229 = i43177f452e8e4dec(cx, fp.wrapping_add(31232), v62, splat64(a0 as u64), v56, 0u32, v65);
							v231 = ceq_r(v229, splat(4294967295u32 as u32));
							v232 = bic_r(v62, v231);
							v233 = any(&v232);
							if v233 {
								v236 = idb9865bd633de4df(cx, fp.wrapping_add(31232), v232, a0, v56, v229, 1u32);
								v238 = bsl_r(v232, (lo::<1, 2>(v236)), splat(4294967295u32 as u32));
								v167 = v238;
								break 'b15;
							} else {
								v167 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v167 = splat(v36 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v62, v167);
					v169 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v169, 1, v62, v94);
					v173 = v70;
					v174 = bic_r(v62, v173);
					v175 = v106;
					v176 = bic_r(v174, v175);
					v178 = bsl_r(v174, bsl_r(v176, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
					v179 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v181 = ceq_r(v179, splat(1u32 as u32));
					v182 = and_r(v62, v181);
					v183 = bic_r(v182, v173);
					v185 = bsl_r(v182, bsl_r(v183, splat(3u32 as u32), splat(5u32 as u32)), v178);
					v186 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v188 = ceq_r(v186, splat(2u32 as u32));
					v189 = and_r(v62, v188);
					v190 = bic_r(v189, v173);
					v192 = bsl_r(v189, bsl_r(v190, splat(4u32 as u32), splat(6u32 as u32)), v185);
					v193 = add_r(a4, splat(20u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v193, 1, v62, v192);
					v197 = add_r(a4, splat(24u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 1])));
					v200 = bic_r(v62, v175);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v197, 1, v62, add_r(v69, bsl_r(v200, splat(0u32 as u32), splat(1u32 as u32))));
					v204 = add_r(a4, splat(28u32 as u32));
					v206 = add64(splat64(a1 as u64), cat_w(v204, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v204); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v208 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v208, 1, v62, v72);
					v212 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v212, 1, v62, a2);
					v216 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v216, 1, v62, a3);
					v220 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v220, 1, v62, splat(0u32 as u32));
					v224 = fla((fp as u64).wrapping_add(14336), 4);
					v1492 = (fp as u64).wrapping_add(14336);
					{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v62, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v226 = and_r(v62, v175);
					v227 = any(&v226);
					if v227 {
						v241 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v226, splat(7u32 as u32));
						v245 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v245, 1, v226, v120);
						v249 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v249, 1, v226, v72);
						v253 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v253, 1, v226, splat(511u32 as u32));
						v257 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v257, 1, v226, splat(4294967295u32 as u32));
						v261 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v261, 1, v226, splat(4294967295u32 as u32));
						v265 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v265, 1, v226, splat(0u32 as u32));
						(v278, v279, v280, v281, v282) = (v226, 0u32, splat(0u32 as u32), v61, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v283 = any(&v278);
								if v283 {
									v292 = clt_r(splat(v279 as u32), v72);
									v293 = and_r(v278, v292);
									v294 = any(&v293);
									if v294 {
										'b42: {
											v297 = fla((fp as u64).wrapping_add(15616), 8);
											v298 = idbe75c18705a99d6(cx, fp.wrapping_add(23040), v293, splat64(a0 as u64), splat64(a1 as u64), v57, v279, v297);
											v300 = 20u32.wrapping_add(4u32.wrapping_mul(v279));
											v301 = 4u32.wrapping_mul(v300);
											v302 = add_r(a4, splat(v301 as u32));
											v304 = add64(splat64(a1 as u64), cat_w(v302, R([vdupq_n_u32(0); 1])));
											{ let i = words1(v302); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v307 = ceq_r(v298, splat(1u32 as u32));
											v308 = and_r(v293, v307);
											v309 = bic_r(v293, v307);
											v310 = any(&v308);
											if v310 {
												v313 = ld64n((fp as u64).wrapping_add(15616) as u64);
												v314 = i9d9d1a40ada4aaea(cx, fp.wrapping_add(23040), v308, a1, a4, splat(v300 as u32), v313);
												v316 = cne_r(v314, splat(4294967295u32 as u32));
												v317 = and_r(v308, v316);
												v318 = bic_r(v308, v316);
												v319 = bsl_r(v317, splat(3u32 as u32), v298);
												v322 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
												v325 = ld_u32(base_on(&v317, 0u64.wrapping_add((a1 as u64))), ix_on(v317, v322), 1);
												v326 = bsl_r(v317, v325, splat(0u32 as u32));
												v327 = any(&v318);
												if v327 {
													v348 = bsl_r(v318, splat(((65024u32 | v279.wrapping_shl(16u32 as u32))) as u32), v326);
													(v330, v331) = (v319, v348);
													break 'b42;
												} else {
													(v330, v331) = (v319, v326);
													break 'b42;
												}
											} else {
												(v330, v331) = (v298, splat(0u32 as u32));
												break 'b42;
											}
										}
										'b52: {
											v333 = ceq_r(v330, splat(6u32 as u32));
											v334 = and_r(v309, v333);
											v335 = bic_r(v309, v333);
											v336 = bsl_r(v334, splat(6u32 as u32), v280);
											v337 = orr_r(v281, v334);
											v339 = ceq_r(v330, splat(0u32 as u32));
											v340 = and_r(v335, v339);
											v341 = bsl_r(v340, splat(8u32 as u32), v336);
											v342 = orr_r(v337, v340);
											v343 = bic_r(v293, v342);
											v344 = any(&v343);
											if v344 {
												v351 = ceq_r(v330, splat(4u32 as u32));
												v354 = orr_r(v351, ceq_r(v330, splat(5u32 as u32)));
												v355 = and_r(v343, v354);
												v358 = bsl_r(v355, orr_r(v282, splat(1u32.wrapping_shl(v279 as u32) as u32)), v282);
												{ let i = words1(v302); stj_u32(v343, v330, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v361 = 4u32.wrapping_mul(v300.wrapping_add(1u32));
												v362 = add_r(a4, splat(v361 as u32));
												{ let i = words1(v362); stj_u32(v343, v331, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = 4u32.wrapping_mul(v300.wrapping_add(2u32));
												v368 = add_r(a4, splat(v367 as u32));
												v370 = add64(splat64(a1 as u64), cat_w(v368, R([vdupq_n_u32(0); 1])));
												v371 = ld64n((fp as u64).wrapping_add(15616) as u64);
												{ let i = words1(v368); stj_u32(v343, (lo::<1, 2>(v371)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v375 = 4u32.wrapping_mul(v300.wrapping_add(3u32));
												v376 = add_r(a4, splat(v375 as u32));
												v378 = add64(splat64(a1 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
												v379 = ld64n((fp as u64).wrapping_add(15616) as u64);
												{ let i = words1(v376); stj_u32(v343, (lo::<1, 2>(shr64(v379, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v386 = v358;
												break 'b52;
											} else {
												v386 = v282;
												break 'b52;
											}
										}
										if v344 {
											v388 = v279.wrapping_add(1u32);
											(v278, v279, v280, v281, v282) = (v343, v388, v341, v342, v386);
											continue 'l24;
										} else {
											(v285, v286, v287) = (v342, v386, v341);
											break 'b32;
										}
									} else {
										(v285, v286, v287) = (v281, v282, v280);
										break 'b32;
									}
								} else {
									(v285, v286, v287) = (v281, v282, v280);
									break 'b32;
								}
							}
							v288 = bic_r(v226, v285);
							v289 = any(&v288);
							if v289 {
								v391 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v391, 1, v288, v286);
								v398 = bsl_r(v288, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v72))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v288, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v400 = bsl_r(v288, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v271, v272, v273, v274) = (v285, v398, v287, v400);
								break 'b25;
							} else {
								(v271, v272, v273, v274) = (v285, splat(12u32 as u32), v287, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v271, v272, v273, v274) = (v61, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v275 = bic_r(v62, v271);
				v276 = any(&v275);
				if v276 {
					(v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v275, 0u32, splat64(0u64 as u64), v272, v271, v273, splat(v36 as u32), splat(v36 as u32), v274);
					'l33: loop {
						'b45: {
							v414 = any(&v405);
							if v414 {
								v423 = clt_r(splat(v406 as u32), v69);
								v424 = and_r(v405, v423);
								v425 = any(&v424);
								if v425 {
									'b53: {
										v428 = (v406 == 0u32);
										if v428 {
											v432 = bsl_r(v424, cne_r(v94, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v435 = v432;
											break 'b53;
										} else {
											v435 = splat(if v428 { u32::MAX } else { 0 });
											break 'b53;
										}
									}
									'b63: {
										v436 = v435;
										v437 = and_r(v424, v436);
										v438 = bic_r(v424, v436);
										v439 = bsl_r(v437, v94, splat(4294967295u32 as u32));
										v440 = any(&v438);
										if v440 {
											'b66: {
												v442 = (v406 > 0u32);
												if v442 {
													v466 = splat(if v442 { u32::MAX } else { 0 });
													break 'b66;
												} else {
													v464 = bsl_r(v438, cne_r(v94, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
													v466 = v464;
													break 'b66;
												}
											}
											v467 = orr_r(v466, v106);
											(v469, v470, v471) = (v438, 0u32, v439);
											'l70: loop {
												'b83: {
													v472 = any(&v469);
													if v472 {
														v481 = clt_r(splat(v470 as u32), v69);
														v485 = and_r(and_r(v481, ceq_r(v471, splat(4294967295u32 as u32))), v467);
														v486 = and_r(v469, v485);
														v487 = any(&v486);
														if v487 {
															'b99: {
																v490 = (v470 as u64);
																v493 = eq64(and_r(shr64(v407, (v490 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v494 = v493;
																v495 = and_r(v486, v494);
																v496 = any(&v495);
																if v496 {
																	v499 = iedc57061512a7425(cx, fp.wrapping_add(23040), v495, splat64(a0 as u64), splat64(a1 as u64), v57, a4, v408, v470, v70, v106, v71);
																	v500 = bsl_r(v495, v499, v493);
																	v503 = v500;
																	break 'b99;
																} else {
																	v503 = v493;
																	break 'b99;
																}
															}
															v504 = v503;
															v505 = and_r(v486, v504);
															v506 = bsl_r(v505, splat(v470 as u32), v471);
															v507 = bic_r(v486, v409);
															v508 = any(&v507);
															if v508 {
																v510 = v470.wrapping_add(1u32);
																(v469, v470, v471) = (v507, v510, v506);
																continue 'l70;
															} else {
																v474 = v506;
																break 'b83;
															}
														} else {
															v474 = v471;
															break 'b83;
														}
													} else {
														v474 = v471;
														break 'b83;
													}
												}
												v475 = bic_r(v438, v409);
												v477 = ceq_r(v474, splat(4294967295u32 as u32));
												v478 = and_r(v475, v477);
												v479 = any(&v478);
												if v479 {
													(v515, v516, v517) = (v478, 0u32, v474);
													'l100: loop {
														'b113: {
															v518 = any(&v515);
															if v518 {
																v523 = clt_r(splat(v516 as u32), v69);
																v526 = and_r(v523, ceq_r(v517, splat(4294967295u32 as u32)));
																v527 = and_r(v515, v526);
																v528 = any(&v527);
																if v528 {
																	'b126: {
																		v531 = (v516 as u64);
																		v534 = eq64(and_r(shr64(v407, (v531 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v535 = v534;
																		v536 = and_r(v527, v535);
																		v537 = any(&v536);
																		if v537 {
																			v540 = idc3740a7cbdf3f4a(cx, fp.wrapping_add(23040), v536, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v516 as u32), v407, a4, v408);
																			v542 = bsl_r(v536, ceq_r(v540, R([vdupq_n_u32(0); 1])), v534);
																			v545 = v542;
																			break 'b126;
																		} else {
																			v545 = v534;
																			break 'b126;
																		}
																	}
																	v546 = v545;
																	v547 = and_r(v527, v546);
																	v548 = bsl_r(v547, splat(v516 as u32), v517);
																	v549 = bic_r(v527, v409);
																	v550 = any(&v549);
																	if v550 {
																		v552 = v516.wrapping_add(1u32);
																		(v515, v516, v517) = (v549, v552, v548);
																		continue 'l100;
																	} else {
																		v520 = v548;
																		break 'b113;
																	}
																} else {
																	v520 = v517;
																	break 'b113;
																}
															} else {
																v520 = v517;
																break 'b113;
															}
														}
														v521 = bic_r(v478, v409);
														(v555, v556, v557) = (v521, 0u32, v520);
														'l121: loop {
															'b138: {
																v558 = any(&v555);
																if v558 {
																	v562 = clt_r(splat(v556 as u32), v69);
																	v565 = and_r(v562, ceq_r(v557, splat(4294967295u32 as u32)));
																	v566 = and_r(v555, v565);
																	v567 = any(&v566);
																	if v567 {
																		v570 = (v556 as u64);
																		v574 = eq64(and_r(shr64(v407, (v570 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v575 = and_r(v566, v574);
																		v576 = bsl_r(v575, splat(v556 as u32), v557);
																		v577 = bic_r(v566, v409);
																		v578 = any(&v577);
																		if v578 {
																			v581 = v556.wrapping_add(1u32);
																			(v555, v556, v557) = (v577, v581, v576);
																			continue 'l121;
																		} else {
																			v560 = v576;
																			break 'b138;
																		}
																	} else {
																		v560 = v557;
																		break 'b138;
																	}
																} else {
																	v560 = v557;
																	break 'b138;
																}
															}
															'b149: {
																if a7 {
																	v584 = ia186a4ef58121dd7(cx, fp.wrapping_add(23040), v521, splat64(a0 as u64), splat64(a1 as u64), v57, v560);
																	v585 = bsl_r(v521, v584, splat(if a7 { u32::MAX } else { 0 }));
																	v588 = v585;
																	break 'b149;
																} else {
																	v588 = splat(if a7 { u32::MAX } else { 0 });
																	break 'b149;
																}
															}
															v589 = v588;
															v590 = and_r(v521, v589);
															v591 = any(&v590);
															if v591 {
																(v595, v596, v597) = (v590, 0u32, splat(4294967295u32 as u32));
																'l158: loop {
																	'b174: {
																		v598 = any(&v595);
																		if v598 {
																			'b182: {
																				v607 = (v596 < 64u32);
																				if v607 {
																					v611 = bsl_r(v595, ceq_r(v597, splat(4294967295u32 as u32)), splat(if v607 { u32::MAX } else { 0 }));
																					v614 = v611;
																					break 'b182;
																				} else {
																					v614 = splat(if v607 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v615 = v614;
																			v616 = and_r(v595, v615);
																			v617 = any(&v616);
																			if v617 {
																				'b205: {
																					v619 = add_r(a6, splat(v596 as u32));
																					v622 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v616, v619), 1);
																					v623 = v622;
																					v624 = clt_r(v623, v69);
																					v629 = and_r(v624, eq64(and_r(shrv64(v407, and_r(lo::<1, 2>(cat_w(v622, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v630 = v629;
																					v631 = and_r(v616, v630);
																					v632 = any(&v631);
																					if v632 {
																						v635 = ia186a4ef58121dd7(cx, fp.wrapping_add(23040), v631, splat64(a0 as u64), splat64(a1 as u64), v57, v623);
																						v636 = bsl_r(v631, v635, v629);
																						v639 = v636;
																						break 'b205;
																					} else {
																						v639 = v629;
																						break 'b205;
																					}
																				}
																				'b218: {
																					v640 = v639;
																					v641 = and_r(v616, v640);
																					v642 = any(&v641);
																					if v642 {
																						v644 = idc3740a7cbdf3f4a(cx, fp.wrapping_add(23040), v641, splat64(a0 as u64), splat64(a1 as u64), v57, v623, v407, a4, v408);
																						v646 = bsl_r(v641, ceq_r(v644, R([vdupq_n_u32(0); 1])), v639);
																						v649 = v646;
																						break 'b218;
																					} else {
																						v649 = v639;
																						break 'b218;
																					}
																				}
																				v650 = v649;
																				v651 = and_r(v616, v650);
																				v652 = bsl_r(v651, v623, v597);
																				v653 = bic_r(v616, v409);
																				v654 = any(&v653);
																				if v654 {
																					v656 = v596.wrapping_add(1u32);
																					(v595, v596, v597) = (v653, v656, v652);
																					continue 'l158;
																				} else {
																					v600 = v652;
																					break 'b174;
																				}
																			} else {
																				v600 = v597;
																				break 'b174;
																			}
																		} else {
																			v600 = v597;
																			break 'b174;
																		}
																	}
																	v601 = bic_r(v590, v409);
																	v603 = cne_r(v600, splat(4294967295u32 as u32));
																	v604 = and_r(v601, v603);
																	v605 = bsl_r(v604, v600, v560);
																	v445 = v605;
																	break 'b63;
																}
															} else {
																v445 = v560;
																break 'b63;
															}
														}
													}
												} else {
													v445 = v474;
													break 'b63;
												}
											}
										} else {
											v445 = v439;
											break 'b63;
										}
									}
									'b71: {
										v449 = bsl_w(v424, orr_r(v407, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v445, R([vdupq_n_u32(0); 1]))), splat(63)))), v407);
										v450 = i99bb09bf86fb25f8(cx, fp.wrapping_add(23040), v424, splat64(a0 as u64), splat64(a1 as u64), v57, v445);
										v451 = fla((fp as u64).wrapping_add(15872), 4);
										v1490 = (fp as u64).wrapping_add(15872);
										v452 = fla((fp as u64).wrapping_add(16128), 4);
										v1491 = (fp as u64).wrapping_add(16128);
										i853be43a5c4abfc3(cx, fp.wrapping_add(23040), v424, splat64(a0 as u64), splat64(a1 as u64), v57, v450, v1490, v1491);
										v454 = ibb2f50613f149b10(cx, fp.wrapping_add(23040), v424, splat64(a0 as u64), splat64(a1 as u64), v57, v450);
										v455 = i5d3dd329df8c608d(cx, fp.wrapping_add(23040), v424, splat64(a0 as u64), splat64(a1 as u64), v57, v450);
										v456 = i8083d5d976809008(cx, fp.wrapping_add(23040), v424, splat64(a0 as u64), splat64(a1 as u64), v57, v450);
										v458 = eq64(v454, splat64(v82 as u64));
										v459 = and_r(v424, v458);
										v460 = any(&v459);
										if v460 {
											v659 = fla((fp as u64).wrapping_add(17152), 4);
											v1493 = (fp as u64).wrapping_add(17152);
											{ let v = v408; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v459, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v661 = i832c31e4e495236f(cx, fp.wrapping_add(23040), v459, splat64(a0 as u64), splat64(a1 as u64), a4, v408, v65, v67, v450, v1492, v1493);
											v663 = cne_r(v661, splat(0u32 as u32));
											v664 = and_r(v459, v663);
											v665 = bsl_r(v664, v661, v410);
											v666 = orr_r(v409, v664);
											v667 = bic_r(v459, v666);
											v668 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v669 = bsl_r(v667, v668, v408);
											(v672, v673, v674, v675) = (v667, v666, v669, v665);
											break 'b71;
										} else {
											(v672, v673, v674, v675) = (v34, v409, v408, v410);
											break 'b71;
										}
									}
									'b86: {
										v676 = bic_r(v424, v672);
										v677 = bic_r(v676, v673);
										v678 = any(&v677);
										if v678 {
											'b95: {
												if v428 {
													v692 = bsl_r(v677, cne_r(v94, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
													v695 = v692;
													break 'b95;
												} else {
													v695 = splat(if v428 { u32::MAX } else { 0 });
													break 'b95;
												}
											}
											v696 = ceq_r(v94, splat(4294967295u32 as u32));
											v697 = eq64(v454, splat64(v76 as u64));
											v699 = orr_r(v696, v697);
											v700 = bic_r(v677, v699);
											v701 = v695;
											v702 = bic_r(v700, v701);
											v704 = clt_r(v445, v94);
											v705 = bic_r(v702, v704);
											v708 = bsl_r(v700, bsl_r(v702, bsl_r(v705, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v710, v711, v712, v713, v714, v715, v716) = (v677, 0u32, v675, v673, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v412);
											'l101: loop {
												'b116: {
													v717 = any(&v710);
													if v717 {
														v728 = clt_r(splat(v711 as u32), v456);
														v729 = and_r(v710, v728);
														v730 = any(&v729);
														if v730 {
															'b131: {
																v733 = fla((fp as u64).wrapping_add(18432), 8);
																v734 = i1bbab52e60e51dd6(cx, fp.wrapping_add(23040), v729, splat64(a0 as u64), splat64(a1 as u64), v57, v450, splat(v711 as u32), v733);
																v736 = ceq_r(v734, splat(0u32 as u32));
																v737 = and_r(v729, v736);
																v738 = bsl_r(v737, splat(8u32 as u32), v712);
																v739 = orr_r(v713, v737);
																v740 = bic_r(v729, v739);
																v741 = any(&v740);
																if v741 {
																	'b139: {
																		v744 = ceq_r(v734, splat(1u32 as u32));
																		v745 = v744;
																		v746 = and_r(v740, v745);
																		v747 = any(&v746);
																		if v747 {
																			v753 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v754 = i9d9d1a40ada4aaea(cx, fp.wrapping_add(23040), v746, a1, a4, v674, v753);
																			v756 = bsl_r(v746, ceq_r(v754, splat(4294967295u32 as u32)), v744);
																			v759 = v756;
																			break 'b139;
																		} else {
																			v759 = v744;
																			break 'b139;
																		}
																	}
																	v760 = v759;
																	v761 = and_r(v740, v760);
																	v762 = bsl_r(v761, splat(if true { u32::MAX } else { 0 }), v714);
																	v764 = ceq_r(v734, splat(6u32 as u32));
																	v765 = and_r(v740, v764);
																	v766 = bsl_r(v765, splat(if true { u32::MAX } else { 0 }), v715);
																	(v750, v751) = (v762, v766);
																	break 'b131;
																} else {
																	(v750, v751) = (v714, v715);
																	break 'b131;
																}
															}
															if v741 {
																v768 = v711.wrapping_add(1u32);
																(v710, v711, v712, v713, v714, v715, v716) = (v740, v768, v738, v739, v750, v751, v734);
																continue 'l101;
															} else {
																(v719, v720, v721, v722, v723) = (v739, v738, v750, v751, v734);
																break 'b116;
															}
														} else {
															(v719, v720, v721, v722, v723) = (v713, v712, v714, v715, v716);
															break 'b116;
														}
													} else {
														(v719, v720, v721, v722, v723) = (v713, v712, v714, v715, v716);
														break 'b116;
													}
												}
												v724 = bic_r(v677, v719);
												v725 = any(&v724);
												if v725 {
													'b142: {
														v771 = v697;
														v772 = bic_r(v724, v771);
														v773 = any(&v772);
														if v773 {
															v776 = i067df48eef16ca5c(cx, fp.wrapping_add(23040), v772, a1, v455, v456);
															v777 = bsl_r(v772, v776, splat(4294967295u32 as u32));
															v780 = v777;
															break 'b142;
														} else {
															v780 = splat(4294967295u32 as u32);
															break 'b142;
														}
													}
													'b151: {
														v781 = and_r(v724, v771);
														v782 = any(&v781);
														if v782 {
															(v791, v792, v793) = (v781, 0u32, splat(4294967295u32 as u32));
															'l150: loop {
																'b161: {
																	v794 = any(&v791);
																	if v794 {
																		'b167: {
																			v815 = (v792 < 6u32);
																			if v815 {
																				v819 = bsl_r(v791, ceq_r(v793, splat(4294967295u32 as u32)), splat(if v815 { u32::MAX } else { 0 }));
																				v822 = v819;
																				break 'b167;
																			} else {
																				v822 = splat(if v815 { u32::MAX } else { 0 });
																				break 'b167;
																			}
																		}
																		v823 = v822;
																		v824 = and_r(v791, v823);
																		v825 = any(&v824);
																		if v825 {
																			'b193: {
																				v831 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v792))) as u64)));
																				v832 = (((v831 as u64)) as *const u32).read_unaligned();
																				v834 = (((v832 as i64)) != (0i64 as i64));
																				if v834 {
																					v837 = (((v831 as u64)) as *const u32).read_unaligned();
																					v840 = bsl_r(v824, eq64(splat64(((v837 as i64)) as u64), v455), splat(if v834 { u32::MAX } else { 0 }));
																					v843 = v840;
																					break 'b193;
																				} else {
																					v843 = splat(if v834 { u32::MAX } else { 0 });
																					break 'b193;
																				}
																			}
																			v844 = v843;
																			v845 = and_r(v824, v844);
																			v846 = bsl_r(v845, splat(v792 as u32), v793);
																			v847 = bic_r(v824, v719);
																			v848 = any(&v847);
																			if v848 {
																				v850 = v792.wrapping_add(1u32);
																				(v791, v792, v793) = (v847, v850, v846);
																				continue 'l150;
																			} else {
																				v796 = v846;
																				break 'b161;
																			}
																		} else {
																			v796 = v793;
																			break 'b161;
																		}
																	} else {
																		v796 = v793;
																		break 'b161;
																	}
																}
																v797 = bic_r(v781, v719);
																v799 = ceq_r(v796, splat(4294967295u32 as u32));
																v800 = and_r(v797, v799);
																v801 = bsl_r(v800, splat(7u32 as u32), v720);
																v802 = orr_r(v719, v800);
																v803 = bic_r(v797, v672);
																v804 = bic_r(v803, v802);
																v806 = orr_r(v721, v722);
																v807 = and_r(v804, v806);
																v808 = bsl_r(v807, splat(5u32 as u32), v801);
																v809 = orr_r(v802, v807);
																v810 = bic_r(v804, v672);
																v811 = bic_r(v810, v809);
																v812 = bsl_r(v811, splat(5u32 as u32), v411);
																v813 = bsl_r(v811, v796, v723);
																(v786, v787, v788, v789) = (v808, v809, v812, v813);
																break 'b151;
															}
														} else {
															(v786, v787, v788, v789) = (v720, v719, v411, v723);
															break 'b151;
														}
													}
													'b164: {
														if v773 {
															v854 = eq64(v454, splat64(v79 as u64));
															v855 = and_r(v772, v854);
															v856 = bic_r(v772, v854);
															v859 = and_r(ceq_r(v695, R([vdupq_n_u32(0); 1])), v721);
															v860 = and_r(v855, v859);
															v861 = bsl_r(v860, splat(4u32 as u32), v786);
															v862 = orr_r(v787, v860);
															v863 = bic_r(v855, v672);
															v864 = bic_r(v863, v862);
															v865 = bic_r(v864, v701);
															v867 = bsl_r(v864, bsl_r(v865, splat(4u32 as u32), splat(1u32 as u32)), v788);
															v869 = ceq_r(v780, splat(4294967295u32 as u32));
															v870 = bic_r(v864, v869);
															v872 = bsl_r(v864, bsl_r(v870, v780, splat(255u32 as u32)), v789);
															v873 = bsl_r(v864, splat(1u32 as u32), splat(0u32 as u32));
															v874 = any(&v856);
															if v874 {
																'b179: {
																	v886 = and_r(v722, v98);
																	v889 = orr_r(v721, and_r(v886, ceq_r(v106, R([vdupq_n_u32(0); 1]))));
																	v890 = v889;
																	v891 = bic_r(v856, v890);
																	v892 = any(&v891);
																	if v892 {
																		'b187: {
																			v895 = v98;
																			v896 = and_r(v891, v895);
																			v897 = any(&v896);
																			if v897 {
																				'b194: {
																					v914 = eq64(v455, v71);
																					v915 = v914;
																					v916 = bic_r(v896, v915);
																					v917 = any(&v916);
																					if v917 {
																						v923 = i9d0f0ad6e62f793b(cx, fp.wrapping_add(23040), v916, a0, v455);
																						v924 = bsl_r(v916, v923, v914);
																						v927 = v924;
																						break 'b194;
																					} else {
																						v927 = v914;
																						break 'b194;
																					}
																				}
																				v928 = bsl_r(v896, v927, v98);
																				v920 = v928;
																				break 'b187;
																			} else {
																				v920 = v98;
																				break 'b187;
																			}
																		}
																		v921 = bsl_r(v891, v920, v889);
																		v900 = v921;
																		break 'b179;
																	} else {
																		v900 = v889;
																		break 'b179;
																	}
																}
																v903 = orr_r(v695, and_r(v900, v413));
																v904 = bic_r(v856, v903);
																v905 = v900;
																v906 = bic_r(v904, v905);
																v909 = bsl_r(v856, bsl_r(v904, bsl_r(v906, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v867);
																v910 = bic_r(v856, v869);
																v912 = bsl_r(v856, bsl_r(v910, v780, splat(255u32 as u32)), v872);
																(v877, v878, v879, v880, v881) = (v862, v909, v912, v873, v861);
																break 'b164;
															} else {
																(v877, v878, v879, v880, v881) = (v862, v867, v872, v873, v861);
																break 'b164;
															}
														} else {
															(v877, v878, v879, v880, v881) = (v787, v788, v789, splat(0u32 as u32), v786);
															break 'b164;
														}
													}
													v882 = bic_r(v724, v672);
													v883 = bic_r(v882, v877);
													v884 = any(&v883);
													if v884 {
														'b190: {
															v930 = ceq_r(v878, splat(1u32 as u32));
															v933 = orr_r(v930, ceq_r(v878, splat(2u32 as u32)));
															v934 = and_r(v883, v933);
															v935 = any(&v934);
															if v935 {
																'b195: {
																	v939 = ceq_r(v780, splat(4294967295u32 as u32));
																	v940 = bic_r(v934, v939);
																	v941 = any(&v940);
																	if v941 {
																		v953 = ceq_r(v780, splat(2u32 as u32));
																		v954 = bic_r(v940, v953);
																		v956 = ceq_r(v780, splat(3u32 as u32));
																		v957 = bic_r(v954, v956);
																		v959 = ceq_r(v780, splat(6u32 as u32));
																		v960 = bic_r(v957, v959);
																		v964 = bsl_r(v940, bsl_r(v954, bsl_r(v957, bsl_r(v960, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v967 = v964;
																		break 'b195;
																	} else {
																		v967 = splat(4294967295u32 as u32);
																		break 'b195;
																	}
																}
																'b208: {
																	v969 = cne_r(v967, splat(4294967295u32 as u32));
																	v970 = and_r(v934, v969);
																	v971 = any(&v970);
																	if v971 {
																		v973 = fla((fp as u64).wrapping_add(20224), 8);
																		v974 = i1bbab52e60e51dd6(cx, fp.wrapping_add(23040), v970, splat64(a0 as u64), splat64(a1 as u64), v57, v450, v967, v973);
																		v976 = ceq_r(v974, splat(1u32 as u32));
																		v977 = and_r(v970, v976);
																		v978 = any(&v977);
																		if v978 {
																			v988 = ld64n((fp as u64).wrapping_add(20224) as u64);
																			v989 = i9d9d1a40ada4aaea(cx, fp.wrapping_add(23040), v977, a1, a4, v674, v988);
																			v991 = cne_r(v989, splat(4294967295u32 as u32));
																			v992 = and_r(v977, v991);
																			v993 = any(&v992);
																			if v993 {
																				'b227: {
																					v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v989, splat(1u32 as u32))));
																					v1001 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v992, v998), 1);
																					v1003 = and_r(R([{ let r = 0usize; vshlq_u32(v1001.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																					v1004 = clt_r(v1003, splat(6u32 as u32));
																					v1005 = v1004;
																					v1006 = and_r(v992, v1005);
																					v1007 = any(&v1006);
																					if v1007 {
																						v1011 = and_r(R([{ let r = 0usize; vshlq_u32(v1001.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																						v1013 = ceq_r(v1003, splat(2u32 as u32));
																						v1014 = bic_r(v1006, v1013);
																						v1016 = ceq_r(v1003, splat(3u32 as u32));
																						v1017 = bic_r(v1014, v1016);
																						v1019 = ceq_r(v1003, splat(6u32 as u32));
																						v1020 = bic_r(v1017, v1019);
																						v1025 = bsl_r(v1006, ceq_r(v1011, bsl_r(v1014, bsl_r(v1017, bsl_r(v1020, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1004);
																						v1028 = v1025;
																						break 'b227;
																					} else {
																						v1028 = v1004;
																						break 'b227;
																					}
																				}
																				v1029 = v1028;
																				v1030 = and_r(v992, v1029);
																				v1031 = bsl_r(v1030, v1001, splat(4294967295u32 as u32));
																				v981 = v1031;
																				break 'b208;
																			} else {
																				v981 = splat(4294967295u32 as u32);
																				break 'b208;
																			}
																		} else {
																			v981 = splat(4294967295u32 as u32);
																			break 'b208;
																		}
																	} else {
																		v981 = splat(4294967295u32 as u32);
																		break 'b208;
																	}
																}
																'b221: {
																	v983 = cne_r(v981, splat(4294967295u32 as u32));
																	v984 = and_r(v934, v983);
																	v985 = bic_r(v934, v983);
																	v986 = any(&v984);
																	if v986 {
																		v1034 = bsl_r(v984, and_r(v981, splat(255u32 as u32)), splat(255u32 as u32));
																		v1037 = v1034;
																		break 'b221;
																	} else {
																		v1037 = splat(255u32 as u32);
																		break 'b221;
																	}
																}
																v1042 = orr_r(ceq_r(and_r(v70, ceq_r(v780, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v695);
																v1043 = and_r(v985, v1042);
																v1044 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																v1045 = bsl_r(v1043, v1044, splat(4294967295u32 as u32));
																v1046 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																v1047 = bsl_r(v1043, v1046, v1037);
																v1048 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																{ let v = add_r(v1048, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1043, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
																(v944, v945) = (v1045, v1047);
																break 'b190;
															} else {
																(v944, v945) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b190;
															}
														}
														'b204: {
															v946 = i6ee8e5f83e7e6523(cx, fp.wrapping_add(23040), v883, splat64(a0 as u64), splat64(a1 as u64), v57, v450);
															v948 = ceq_r(v946, splat(4294967295u32 as u32));
															v949 = bic_r(v883, v948);
															v950 = any(&v949);
															if v950 {
																v1052 = add_r(v946, splat(12u32 as u32));
																v1055 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v949, v1052), 1);
																v1056 = bsl_r(v949, v1055, splat(0u32 as u32));
																v1059 = v1056;
																break 'b204;
															} else {
																v1059 = splat(0u32 as u32);
																break 'b204;
															}
														}
														v1060 = ia7e5954ddc70b626(cx, fp.wrapping_add(23040), v883, splat64(a0 as u64), splat64(a1 as u64), v57, v450);
														v1062 = add_r(a4, mul_r(splat(4u32 as u32), v674));
														{ let i = words1(v1062); stj_u32(v883, v878, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1068 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(1u32 as u32))));
														v1070 = add64(splat64(a1 as u64), cat_w(v1068, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1068); stj_u32(v883, (lo::<1, 2>(v455)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1075 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(2u32 as u32))));
														{ let i = words1(v1075); stj_u32(v883, v456, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1081 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(4u32 as u32))));
														v1083 = add64(splat64(a1 as u64), cat_w(v1081, R([vdupq_n_u32(0); 1])));
														v1084 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														{ let i = words1(v1081); stj_u32(v883, (lo::<1, 2>(v1084)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1089 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(5u32 as u32))));
														v1091 = add64(splat64(a1 as u64), cat_w(v1089, R([vdupq_n_u32(0); 1])));
														v1092 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														{ let i = words1(v1089); stj_u32(v883, (lo::<1, 2>(v1092)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1097 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(6u32 as u32))));
														{ let i = words1(v1097); stj_u32(v883, v944, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1102, v1103, v1104) = (v883, 0u32, splat(0u32 as u32));
														'l209: loop {
															'b224: {
																v1105 = any(&v1102);
																if v1105 {
																	v1145 = clt_r(splat(v1103 as u32), v456);
																	v1146 = and_r(v1102, v1145);
																	v1147 = any(&v1146);
																	if v1147 {
																		'b232: {
																			v1150 = fla((fp as u64).wrapping_add(20992), 8);
																			v1151 = i1bbab52e60e51dd6(cx, fp.wrapping_add(23040), v1146, splat64(a0 as u64), splat64(a1 as u64), v57, v450, splat(v1103 as u32), v1150);
																			v1152 = add_r(v674, splat(8u32 as u32));
																			v1154 = add_r(v1152, splat(4u32.wrapping_mul(v1103) as u32));
																			v1156 = add_r(a4, mul_r(splat(4u32 as u32), v1154));
																			v1158 = add64(splat64(a1 as u64), cat_w(v1156, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1156); stj_u32(v1146, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1161 = ceq_r(v1151, splat(1u32 as u32));
																			v1162 = and_r(v1146, v1161);
																			v1163 = any(&v1162);
																			if v1163 {
																				v1166 = ld64n((fp as u64).wrapping_add(20992) as u64);
																				v1167 = i9d9d1a40ada4aaea(cx, fp.wrapping_add(23040), v1162, a1, a4, v1154, v1166);
																				v1168 = cne_r(v1167, splat(4294967295u32 as u32));
																				v1171 = and_r(v1168, cge_r(v1167, v674));
																				v1172 = and_r(v1162, v1171);
																				v1173 = bic_r(v1162, v1171);
																				v1174 = bsl_r(v1172, splat(3u32 as u32), v1151);
																				v1177 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1167, splat(1u32 as u32))));
																				v1179 = add64(splat64(a1 as u64), cat_w(v1177, R([vdupq_n_u32(0); 1])));
																				v1180 = ld_u32(base_on(&v1172, 0u64.wrapping_add((a1 as u64))), ix_on(v1172, v1177), 1);
																				v1181 = bsl_r(v1172, v1180, splat(0u32 as u32));
																				v1182 = any(&v1173);
																				if v1182 {
																					v1225 = v1168;
																					v1226 = and_r(v1173, v1225);
																					v1227 = bic_r(v1173, v1225);
																					v1228 = bsl_r(v1226, splat(2u32 as u32), v1174);
																					v1229 = ld_u32(base_on(&v1226, 0u64.wrapping_add((a1 as u64))), ix_on(v1226, v1177), 1);
																					v1230 = bsl_r(v1226, v1229, v1181);
																					v1231 = any(&v1227);
																					if v1231 {
																						'b239: {
																							v1235 = and_r(v70, cne_r(v780, splat(4294967295u32 as u32)));
																							v1238 = and_r(v1235, splat(if ((v1103 == 0u32)) { u32::MAX } else { 0 }));
																							v1239 = and_r(v1227, v1238);
																							v1240 = bic_r(v1227, v1238);
																							v1241 = any(&v1239);
																							if v1241 {
																								v1244 = bsl_r(v1239, splat(65535u32 as u32), v1230);
																								v1247 = v1244;
																								break 'b239;
																							} else {
																								v1247 = v1230;
																								break 'b239;
																							}
																						}
																						v1248 = any(&v1240);
																						if v1248 {
																							v1251 = ceq_r(v780, splat(4294967295u32 as u32));
																							v1252 = bic_r(v1240, v1251);
																							v1255 = orr_r(v945, R([{ let r = 0usize; vshlq_u32(bsl_r(v1252, v780, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
																							v1258 = bsl_r(v1240, orr_r(v1255, splat(v1103.wrapping_shl(16u32 as u32) as u32)), v1247);
																							(v1185, v1186) = (v1228, v1258);
																							break 'b232;
																						} else {
																							(v1185, v1186) = (v1228, v1247);
																							break 'b232;
																						}
																					} else {
																						(v1185, v1186) = (v1228, v1230);
																						break 'b232;
																					}
																				} else {
																					(v1185, v1186) = (v1174, v1181);
																					break 'b232;
																				}
																			} else {
																				(v1185, v1186) = (v1151, splat(0u32 as u32));
																				break 'b232;
																			}
																		}
																		v1187 = ceq_r(v1185, splat(2u32 as u32));
																		v1189 = orr_r(v1187, ceq_r(v1185, splat(4u32 as u32)));
																		v1192 = orr_r(v1189, ceq_r(v1185, splat(5u32 as u32)));
																		v1193 = and_r(v1146, v1192);
																		v1196 = bsl_r(v1193, orr_r(v1104, splat(1u32.wrapping_shl(v1103 as u32) as u32)), v1104);
																		{ let i = words1(v1156); stj_u32(v1146, v1185, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1200 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(1u32 as u32))));
																		{ let i = words1(v1200); stj_u32(v1146, v1186, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1206 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(2u32 as u32))));
																		v1208 = add64(splat64(a1 as u64), cat_w(v1206, R([vdupq_n_u32(0); 1])));
																		v1209 = ld64n((fp as u64).wrapping_add(20992) as u64);
																		{ let i = words1(v1206); stj_u32(v1146, (lo::<1, 2>(v1209)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1214 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(3u32 as u32))));
																		v1216 = add64(splat64(a1 as u64), cat_w(v1214, R([vdupq_n_u32(0); 1])));
																		v1217 = ld64n((fp as u64).wrapping_add(20992) as u64);
																		{ let i = words1(v1214); stj_u32(v1146, (lo::<1, 2>(shr64(v1217, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1222 = bic_r(v1146, v877);
																		v1223 = any(&v1222);
																		if v1223 {
																			v1261 = v1103.wrapping_add(1u32);
																			(v1102, v1103, v1104) = (v1222, v1261, v1196);
																			continue 'l209;
																		} else {
																			v1107 = v1196;
																			break 'b224;
																		}
																	} else {
																		v1107 = v1104;
																		break 'b224;
																	}
																} else {
																	v1107 = v1104;
																	break 'b224;
																}
															}
															v1109 = sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1059.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32));
															v1112 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(3u32 as u32))));
															v1114 = add64(splat64(a1 as u64), cat_w(v1112, R([vdupq_n_u32(0); 1])));
															v1116 = orr_r(v879, R([{ let r = 0usize; vshlq_u32(v708.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
															v1118 = orr_r(v1116, R([{ let r = 0usize; vshlq_u32(v880.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
															v1120 = ceq_r(and_r(v1107, v1109), v1109);
															v1124 = and_r(v1060, orr_r(v1120, ceq_r(v708, splat(2u32 as u32))));
															v1125 = bic_r(v883, v1124);
															{ let i = words1(v1112); stj_u32(v883, orr_r(v1118, bsl_r(v1125, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(7u32 as u32))));
															{ let i = words1(v1131); stj_u32(v883, v1107, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1138 = bsl_r(v883, add_r(v674, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v456))), v674);
															v1140 = ne64(v454, splat64(v76 as u64));
															v1141 = and_r(v883, v1140);
															v1142 = bsl_r(v1141, splat(if false { u32::MAX } else { 0 }), v413);
															(v682, v683, v684, v685, v686, v687) = (v877, v1138, v881, v878, v879, v1142);
															break 'b86;
														}
													} else {
														(v682, v683, v684, v685, v686, v687) = (v877, v674, v881, v878, v879, v413);
														break 'b86;
													}
												} else {
													(v682, v683, v684, v685, v686, v687) = (v719, v674, v720, v411, v723, v413);
													break 'b86;
												}
											}
										} else {
											(v682, v683, v684, v685, v686, v687) = (v673, v674, v675, v411, v412, v413);
											break 'b86;
										}
									}
									v688 = bic_r(v424, v682);
									v689 = any(&v688);
									if v689 {
										v1264 = v406.wrapping_add(1u32);
										(v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v688, v1264, v449, v683, v682, v684, v685, v686, v687);
										continue 'l33;
									} else {
										(v416, v417, v418) = (v682, v683, v684);
										break 'b45;
									}
								} else {
									(v416, v417, v418) = (v409, v408, v410);
									break 'b45;
								}
							} else {
								(v416, v417, v418) = (v409, v408, v410);
								break 'b45;
							}
						}
						v419 = bic_r(v275, v416);
						v420 = any(&v419);
						if v420 {
							'b60: {
								v1267 = and_r(v419, v175);
								v1268 = any(&v1267);
								if v1268 {
									v1272 = add_r(a4, mul_r(splat(4u32 as u32), v417));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1272, 1, v1267, splat(8u32 as u32));
									v1278 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1278, 1, v1267, v120);
									v1284 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1284, 1, v1267, splat(0u32 as u32));
									v1290 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1290, 1, v1267, splat(255u32 as u32));
									v1296 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1296, 1, v1267, splat(4294967295u32 as u32));
									v1302 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1302, 1, v1267, splat(4294967295u32 as u32));
									v1308 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1308, 1, v1267, splat(4294967295u32 as u32));
									v1314 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1314, 1, v1267, splat(0u32 as u32));
									v1318 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let i = words1(v204); stj_u32(v1267, v1318, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1320 = bsl_r(v1267, splat(0u32 as u32), v418);
									v1321 = orr_r(v416, v1267);
									(v1324, v1325) = (v1321, v1320);
									break 'b60;
								} else {
									(v1324, v1325) = (v416, v418);
									break 'b60;
								}
							}
							v1326 = bic_r(v419, v1324);
							v1327 = any(&v1326);
							if v1327 {
								v1330 = add_r(a4, mul_r(splat(4u32 as u32), v417));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1330, 1, v1326, splat(6u32 as u32));
								v1336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1336, 1, v1326, v120);
								v1342 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1342, 1, v1326, v72);
								v1348 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(3u32 as u32))));
								v1350 = add64(splat64(a1 as u64), cat_w(v1348, R([vdupq_n_u32(0); 1])));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1348, 1, v1326, orr_r(splat(255u32 as u32), v73));
								v1355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1355, 1, v1326, splat(4294967295u32 as u32));
								v1361 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1361, 1, v1326, splat(4294967295u32 as u32));
								v1367 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1367, 1, v1326, splat(4294967295u32 as u32));
								(v1373, v1374, v1375, v1376, v1377) = (v1326, 0u32, v1325, v1324, splat(0u32 as u32));
								'l69: loop {
									'b80: {
										v1378 = any(&v1373);
										if v1378 {
											v1387 = clt_r(splat(v1374 as u32), v72);
											v1388 = and_r(v1373, v1387);
											v1389 = any(&v1388);
											if v1389 {
												'b98: {
													v1392 = fla((fp as u64).wrapping_add(15616), 8);
													v1393 = idbe75c18705a99d6(cx, fp.wrapping_add(23040), v1388, splat64(a0 as u64), splat64(a1 as u64), v57, v1374, v1392);
													v1394 = add_r(v417, splat(8u32 as u32));
													v1396 = add_r(v1394, splat(4u32.wrapping_mul(v1374) as u32));
													v1398 = ceq_r(v1393, splat(1u32 as u32));
													v1399 = and_r(v1388, v1398);
													v1400 = bic_r(v1388, v1398);
													v1401 = any(&v1399);
													if v1401 {
														v1404 = ld64n((fp as u64).wrapping_add(15616) as u64);
														v1405 = i9d9d1a40ada4aaea(cx, fp.wrapping_add(23040), v1399, a1, a4, v417, v1404);
														v1407 = ceq_r(v1405, splat(4294967295u32 as u32));
														v1408 = and_r(v1399, v1407);
														v1409 = bsl_r(v1408, splat(6u32 as u32), v1375);
														v1410 = orr_r(v1376, v1408);
														v1411 = bic_r(v1399, v1410);
														v1412 = bsl_r(v1411, splat(2u32 as u32), v1393);
														v1415 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32))));
														v1418 = ld_u32(base_on(&v1411, 0u64.wrapping_add((a1 as u64))), ix_on(v1411, v1415), 1);
														v1419 = bsl_r(v1411, v1418, splat(0u32 as u32));
														(v1422, v1423, v1424, v1425) = (v1412, v1409, v1410, v1419);
														break 'b98;
													} else {
														(v1422, v1423, v1424, v1425) = (v1393, v1375, v1376, splat(0u32 as u32));
														break 'b98;
													}
												}
												'b110: {
													v1427 = ceq_r(v1422, splat(6u32 as u32));
													v1428 = and_r(v1400, v1427);
													v1429 = bic_r(v1400, v1427);
													v1430 = bsl_r(v1428, splat(6u32 as u32), v1423);
													v1431 = orr_r(v1424, v1428);
													v1433 = ceq_r(v1422, splat(0u32 as u32));
													v1434 = and_r(v1429, v1433);
													v1435 = bsl_r(v1434, splat(8u32 as u32), v1430);
													v1436 = orr_r(v1431, v1434);
													v1437 = bic_r(v1388, v1436);
													v1438 = any(&v1437);
													if v1438 {
														v1442 = bsl_r(v1437, orr_r(v1377, splat(1u32.wrapping_shl(v1374 as u32) as u32)), v1377);
														v1444 = add_r(a4, mul_r(splat(4u32 as u32), v1396));
														{ let i = words1(v1444); stj_u32(v1437, v1422, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1450 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(1u32 as u32))));
														{ let i = words1(v1450); stj_u32(v1437, v1425, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(2u32 as u32))));
														v1458 = add64(splat64(a1 as u64), cat_w(v1456, R([vdupq_n_u32(0); 1])));
														v1459 = ld64n((fp as u64).wrapping_add(15616) as u64);
														{ let i = words1(v1456); stj_u32(v1437, (lo::<1, 2>(v1459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1464 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(3u32 as u32))));
														v1466 = add64(splat64(a1 as u64), cat_w(v1464, R([vdupq_n_u32(0); 1])));
														v1467 = ld64n((fp as u64).wrapping_add(15616) as u64);
														{ let i = words1(v1464); stj_u32(v1437, (lo::<1, 2>(shr64(v1467, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1474 = v1442;
														break 'b110;
													} else {
														v1474 = v1377;
														break 'b110;
													}
												}
												if v1438 {
													v1476 = v1374.wrapping_add(1u32);
													(v1373, v1374, v1375, v1376, v1377) = (v1437, v1476, v1435, v1436, v1474);
													continue 'l69;
												} else {
													(v1380, v1381, v1382) = (v1436, v1474, v1435);
													break 'b80;
												}
											} else {
												(v1380, v1381, v1382) = (v1376, v1377, v1375);
												break 'b80;
											}
										} else {
											(v1380, v1381, v1382) = (v1376, v1377, v1375);
											break 'b80;
										}
									}
									v1383 = bic_r(v1326, v1380);
									v1384 = any(&v1383);
									if v1384 {
										v1481 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1481, 1, v1383, v1381);
										v1485 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let i = words1(v204); stj_u32(v1383, v1485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1487 = bsl_r(v1383, splat(0u32 as u32), v1382);
										v85 = v1487;
										break 'b4;
									} else {
										v85 = v1382;
										break 'b4;
									}
								}
							} else {
								v85 = v1325;
								break 'b4;
							}
						} else {
							v85 = v418;
							break 'b4;
						}
					}
				} else {
					v85 = v273;
					break 'b4;
				}
			}
		} else {
			v85 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v85;
}

