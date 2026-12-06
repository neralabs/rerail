//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8aac2c1a14e9ee61(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ie0f31f32b53b999f(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i21153c6e1143428c(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				i77b13e3da9cd32c4(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				ideef718924289abd(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i97bcc177db078f7c(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_below`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8acbc7e7ea4ce969(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	'b3: {
		v1 = k;
		v16 = cne_r(a3, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(208u64 as u64));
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
		v49 = lda_u32_o(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(256u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a1, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a1, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b177759fdffe8ca(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v66: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v326: u64;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v337: bool;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u32;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v362: u64;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v371: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v504: u32;
	let mut v508: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v291: u32;
	let mut v312: u32;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v402: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v416: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v419: u64;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v417: bool;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v502: R<2>;
	let mut v443: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v457: R<2>;
	let mut v459: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v66 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(33792), v17);
	v79 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ia215259217eebe44(cx, fp.wrapping_add(33792), v17, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i6506bd37c82c5674(cx, fp.wrapping_add(33792), v17, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v17, v123);
			v125 = bic_r(v17, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v125, v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i077aac97d3d8967b(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = id9c2061abe392fe3(cx, fp.wrapping_add(33792), v160, v130, v175, v164);
						v177 = v145.wrapping_add(320u64);
						v178 = (((v177 as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v160, v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v160, v76, v185);
						v188 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v189 = if4d177b29973b08b(cx, fp.wrapping_add(33792), v160, v76, v188);
						v190 = (fp as u64).wrapping_add(24576);
						i2eaf1d84988a9335(cx, fp.wrapping_add(33792), v160, v90, v183, v186, 5u32, v166, 2u32, v189);
						v192 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 56);
						core::ptr::copy((v190 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v196 = (((v190.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v197 = (((v146 as u64)) as *const u32).read_unaligned();
						v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v116), splat(2u32 as u32))));
						v204 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v201), 1);
						v205 = v204;
						v206 = i8a34eaca595ba1ce(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164);
						v207 = cne_r(v206, splat(4294967295u32 as u32));
						v208 = i1ad61a3ceb26c9f0(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164, v166);
						v209 = icca680232b89eff3(cx, fp.wrapping_add(33792), v160, v76, v130, v133, v136, v139, v180, v142, v116, v176, v208);
						v210 = and_r(v209, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v213, v214, v215, v216, v217) = (v160, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v218 = v145.wrapping_add(384u64);
										v219 = mul_r(splat(16u32 as u32), v214);
										v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 2])));
										v222 = { let mut b = bits(&v213); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v224 = ceq_r(v222, splat(0u32 as u32));
										v225 = and_r(v213, v224);
										v226 = any(&v225);
										if v226 {
											v237 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v116, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v238 = bsl_r(v225, v237, v222);
											v241 = v238;
											break 'b24;
										} else {
											v241 = v222;
											break 'b24;
										}
									}
									'b31: {
										v243 = ceq_r(v241, splat(0u32 as u32));
										v244 = and_r(v213, v243);
										v245 = any(&v244);
										if v245 {
											v247 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
											v248 = (((v177 as u64)) as *const u32).read_unaligned();
											v250 = 384u32.wrapping_add(16u32.wrapping_mul(v248));
											v252 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v253 = 8u32.wrapping_mul(v252);
											v255 = add_r(splat(v250 as u32), mul_r(splat(v253 as u32), v214));
											(v264, v265) = (v244, 0u32);
											'l30: loop {
												'b44: {
													v266 = any(&v264);
													if v266 {
														v271 = add_r(v176, splat(8u32 as u32));
														v274 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v264, v271), 1);
														v276 = clt_r(splat(v265 as u32), v274);
														v277 = and_r(v264, v276);
														v278 = any(&v277);
														if v278 {
															v281 = 8u32.wrapping_mul(v265);
															v282 = add_r(v255, splat(v281 as u32));
															v284 = add64(splat64(v145 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
															v285 = ife657e52e71ffb56(cx, fp.wrapping_add(33792), v277, v76, v130, v133, v136, v139, v180, v142, v116, v176, v265);
															{ let i = words2(v282); stj_u64(v277, v285, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v287 = bic_r(v277, v159);
															v288 = any(&v287);
															if v288 {
																v291 = v265.wrapping_add(1u32);
																(v264, v265) = (v287, v291);
																continue 'l30;
															} else {
																break 'b44;
															}
														} else {
															break 'b44;
														}
													} else {
														break 'b44;
													}
												}
												v268 = bic_r(v244, v159);
												v269 = orr_r(v216, v268);
												(v258, v259) = (v269, v247);
												break 'b31;
											}
										} else {
											(v258, v259) = (v216, v215);
											break 'b31;
										}
									}
									'b45: {
										v260 = bic_r(v213, v258);
										v261 = bic_r(v260, v159);
										v262 = any(&v261);
										if v262 {
											v295 = ie5a902760fe66473(cx, fp.wrapping_add(33792), v261, v76, v130, v133, v136, v139, v180, v142, v116, v176, v208, sub_r(v241, splat(1u32 as u32)), v164, v166);
											v296 = v295;
											v297 = and_r(v261, v296);
											v298 = orr_r(v258, v297);
											v299 = bic_r(v261, v298);
											v300 = bic_r(v299, v159);
											v303 = bsl_r(v300, and_r(add_r(v214, splat(1u32 as u32)), splat(v179 as u32)), v214);
											(v306, v307) = (v298, v303);
											break 'b45;
										} else {
											(v306, v307) = (v258, v214);
											break 'b45;
										}
									}
									v308 = bic_r(v213, v306);
									v309 = bic_r(v308, v159);
									v310 = any(&v309);
									if v310 {
										v312 = v217.wrapping_add(1u32);
										if v310 {
											if ((v312 <= v179)) {
												(v213, v214, v215, v216, v217) = (v309, v307, v259, v306, v312);
												continue 'l17;
											} else {
												(v228, v229) = (v307, v259);
												break 'b16;
											}
										} else {
											(v228, v229) = (v307, v259);
											break 'b16;
										}
									} else {
										(v228, v229) = (v307, v259);
										break 'b16;
									}
								}
							} else {
								(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v320 = v207;
							v321 = and_r(v160, v320);
							v322 = bic_r(v160, v320);
							v323 = any(&v321);
							if v323 {
								v326 = v145.wrapping_add(384u64);
								v329 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
								v331 = add64(splat64(v326 as u64), cat_w(v329, R([vdupq_n_u32(0); 2])));
								{ let mut b = bits(&v321); if b != 0 { let _ix = words2(v329); let _ab: u64 = 0u64.wrapping_add((v326 as u64)); let xs = words2(v205);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v336 = v229;
								break 'b25;
							} else {
								v336 = splat(if v66 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b34: {
							v337 = any(&v322);
							if v337 {
								'b39: {
									v339 = and_r(v208, splat(2147483647u32 as u32));
									v341 = add_r(splat(v166.wrapping_mul(8u32) as u32), v339);
									v343 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v346 = add_r(add_r(splat(v343 as u32), mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32));
									v349 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v322, v346), 1);
									v350 = cne_r(v349, splat(0u32 as u32));
									v351 = v350;
									v352 = and_r(v322, v351);
									v353 = any(&v352);
									if v353 {
										v362 = v145.wrapping_add(384u64);
										v365 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
										v367 = add64(splat64(v362 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
										v368 = i1b1af3bda3ec6cd1(cx, fp.wrapping_add(33792), v352, v76, v130, v139, v180, v142, v116);
										{ let mut b = bits(&v352); if b != 0 { let _ix = words2(v365); let _ab: u64 = 0u64.wrapping_add((v362 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v368))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v375 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
								v376 = and_r(v322, v375);
								v377 = bic_r(v322, v375);
								v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
								v379 = any(&v377);
								if v379 {
									'b58: {
										v383 = and_r(v350, splat(if ((v196 != 0u32)) { u32::MAX } else { 0 }));
										v384 = and_r(v377, v383);
										v385 = bic_r(v377, v383);
										v386 = any(&v384);
										if v386 {
											v389 = fla((fp as u64).wrapping_add(28416), 128);
											v390 = id111f9f2de0fa94b(cx, fp.wrapping_add(33792), v384, splat64(v76 as u64), splat64(v130 as u64), splat64(v133 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v180 as u64), splat64(v142 as u64), v116, v176, v389);
											v391 = iaf366aaa39b86c4d(cx, fp.wrapping_add(33792), v384, splat64(v76 as u64), splat64(v139 as u64), splat64(v180 as u64), v339, v389, v390);
											v393 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v394 = and_r(v384, v393);
											v395 = bic_r(v384, v393);
											v396 = ceq_r(v391, splat(0u32 as u32));
											v397 = bsl_r(v394, v396, v378);
											v398 = any(&v395);
											if v398 {
												'b67: {
													v404 = v396;
													v405 = and_r(v395, v404);
													v406 = bic_r(v395, v404);
													v407 = any(&v405);
													if v407 {
														'b70: {
															v410 = ceq_r(v167, splat(4294967295u32 as u32));
															v411 = v410;
															v412 = bic_r(v405, v411);
															v413 = any(&v412);
															if v413 {
																v419 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v76 as u64) as *const u8, (v419 as u64) as *mut u8, 176);
																v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
																v427 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v412, v424), 1);
																v428 = id44f328a8bcf47ec(cx, fp.wrapping_add(41472), v412, v419, v145, v228, v390, v427);
																v430 = bsl_r(v412, ceq_r(v428, splat(4294967295u32 as u32)), v410);
																v433 = v430;
																break 'b70;
															} else {
																v433 = v410;
																break 'b70;
															}
														}
														v434 = bsl_r(v405, v433, v397);
														v416 = v434;
														break 'b67;
													} else {
														v416 = v397;
														break 'b67;
													}
												}
												v417 = any(&v406);
												if v417 {
													'b76: {
														v437 = ceq_r(and_r(v391, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v438 = v437;
														v439 = and_r(v406, v438);
														v440 = any(&v439);
														if v440 {
															v443 = (fp as u64).wrapping_add(33792);
															core::ptr::copy((v76 as u64) as *const u8, (v443 as u64) as *mut u8, 176);
															v445 = (fp as u64).wrapping_add(39424);
															core::ptr::copy((v180 as u64) as *const u8, (v445 as u64) as *mut u8, 56);
															v447 = (((v445 as u64)) as *const u64).read_unaligned();
															v448 = (fp as u64).wrapping_add(39456);
															v449 = (((v448 as u64)) as *const u32).read_unaligned();
															v450 = add_r(splat(v449 as u32), v339);
															v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v447 as u64))) as *const u32, v450.0[r], v439.0[r]); r += 1; } R(_o) };
															v455 = ie57194e366189d18(cx, fp.wrapping_add(41984), v439, v443, v454);
															v457 = sub_r(and_r(v391, splat(268435455u32 as u32)), splat(1u32 as u32));
															v459 = lda_u64_o(add64(v455, splat64(600u64 as u64)), v439);
															v465 = lda_u32_o(add64(v455, add64(v459, cat_w(mul_r(splat(4u32 as u32), v457), R([vdupq_n_u32(0); 2])))), v439);
															v467 = bsl_r(v439, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v465.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v437);
															v470 = v467;
															break 'b76;
														} else {
															v470 = v437;
															break 'b76;
														}
													}
													v471 = bsl_r(v406, v470, v416);
													v401 = v471;
													break 'b58;
												} else {
													v401 = v416;
													break 'b58;
												}
											} else {
												v401 = v397;
												break 'b58;
											}
										} else {
											v401 = v378;
											break 'b58;
										}
									}
									v402 = any(&v385);
									if v402 {
										'b73: {
											v473 = ceq_r(v167, splat(4294967295u32 as u32));
											v474 = v473;
											v475 = bic_r(v385, v474);
											v476 = any(&v475);
											if v476 {
												v479 = add_r(v176, splat(8u32 as u32));
												v482 = ldg_u32_o((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v475, v479), 1);
												v483 = (fp as u64).wrapping_add(33792);
												core::ptr::copy((v76 as u64) as *const u8, (v483 as u64) as *mut u8, 176);
												v488 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
												v491 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v475, v488), 1);
												v492 = id44f328a8bcf47ec(cx, fp.wrapping_add(41472), v475, v483, v145, v228, v482, v491);
												v493 = cne_r(v492, splat(4294967295u32 as u32));
												v494 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
												v495 = and_r(v493, splat(1));
												v498 = bsl_r(v475, ceq_r(v495, and_r(v494, splat(1))), v473);
												v501 = v498;
												break 'b73;
											} else {
												v501 = v473;
												break 'b73;
											}
										}
										v502 = bsl_r(v385, v501, v401);
										v356 = v502;
										break 'b34;
									} else {
										v356 = v401;
										break 'b34;
									}
								} else {
									v356 = v378;
									break 'b34;
								}
							} else {
								v356 = v336;
								break 'b34;
							}
						}
						v358 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
						v359 = and_r(v160, v358);
						v360 = any(&v359);
						if v360 {
							v504 = (((v146 as u64)) as *const u32).read_unaligned();
							v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v504 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v508, 1, v359, splat(1879048191u32 as u32));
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

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b3191749f003a58(cx: Cx) {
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
	i67843888dc3359eb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b38267cc36bfc12(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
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
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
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
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `merge_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b3add12250a4636(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(40960), v5);
	v60 = (fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(40960), v5, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(40960), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((fp as u64).wrapping_add(27904), 216);
			ie0f31f32b53b999f(cx, fp.wrapping_add(40960), v5, v57, v71, v74, false);
			v128 = fla((fp as u64).wrapping_add(60928), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = if4d177b29973b08b(cx, fp.wrapping_add(40960), v5, v57, v133);
			v135 = fla((fp as u64).wrapping_add(36864), 64);
			i21153c6e1143428c(cx, fp.wrapping_add(40960), v5, v134, v131);
			v137 = fla((fp as u64).wrapping_add(44032), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = if4d177b29973b08b(cx, fp.wrapping_add(40960), v5, v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = i461b9ce87551112e(cx, fp.wrapping_add(40960), v5, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v174 = v151.wrapping_add(v173);
					v176 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v177 = bic_r(v5, v176);
					v179 = i461b9ce87551112e(cx, fp.wrapping_add(40960), v5, bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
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
				if v87 {
					v192 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b54700339a6e8d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = ia73a4b9705865dc0(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i9b18d0e95bd12272(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = icb81523e1dbb6364(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i54b6954780745820(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i9cfb0177e25bec8d(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b5d7e5e385fa66c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i46a82e6bbac143e5(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i979b129a2137f23c(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b7827c7e8b13de2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `po_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8b8905de6b86ea7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v16: R<2>;
	let mut v32: u32;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v391: u64;
	let mut v174: R<4>;
	let mut v382: u64;
	let mut v176: R<4>;
	let mut v385: u64;
	let mut v178: R<4>;
	let mut v388: u64;
	let mut v180: R<4>;
	let mut v393: u64;
	let mut v182: R<4>;
	let mut v384: u64;
	let mut v184: R<4>;
	let mut v387: u64;
	let mut v186: R<4>;
	let mut v390: u64;
	let mut v188: R<4>;
	let mut v383: u64;
	let mut v190: R<4>;
	let mut v386: u64;
	let mut v192: R<4>;
	let mut v389: u64;
	let mut v194: R<4>;
	let mut v392: u64;
	let mut v205: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v332: bool;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v334: R<2>;
	let mut v250: u32;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v251: bool;
	let mut v370: u32;
	let mut v373: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v378: R<2>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	v8 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v32 = 0u32;
	v41 = (l64(a0)[first(&v8) & 7] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v8, v43);
	v45 = (l64(a1)[first(&v8) & 7] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v8, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a2)[first(&v8) & 7] as u64);
	v52 = eq64(a2, splat64(v50 as u64));
	v53 = bic_r(v8, v52);
	v54 = orr_r(v49, v53);
	v55 = (l64(a3)[first(&v8) & 7] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v8, v57);
	v59 = orr_r(v54, v58);
	v60 = (l64(a4)[first(&v8) & 7] as u64);
	v62 = eq64(a4, splat64(v60 as u64));
	v63 = bic_r(v8, v62);
	v64 = orr_r(v59, v63);
	v65 = any(&v64);
	if v65 {
		'b5: {
			v68 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v8);
			v73 = lda_u32_o(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v8);
			v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
			v79 = lda_u32_o(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v83 = lda_u32_o(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v87 = lda_u32_o(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v91 = lda_u32_o(add64(a1, cat_w(add_r(v73, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v94 = add64(a2, cat_w(add_r(v75, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
			v95 = lda_u32(v94, v8);
			sta_u32(v94, v8, splat(0u32 as u32));
			v97 = ceq_r(v83, splat(0u32 as u32));
			v98 = v97;
			v99 = bic_r(v8, v98);
			v105 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v87)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
			v108 = orr_r(v97, cne_r(v105, splat(0u32 as u32)));
			v109 = and_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				sta_u32_o(add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v109, splat(0u32 as u32));
				v120 = v109;
				break 'b5;
			} else {
				v120 = v16;
				break 'b5;
			}
		}
		v121 = bic_r(v8, v120);
		v122 = any(&v121);
		if v122 {
			'b10: {
				v124 = fla((fp as u64).wrapping_add(10240), 64);
				v125 = fla((fp as u64).wrapping_add(12288), 64);
				v126 = (l64(a0)[first(&v121) & 7] as u64);
				v128 = eq64(a0, splat64(v126 as u64));
				v129 = bic_r(v121, v128);
				v130 = (l64(a1)[first(&v121) & 7] as u64);
				v132 = eq64(a1, splat64(v130 as u64));
				v133 = bic_r(v121, v132);
				v134 = orr_r(v129, v133);
				v135 = (l64(a3)[first(&v121) & 7] as u64);
				v137 = eq64(a3, splat64(v135 as u64));
				v138 = bic_r(v121, v137);
				v139 = orr_r(v134, v138);
				v140 = (l64(a2)[first(&v121) & 7] as u64);
				v142 = eq64(a2, splat64(v140 as u64));
				v143 = bic_r(v121, v142);
				v144 = orr_r(v139, v143);
				v145 = any(&v144);
				if v145 {
					i669426c2784ed1b7(cx, fp.wrapping_add(20480), v121, a0, a1, a3, a2, a5, v73);
					v149 = fla((fp as u64).wrapping_add(31232), 64);
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v121, 64);
					break 'b10;
				} else {
					i3f3a4defc7993a7d(cx, fp.wrapping_add(20480), v121, v126, v130, v135, v140, a5, v73);
					v153 = fla((fp as u64).wrapping_add(31232), 64);
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v121, 64);
					break 'b10;
				}
			}
			'b13: {
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12288), &v121, 64);
				v158 = ceq_r(v79, splat(4294967295u32 as u32));
				v159 = bic_r(v121, v158);
				v162 = bsl_w(v159, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v79, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v166 = lda_u32_o(add64(a2, cat_w(add_r(v75, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
				v167 = cat_w(v166, R([vdupq_n_u32(0); 2]));
				v169 = eq64(v167, splat64(0u64 as u64));
				v170 = and_r(v121, v169);
				v171 = bsl_w(v170, splat64(1u64 as u64), v167);
				v172 = fla((fp as u64).wrapping_add(14848), 4);
				v391 = (fp as u64).wrapping_add(14848);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v174 = fla((fp as u64).wrapping_add(15104), 4);
				v382 = (fp as u64).wrapping_add(15104);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v176 = fla((fp as u64).wrapping_add(15360), 4);
				v385 = (fp as u64).wrapping_add(15360);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v178 = fla((fp as u64).wrapping_add(15616), 4);
				v388 = (fp as u64).wrapping_add(15616);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v180 = fla((fp as u64).wrapping_add(16128), 4);
				v393 = (fp as u64).wrapping_add(16128);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v182 = fla((fp as u64).wrapping_add(16384), 4);
				v384 = (fp as u64).wrapping_add(16384);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v184 = fla((fp as u64).wrapping_add(16640), 4);
				v387 = (fp as u64).wrapping_add(16640);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v186 = fla((fp as u64).wrapping_add(16896), 4);
				v390 = (fp as u64).wrapping_add(16896);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v188 = fla((fp as u64).wrapping_add(17152), 4);
				v383 = (fp as u64).wrapping_add(17152);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v190 = fla((fp as u64).wrapping_add(17408), 4);
				v386 = (fp as u64).wrapping_add(17408);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v192 = fla((fp as u64).wrapping_add(17664), 4);
				v389 = (fp as u64).wrapping_add(17664);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v194 = fla((fp as u64).wrapping_add(17920), 4);
				v392 = (fp as u64).wrapping_add(17920);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((a6 != 0u64)) {
					i483fbb86b626e228(cx, fp.wrapping_add(20480), v121, a2, v75, a6, a5);
					v205 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v200 = i36a499fb027c9639(cx, fp.wrapping_add(20480), v121, a0, v124, v162, splat(0u32 as u32), v382, v383, a2, false, v384);
						v201 = v200;
						v202 = and_r(v121, v201);
						v203 = any(&v202);
						if v203 {
							v233 = i36a499fb027c9639(cx, fp.wrapping_add(20480), v202, a0, v124, v162, splat(1u32 as u32), v385, v386, a2, false, v387);
							v234 = bsl_r(v202, v233, v200);
							v237 = v234;
							break 'b17;
						} else {
							v237 = v200;
							break 'b17;
						}
					}
					'b25: {
						v238 = ceq_r(v200, R([vdupq_n_u32(0); 2]));
						v241 = orr_r(v238, ceq_r(v237, R([vdupq_n_u32(0); 2])));
						v242 = and_r(v121, v241);
						v243 = bic_r(v121, v241);
						v244 = any(&v242);
						if v244 {
							ifa3a71a955093f39(cx, fp.wrapping_add(20480), v242, a2, v75);
							{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v242, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v242, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v250 = 3u32;
							break 'b25;
						} else {
							v250 = v32;
							break 'b25;
						}
					}
					v251 = any(&v243);
					if v251 {
						'b35: {
							v253 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v254 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v255 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v256 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v257 = clt_r(v253, v255);
							v258 = ceq_r(v253, v255);
							v262 = orr_r(v257, and_r(v258, lt64(v254, v256)));
							v263 = bic_r(v243, v262);
							v264 = bsl_r(v263, splat(0u32 as u32), splat(1u32 as u32));
							v265 = and_r(v243, v262);
							v266 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v267 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v268 = bsl_w(v263, v267, v266);
							v269 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v271 = bsl_r(v263, v270, v269);
							v273 = bsl_r(v243, bsl_r(v263, splat(1u32 as u32), splat(2u32 as u32)), splat(v250 as u32));
							v274 = ceq_r(v95, splat(2u32 as u32));
							v275 = v274;
							v276 = bic_r(v243, v275);
							v277 = any(&v276);
							if v277 {
								v280 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v282 = ida1944dd57e9d62b(cx, fp.wrapping_add(20480), v276, shr64(v280, (16u64 as u32) % 64), v171);
								v284 = bsl_r(v276, ge64(v282, splat64(250u64 as u64)), v274);
								v287 = v284;
								break 'b35;
							} else {
								v287 = v274;
								break 'b35;
							}
						}
						'b38: {
							v288 = v287;
							v289 = and_r(v243, v288);
							v290 = any(&v289);
							if v290 {
								v294 = i4e0c49d4445bb410(cx, fp.wrapping_add(20480), v289, a0, v124, v162, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
								v295 = bsl_r(v289, v294, v287);
								v298 = v295;
								break 'b38;
							} else {
								v298 = v287;
								break 'b38;
							}
						}
						'b41: {
							v299 = v298;
							v300 = and_r(v243, v299);
							v301 = any(&v300);
							if v301 {
								v303 = i36a499fb027c9639(cx, fp.wrapping_add(20480), v300, a0, v124, v162, splat(2u32 as u32), v388, v389, a2, false, v390);
								v304 = bsl_r(v300, v303, v298);
								v307 = v304;
								break 'b41;
							} else {
								v307 = v298;
								break 'b41;
							}
						}
						'b44: {
							v308 = v307;
							v309 = and_r(v243, v308);
							v310 = any(&v309);
							if v310 {
								v312 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v313 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v314 = clt_r(v312, v271);
								v315 = ceq_r(v312, v271);
								v319 = bsl_r(v309, orr_r(v314, and_r(v315, lt64(v313, v268))), v307);
								v322 = v319;
								break 'b44;
							} else {
								v322 = v307;
								break 'b44;
							}
						}
						v323 = v322;
						v324 = and_r(v243, v323);
						v325 = bsl_r(v324, splat(2u32 as u32), v264);
						v326 = bsl_r(v324, splat(5u32 as u32), v273);
						v327 = i36a499fb027c9639(cx, fp.wrapping_add(20480), v243, a0, v124, v162, v325, v391, v392, a2, true, v393);
						v205 = v326;
						break 'b13;
					} else {
						v205 = splat(v250 as u32);
						break 'b13;
					}
				}
			}
			v208 = add64(a2, cat_w(add_r(v75, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
			v209 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			sta_u64_o(v208, v121, shr64(v209, (16u64 as u32) % 64));
			v214 = add64(a2, cat_w(add_r(v75, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v215 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			sta_u64_o(v214, v121, shr64(v215, (16u64 as u32) % 64));
			v220 = add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u32(v220, v121, v205);
			v224 = add64(a2, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
			v225 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			sta_u32_o(v224, v121, v225);
			v229 = add64(a1, cat_w(add_r(v73, splat(44u32 as u32)), R([vdupq_n_u32(0); 2])));
			v230 = lda_u32(v229, v121);
			v231 = add_r(v73, splat(48u32 as u32));
			(v329, v330, v331) = (v121, 0u32, v231);
			'l16: loop {
				'b24: {
					v332 = any(&v329);
					if v332 {
						v350 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v329);
						v352 = clt_r(splat(v330 as u32), v350);
						v353 = and_r(v329, v352);
						v354 = any(&v353);
						if v354 {
							v360 = lda_u32(add64(a1, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v353);
							v365 = bsl_r(v353, add_r(v331, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v360)))), v331);
							v366 = bic_r(v353, v120);
							v367 = any(&v366);
							if v367 {
								v370 = v330.wrapping_add(1u32);
								(v329, v330, v331) = (v366, v370, v365);
								continue 'l16;
							} else {
								v334 = v365;
								break 'b24;
							}
						} else {
							v334 = v331;
							break 'b24;
						}
					} else {
						v334 = v331;
						break 'b24;
					}
				}
				'b32: {
					v337 = add64(a1, cat_w(add_r(v334, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
					v338 = lda_u32(v337, v121);
					v339 = and_r(v338, splat(16777216u32 as u32));
					v340 = add_r(v75, splat(24u32 as u32));
					v341 = ibf82f949bca2a666(cx, fp.wrapping_add(20480), v121, a0, a1, v87, v91, v73, a2, v340, true);
					v343 = cne_r(v341, splat(0u32 as u32));
					v344 = and_r(v121, v343);
					v345 = any(&v344);
					if v345 {
						v373 = ibf82f949bca2a666(cx, fp.wrapping_add(20480), v344, a0, a1, v87, v91, v73, a2, v340, false);
						sta_u32(v220, v344, splat(3u32 as u32));
						break 'b32;
					} else {
						break 'b32;
					}
				}
				sta_u32(v229, v121, v230);
				v378 = lda_u32(v337, v121);
				sta_u32(v337, v121, orr_r(v378, v339));
				return ;
			}
		} else {
			return ;
		}
	} else {
		i16ba8c9a9711e055(cx, fp.wrapping_add(0), v8, v41, v45, v50, v55, v60, a5, a6);
		return ;
	}
}

/// `enc_sample`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8bb33409c5b29db0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: i64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: bool;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(248u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (fp as u64).wrapping_add(12800);
		v32 = (fp as u64).wrapping_add(15616);
		i1d883aace61a611d(cx, fp.wrapping_add(26112), v2, v30, a4);
		v34 = (fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v32 as u64) as *mut u8, 88);
		core::ptr::copy((v32 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (fp as u64).wrapping_add(12808);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (fp as u64).wrapping_add(12816);
		(((v41 as u64)) as *mut i64).write_unaligned(v39);
		v43 = v31.wrapping_add(40u64);
		v44 = (!0u64);
		v45 = (fp as u64).wrapping_add(26624);
		v46 = v45.wrapping_add(0u64);
		(((v46 as u64)) as *mut u64).write_unaligned(v44);
		v48 = v45.wrapping_add(8u64);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (fp as u64).wrapping_add(18432);
		core::ptr::copy((v45 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		core::ptr::copy((v50 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
		v53 = v31.wrapping_add(56u64);
		(((v46 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		v56 = (fp as u64).wrapping_add(18944);
		core::ptr::copy((v45 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v59 = (fp as u64).wrapping_add(12872);
		(((v59 as u64)) as *mut u64).write_unaligned(0u64);
		v61 = (fp as u64).wrapping_add(12880);
		(((v61 as u64)) as *mut u32).write_unaligned(0u32);
		v63 = (fp as u64).wrapping_add(12884);
		v64 = i4bcf52284557a124(cx, fp.wrapping_add(26112), v2, a3);
		(((v63 as u64)) as *mut u32).write_unaligned(v64);
		if ((0u32 < a3)) {
			(v68, v69, v70, v71, v72, v73) = (0u32, (9223372036854775807i64 as i64), v39, v39, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v74 = v68.checked_div(128u32).unwrap_or(0);
					v75 = v74.wrapping_mul(128u32);
					v76 = v68.wrapping_add(256u32);
					v77 = (v76 < a3);
					if v77 {
						v115 = v76;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v75 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v74, v69, v70, v71, v72, v73);
						'l10: loop {
							'b16: {
								v90 = (fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v30.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v30.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (fp as u64).wrapping_add(20992);
								v134 = (((v30.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (fp as u64).wrapping_add(21000);
								v140 = (((v30.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (fp as u64).wrapping_add(21504);
								v146 = (((v30.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (fp as u64).wrapping_add(21512);
								v152 = (((v30.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (fp as u64).wrapping_add(22016);
							i07f77af716dee6c5(cx, fp.wrapping_add(26112), v2, v43, v130);
							v174 = (fp as u64).wrapping_add(27648);
							core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 16);
							core::ptr::copy((v172 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
							v177 = (fp as u64).wrapping_add(22528);
							i775479994aee63bf(cx, fp.wrapping_add(26112), v2, v53, v142);
							core::ptr::copy((v174 as u64) as *const u8, (v177 as u64) as *mut u8, 16);
							core::ptr::copy((v177 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
							v184 = (((v30.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v61 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v59 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v77 {
											v209 = v76;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v69, v70, v71, v72, v73);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v68.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v68, v69, v70, v71, v72, v73) = (v214, v106, v107, v108, v109, v110);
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
	v79 = (fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

