//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97808036a2d6034c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i3c96b99097d93b9f(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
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
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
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

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9782c54d6f524f52(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i449bce478da9d16b(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97b0654e42fd0299(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97cf015fb3a22883(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v59: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v257: u32;
	let mut v259: u32;
	let mut v261: u32;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v297: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v386: R<1>;
	let mut v308: R<2>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v318: R<1>;
	let mut v441: bool;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v598: u32;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v322: bool;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v362: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v510: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v461: u32;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v518: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v629: u64;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v648: R<1>;
	let mut v654: R<1>;
	let mut v660: R<1>;
	let mut v666: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v674: R<1>;
	let mut v342: u32;
	let mut v347: i32;
	let mut v469: R<2>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v476: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v557: R<1>;
	let mut v558: u32;
	let mut v678: R<1>;
	let mut v681: R<1>;
	let mut v684: R<1>;
	let mut v686: R<2>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v348: u32;
	let mut v350: R<2>;
	let mut v355: R<2>;
	let mut v356: i32;
	let mut v360: R<1>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v523: u32;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v531: i32;
	let mut v535: R<1>;
	let mut v559: bool;
	let mut v555: R<1>;
	let mut v695: R<1>;
	let mut v697: R<2>;
	let mut v702: R<1>;
	let mut v708: R<1>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: u32;
	let mut v550: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v713: u32;
	let mut v714: u64;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v735: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v561: R<1>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v723: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v587: u32;
	let mut v747: R<2>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v753: u32;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v768: R<1>;
	let mut v770: R<2>;
	let mut v775: R<2>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v782: u32;
	let mut v783: u64;
	let mut v784: R<2>;
	let mut v785: u64;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v808: u32;
	let mut v809: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v813: u32;
	v16 = k;
	v59 = 0u32;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(33280), v16);
	v84 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = i1589d6829c219f01(cx, fp.wrapping_add(33280), v16, a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = i31c96e1c255d59d3(cx, fp.wrapping_add(33280), v16, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v108 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v109 = (v108 != 0u32);
			if v109 {
				v116 = v109;
				break 'b5;
			} else {
				v113 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v114 = (v113 != 0u32);
				v116 = v114;
				break 'b5;
			}
		}
		if v116 {
			return ;
		} else {
			v121 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(8u32) as u32), a28);
			v126 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v121, splat(v126 as u32));
			v129 = and_r(v16, v128);
			v130 = bic_r(v16, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (((v95.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v134);
				v137 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v137);
				v140 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v140);
				v143 = (((v95.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v143);
				v146 = (((v95.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v147 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v146);
				v149 = (((v95.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v150 = i3da52405010071fc(cx, fp.wrapping_add(33280), v130, v81, v149);
				v151 = v147.wrapping_add(324u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v121), splat(3u32 as u32))));
				v159 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v130, v156), 1);
				v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v163 = and_r(v130, v162);
				v164 = orr_r(v129, v163);
				v165 = bic_r(v130, v164);
				v166 = any(&v165);
				if v166 {
					v169 = (((v98 as u64)) as *const u32).read_unaligned();
					v171 = (((v98.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i92cb75a459ad4faa(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169);
					v173 = i8fa440ddf52b1204(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169, v171);
					v174 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v174, cne_r(v173, splat(4294967294u32 as u32)));
					v178 = and_r(v176, cne_r(v173, splat(4294967293u32 as u32)));
					v182 = ceq_r(and_r(v178, cne_r(v173, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v183 = and_r(v165, v182);
					v184 = orr_r(v164, v183);
					v185 = bic_r(v165, v184);
					v186 = any(&v185);
					if v186 {
						'b18: {
							v189 = (((v151 as u64)) as *const u32).read_unaligned();
							v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v189 as u32), v121), splat(0u32 as u32))));
							v196 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v185, v193), 1);
							v197 = i628f59762b6af472(cx, fp.wrapping_add(33280), v185, v135, v196, v169);
							v198 = and_r(v159, splat(268435455u32 as u32));
							v199 = add_r(v197, splat(8u32 as u32));
							v202 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v185, v199), 1);
							v203 = (fp as u64).wrapping_add(23552);
							v204 = v95.wrapping_add(56u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i3da52405010071fc(cx, fp.wrapping_add(33280), v185, v81, v205);
							v207 = v95.wrapping_add(60u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = i3da52405010071fc(cx, fp.wrapping_add(33280), v185, v81, v208);
							v211 = (((v95.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v212 = i3da52405010071fc(cx, fp.wrapping_add(33280), v185, v81, v211);
							v213 = (fp as u64).wrapping_add(25344);
							i6ae44a80434143d0(cx, fp.wrapping_add(33280), v185, v95, v206, v209, 5u32, v171, 2u32, v212);
							v215 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 56);
							core::ptr::copy((v213 as u64) as *const u8, (v203 as u64) as *mut u8, 56);
							v219 = (((v213.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v171.wrapping_mul(8u32) as u32), v173);
							v223 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v185, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = i46135e0736da26b9(cx, fp.wrapping_add(33280), v185, v135, v197);
							v232 = v231;
							v233 = and_r(v185, v232);
							v234 = any(&v233);
							if v234 {
								v237 = ib7fb879c8957a91b(cx, fp.wrapping_add(33280), v233, v81, v135, v138, v141, v144, v203, v147, v150, v121, v169, v171);
								v238 = sub_r(v202, splat(1u32 as u32));
								v239 = ceq_r(v237, splat(4294967295u32 as u32));
								v241 = orr_r(v239, ceq_r(v198, splat(268435455u32 as u32)));
								v244 = orr_r(v241, ceq_r(v198, splat(268435454u32 as u32)));
								v245 = and_r(v233, v244);
								v246 = orr_r(v184, v245);
								v247 = bic_r(v233, v246);
								v248 = any(&v247);
								if v248 {
									'b24: {
										v257 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v259 = 384u32.wrapping_add(16u32.wrapping_mul(v257));
										v261 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v262 = 8u32.wrapping_mul(v261);
										v264 = add_r(splat(v259 as u32), mul_r(splat(v262 as u32), v237));
										v266 = add_r(v264, mul_r(splat(8u32 as u32), v238));
										v269 = ldg_u64_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v266), 1);
										v270 = mul_r(splat(4u32 as u32), v237);
										v273 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(1u32 as u32))));
										v276 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v273), 1);
										v277 = cat_w(v276, R([vdupq_n_u32(0); 1]));
										v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(2u32 as u32))));
										v283 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v280), 1);
										v288 = add64(v269, orr_r(v277, shl64(cat_w(v283, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
										v289 = add_r(splat(5u32 as u32), v173);
										v293 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v289.0[r], v247.0[r])));
										v294 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v247, v81, v293);
										if v248 {
											(v297, v298) = (0u32, v198);
											'l23: loop {
												'b32: {
													v299 = (v297 == 0u32);
													if v299 {
														v308 = v269;
														break 'b32;
													} else {
														v308 = v288;
														break 'b32;
													}
												}
												'b44: {
													v310 = eq64(v308, splat64((0i64 as i64) as u64));
													v311 = and_r(v247, v310);
													v312 = bic_r(v247, v311);
													v313 = bic_r(v312, v246);
													v314 = any(&v313);
													if v314 {
														(v320, v321) = (v313, 0u32);
														'l43: loop {
															'b63: {
																v322 = any(&v320);
																if v322 {
																	v327 = clt_r(splat(v321 as u32), v238);
																	v328 = and_r(v320, v327);
																	v329 = any(&v328);
																	if v329 {
																		v332 = 8u32.wrapping_mul(v321);
																		v333 = add_r(v264, splat(v332 as u32));
																		v336 = ld_u64((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v328, v333), 1);
																		i85863e8d580394d4(cx, fp.wrapping_add(33280), v328, v294, v298, splat(v321 as u32), v336);
																		v338 = bic_r(v328, v246);
																		v339 = any(&v338);
																		if v339 {
																			v342 = v321.wrapping_add(1u32);
																			(v320, v321) = (v338, v342);
																			continue 'l43;
																		} else {
																			break 'b63;
																		}
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															'b88: {
																i85863e8d580394d4(cx, fp.wrapping_add(33280), v313, v294, v298, v238, v308);
																if v299 {
																	v347 = (-1i64 as i32);
																	break 'b88;
																} else {
																	v347 = (1i64 as i32);
																	break 'b88;
																}
															}
															v348 = (v347 as u32);
															v350 = lda_u64(add64(v294, splat64(600u64 as u64)), v313);
															v355 = add64(v294, add64(v350, cat_w(mul_r(splat(4u32 as u32), v298), R([vdupq_n_u32(0); 1]))));
															v356 = (v348 as i32);
															sta_u32(v355, v313, splat(v356 as u32));
															i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v313, v294, v298, splat(v356 as u32));
															v360 = bsl_r(v313, add_r(v298, splat(1u32 as u32)), v298);
															v318 = v360;
															break 'b44;
														}
													} else {
														v318 = v298;
														break 'b44;
													}
												}
												if v248 {
													v362 = v297.wrapping_add(1u32);
													if v248 {
														if ((v362 < 2u32)) {
															(v297, v298) = (v362, v318);
															continue 'l23;
														} else {
															v301 = v318;
															break 'b24;
														}
													} else {
														v301 = v318;
														break 'b24;
													}
												} else {
													v301 = v318;
													break 'b24;
												}
											}
										} else {
											v301 = v198;
											break 'b24;
										}
									}
									v302 = orr_r(v246, v247);
									(v251, v252) = (v302, v301);
									break 'b18;
								} else {
									(v251, v252) = (v246, v198);
									break 'b18;
								}
							} else {
								(v251, v252) = (v184, v198);
								break 'b18;
							}
						}
						v253 = bic_r(v185, v251);
						v254 = any(&v253);
						if v254 {
							'b31: {
								v370 = ibffdf9f93b64413a(cx, fp.wrapping_add(33280), v253, v135, v144, v147, v121, v169);
								v372 = cne_r(v370, splat(4294967295u32 as u32));
								v373 = and_r(v253, v372);
								v374 = any(&v373);
								if v374 {
									v377 = i2151d92fa1a820b2(cx, fp.wrapping_add(33280), v373, splat64(v81 as u64), v135, splat64(v138 as u64), v141, v144, v203, v147, v150, v121, v169, v171);
									v379 = ceq_r(v377, splat(4294967295u32 as u32));
									v380 = and_r(v373, v379);
									v381 = orr_r(v251, v380);
									v382 = bic_r(v373, v381);
									v383 = any(&v382);
									if v383 {
										'b40: {
											v390 = mul_r(splat(4u32 as u32), v377);
											v393 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(2u32 as u32))));
											v396 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v393), 1);
											v397 = cat_w(v396, R([vdupq_n_u32(0); 1]));
											v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(1u32 as u32))));
											v403 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v400), 1);
											v406 = add64(v397, sx64(v403));
											v407 = cne_r(v252, splat(268435455u32 as u32));
											v410 = and_r(v407, cne_r(v252, splat(268435454u32 as u32)));
											v411 = and_r(v382, v410);
											v412 = any(&v411);
											if v412 {
												v415 = add_r(splat(5u32 as u32), v173);
												v419 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v415.0[r], v411.0[r])));
												v420 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v411, v81, v419);
												v421 = v420;
												(v439, v440) = (v411, 0u32);
												'l39: loop {
													'b57: {
														v441 = any(&v439);
														if v441 {
															v449 = clt_r(splat(v440 as u32), v202);
															v450 = and_r(v439, v449);
															v451 = any(&v450);
															if v451 {
																v454 = v421;
																v455 = i411f26186ffe5b2b(cx, fp.wrapping_add(33280), v450, v81, v135, v138, v141, v144, v203, v147, v121, v197, v440);
																i85863e8d580394d4(cx, fp.wrapping_add(33280), v450, v454, v252, splat(v440 as u32), v455);
																v457 = bic_r(v450, v381);
																v458 = any(&v457);
																if v458 {
																	v461 = v440.wrapping_add(1u32);
																	(v439, v440) = (v457, v461);
																	continue 'l39;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													'b80: {
														v443 = bic_r(v411, v381);
														v444 = v230;
														v445 = and_r(v443, v444);
														v446 = any(&v445);
														if v446 {
															v464 = v421;
															v465 = i0f1af72fee3b2bed(cx, fp.wrapping_add(33280), v445, v81, v135, v144, v203, v147, v121);
															i85863e8d580394d4(cx, fp.wrapping_add(33280), v445, v464, v252, v202, v465);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v469 = v421;
													v471 = eq64(v397, splat64((0i64 as i64) as u64));
													v472 = bic_r(v443, v471);
													v474 = bsl_r(v472, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v476 = lda_u64_o(add64(v469, splat64(600u64 as u64)), v443);
													v481 = add64(v469, add64(v476, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1]))));
													v482 = v474;
													sta_u32_o(v481, v443, v482);
													i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v443, v469, v252, v482);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v426 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(3u32 as u32))));
										v429 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v426), 1);
										v430 = eq64(v397, v406);
										v433 = orr_r(v430, ceq_r(v429, splat(268435455u32 as u32)));
										v434 = and_r(v382, v433);
										v435 = orr_r(v381, v434);
										v436 = bic_r(v382, v435);
										v437 = any(&v436);
										if v437 {
											'b71: {
												v486 = ibffdf9f93b64413a(cx, fp.wrapping_add(35328), v436, v135, v144, v147, v121, v169);
												v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v486), splat(4u32 as u32))));
												v493 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v436, v490), 1);
												v495 = add_r(splat(5u32 as u32), and_r(v493, splat(7)));
												v499 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v495.0[r], v436.0[r])));
												v500 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v436, v81, v499);
												v501 = v500;
												v503 = lt64s(splat64((0i64 as i64) as u64), v397);
												v504 = and_r(v436, v503);
												v505 = any(&v504);
												if v505 {
													(v516, v517) = (v504, 0u32);
													'l70: loop {
														'b91: {
															v518 = any(&v516);
															if v518 {
																v538 = clt_r(splat(v517 as u32), v202);
																v539 = and_r(v516, v538);
																v540 = any(&v539);
																if v540 {
																	v543 = v501;
																	v544 = i411f26186ffe5b2b(cx, fp.wrapping_add(33280), v539, v81, v135, v138, v141, v144, v203, v147, v121, v197, v517);
																	i85863e8d580394d4(cx, fp.wrapping_add(33280), v539, v543, v429, splat(v517 as u32), v544);
																	v546 = bic_r(v539, v435);
																	v547 = any(&v546);
																	if v547 {
																		v550 = v517.wrapping_add(1u32);
																		(v516, v517) = (v546, v550);
																		continue 'l70;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
														v520 = bic_r(v504, v435);
														v521 = v501;
														i85863e8d580394d4(cx, fp.wrapping_add(33280), v520, v521, v429, v202, v397);
														v523 = ((-1i64 as i32) as u32);
														v525 = lda_u64_o(add64(v521, splat64(600u64 as u64)), v520);
														v530 = add64(v521, add64(v525, cat_w(mul_r(splat(4u32 as u32), v429), R([vdupq_n_u32(0); 1]))));
														v531 = (v523 as i32);
														sta_u32_o(v530, v520, splat(v531 as u32));
														i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v520, v521, v429, splat(v531 as u32));
														v535 = bsl_r(v520, add_r(v429, splat(1u32 as u32)), v429);
														v510 = v535;
														break 'b71;
													}
												} else {
													v510 = v429;
													break 'b71;
												}
											}
											'b93: {
												v512 = lt64s(splat64((0i64 as i64) as u64), v406);
												v513 = and_r(v436, v512);
												v514 = any(&v513);
												if v514 {
													(v557, v558) = (v513, 0u32);
													'l92: loop {
														'b106: {
															v559 = any(&v557);
															if v559 {
																v575 = clt_r(splat(v558 as u32), v202);
																v576 = and_r(v557, v575);
																v577 = any(&v576);
																if v577 {
																	v580 = v501;
																	v581 = i411f26186ffe5b2b(cx, fp.wrapping_add(33280), v576, v81, v135, v138, v141, v144, v203, v147, v121, v197, v558);
																	i85863e8d580394d4(cx, fp.wrapping_add(33280), v576, v580, v510, splat(v558 as u32), v581);
																	v583 = bic_r(v576, v435);
																	v584 = any(&v583);
																	if v584 {
																		v587 = v558.wrapping_add(1u32);
																		(v557, v558) = (v583, v587);
																		continue 'l92;
																	} else {
																		break 'b106;
																	}
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v561 = bic_r(v513, v435);
														v562 = v501;
														i85863e8d580394d4(cx, fp.wrapping_add(33280), v561, v562, v510, v202, v406);
														v565 = lda_u64_o(add64(v562, splat64(600u64 as u64)), v561);
														sta_u32_o(add64(v562, add64(v565, cat_w(mul_r(splat(4u32 as u32), v510), R([vdupq_n_u32(0); 1])))), v561, splat((1i64 as i32) as u32));
														i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v561, v562, v510, splat((1i64 as i32) as u32));
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v555 = orr_r(v435, v436);
											v386 = v555;
											break 'b31;
										} else {
											v386 = v435;
											break 'b31;
										}
									} else {
										v386 = v381;
										break 'b31;
									}
								} else {
									v386 = v251;
									break 'b31;
								}
							}
							v387 = bic_r(v253, v386);
							v388 = any(&v387);
							if v388 {
								v591 = ceq_r(v252, splat(268435455u32 as u32));
								v592 = and_r(v387, v591);
								v593 = orr_r(v386, v592);
								v594 = bic_r(v387, v593);
								v595 = any(&v594);
								if v595 {
									'b60: {
										v598 = (((v151 as u64)) as *const u32).read_unaligned();
										v602 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v598 as u32), v121), splat(2u32 as u32))));
										v605 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v594, v602), 1);
										v607 = v605;
										v608 = i6e33b4207f5dd9c7(cx, fp.wrapping_add(33280), v594, splat64(v135 as u64), v144, v147, v121, v169, v171);
										v609 = iee79389b0bda6eff(cx, fp.wrapping_add(33280), v594, splat64(v81 as u64), v135, v138, v141, v144, v203, v147, v150, v121, v197, v608, v169, v171);
										v611 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
										v612 = v611;
										v613 = and_r(v594, v612);
										v614 = any(&v613);
										if v614 {
											v617 = fla((fp as u64).wrapping_add(28160), 128);
											v618 = ib2fd0d137d0347c5(cx, fp.wrapping_add(33280), v613, splat64(v81 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v147 as u64), v121, v197, v617);
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v621 = v607;
										v623 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v621.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v624 = and_r(v594, v623);
										v625 = any(&v624);
										if v625 {
											'b94: {
												v627 = (((v204 as u64)) as *const u32).read_unaligned();
												v628 = i3da52405010071fc(cx, fp.wrapping_add(33280), v624, v81, v627);
												v629 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v81 as u64) as *const u8, (v629 as u64) as *mut u8, 176);
												v631 = mul_r(splat(8u32 as u32), v172);
												v634 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(2u32 as u32))));
												v636 = add64(splat64(v144 as u64), cat_w(v634, R([vdupq_n_u32(0); 1])));
												v637 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v624, v634), 1);
												v638 = i3cdd26fc26a25905(cx, fp.wrapping_add(40960), v624, v629, v150, v609, v202, v637);
												v639 = mul_r(splat(8u32 as u32), v252);
												v642 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v642, 1, v624, v172);
												v648 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v648, 1, v624, v638);
												v654 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v654, 1, v624, splat(0u32 as u32));
												v660 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v660, 1, v624, splat(268435455u32 as u32));
												v666 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(4u32 as u32))));
												v668 = add64(splat64(v628 as u64), cat_w(v666, R([vdupq_n_u32(0); 1])));
												v669 = and_r(v624, v612);
												v670 = bic_r(v624, v612);
												v671 = any(&v669);
												if v671 {
													v678 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v634), 1);
													v681 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(1u32 as u32))));
													v684 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v681), 1);
													v686 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v669, v81, v678, v638, sub_r(v684, splat(1u32 as u32)));
													v687 = lo::<1, 2>(v686);
													v690 = v687;
													break 'b94;
												} else {
													v690 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v666, 1, v624, bsl_r(v670, splat(0u32 as u32), v690));
												v695 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(5u32 as u32))));
												v697 = add64(splat64(v628 as u64), cat_w(v695, R([vdupq_n_u32(0); 1])));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v695, 1, v624, bsl_r(v670, splat(0u32 as u32), splat(1u32 as u32)));
												v702 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v702, 1, v624, splat(0u32 as u32));
												v708 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v708, 1, v624, splat(0u32 as u32));
												if v671 {
													v713 = (((v207 as u64)) as *const u32).read_unaligned();
													v714 = i3da52405010071fc(cx, fp.wrapping_add(33280), v669, v81, v713);
													v715 = fla((fp as u64).wrapping_add(28160), 128);
													v717 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
													i0601975ddcdfa0fe(cx, fp.wrapping_add(33280), v669, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v714 as u64), v173, v715, v202, splat(if false { u32::MAX } else { 0 }), orr_r(v717, add_r(v252, splat(1u32 as u32))));
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v723 = orr_r(v593, v624);
											v674 = v723;
											break 'b87;
										} else {
											v674 = v593;
											break 'b87;
										}
									}
									v675 = bic_r(v594, v674);
									v676 = any(&v675);
									if v676 {
										v725 = add_r(splat(5u32 as u32), v173);
										v729 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v725.0[r], v675.0[r])));
										v730 = i26aa269383ae28bc(cx, fp.wrapping_add(33280), v675, v81, v729);
										(v733, v734) = (v675, 0u32);
										'l103: loop {
											'b114: {
												v735 = any(&v733);
												if v735 {
													v742 = clt_r(splat(v734 as u32), v202);
													v743 = and_r(v733, v742);
													v744 = any(&v743);
													if v744 {
														v747 = i411f26186ffe5b2b(cx, fp.wrapping_add(33280), v743, v81, v135, v138, v141, v144, v203, v147, v121, v197, v734);
														i85863e8d580394d4(cx, fp.wrapping_add(33280), v743, v730, v252, splat(v734 as u32), v747);
														v749 = bic_r(v743, v674);
														v750 = any(&v749);
														if v750 {
															v753 = v734.wrapping_add(1u32);
															(v733, v734) = (v749, v753);
															continue 'l103;
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												} else {
													break 'b114;
												}
											}
											'b119: {
												v737 = v230;
												v738 = and_r(v675, v737);
												v739 = any(&v738);
												if v739 {
													v759 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v609), splat(2u32 as u32))));
													v762 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v738, v759), 1);
													i85863e8d580394d4(cx, fp.wrapping_add(33280), v738, v730, v252, v202, cat_w(sub_r(splat(4294967295u32 as u32), v762), R([vdupq_n_u32(0); 1])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v768 = v621;
												v770 = lda_u64_o(add64(v730, splat64(600u64 as u64)), v675);
												v775 = add64(v730, add64(v770, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1]))));
												v776 = v768;
												sta_u32_o(v775, v675, v776);
												i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(34816), v675, v730, v252, v776);
												v779 = and_r(v675, v612);
												v780 = any(&v779);
												if v780 {
													v782 = (((v207 as u64)) as *const u32).read_unaligned();
													v783 = i3da52405010071fc(cx, fp.wrapping_add(33280), v779, v81, v782);
													v784 = fla((fp as u64).wrapping_add(28160), 128);
													v785 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v81 as u64) as *const u8, (v785 as u64) as *mut u8, 176);
													v790 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
													v793 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v779, v790), 1);
													v794 = i3cdd26fc26a25905(cx, fp.wrapping_add(40960), v779, v785, v150, v609, v202, v793);
													v795 = cne_r(v794, splat(4294967295u32 as u32));
													v796 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
													i0601975ddcdfa0fe(cx, fp.wrapping_add(33280), v779, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v783 as u64), v173, v784, v202, v795, orr_r(v796, add_r(v252, splat(1u32 as u32))));
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v804 = and_r(v611, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v621.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
											v805 = and_r(v675, v804);
											v806 = any(&v805);
											if v806 {
												v808 = (((v207 as u64)) as *const u32).read_unaligned();
												v809 = i3da52405010071fc(cx, fp.wrapping_add(33280), v805, v81, v808);
												v810 = (((v204 as u64)) as *const u32).read_unaligned();
												v811 = i3da52405010071fc(cx, fp.wrapping_add(33280), v805, v81, v810);
												v813 = (((v811.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												i4227ef1a68b7d81c(cx, fp.wrapping_add(33280), v805, splat64(v809 as u64), splat(v813 as u32), v173, v730, v252);
												return ;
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

/// `sk_label_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97f34207cae53e0b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i9782c54d6f524f52(cx, fp.wrapping_add(2048), v26, a0, a1);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					i1ed47af462e918dd(cx, fp.wrapping_add(2048), v50, a0);
					v54 = i9782c54d6f524f52(cx, fp.wrapping_add(2048), v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words1(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words1(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98329b8c75f96d98(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v2: R<1>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = ifad974beac024767(cx, fp.wrapping_add(3584), v2, a1, a4);
							v60 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = i9e4e1ee52af6fdd4(cx, fp.wrapping_add(2560), v2, v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = i9ea6ccefefcb2576(cx, fp.wrapping_add(2560), v2, v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = ia26da45c8b172431(cx, fp.wrapping_add(4096), v2, v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = ifad974beac024767(cx, fp.wrapping_add(3584), v2, a1, a4);
							v128 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = ia26da45c8b172431(cx, fp.wrapping_add(4096), v2, v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = i5494d208cec171da(cx, fp.wrapping_add(2560), v2, a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = ia59ea212306fe46a(cx, fp.wrapping_add(2560), v2, a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `po_keyed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9856465804590576(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v67: u32;
	'b4: {
		v0 = k;
		v13 = lda_u64(a1, v0);
		v14 = add64(a1, splat64(72u64 as u64));
		v15 = lda_u64(a1, v0);
		v16 = ie39300a592942909(cx, fp.wrapping_add(12800), v0, a0, v15, v14, a2);
		v17 = i1058d29fce7847d1(cx, fp.wrapping_add(12800), v0, a0, v13, v14, v16);
		v19 = ceq_r(v17, splat(4294967295u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lda_u64(a1, v21);
			v28 = lda_u32_o(add64(v24, cat_w(add_r(v17, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v21);
			(v33, v34, v35, v36) = (v21, 0u32, splat(2u32 as u32), v20);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(splat(v34 as u32), v28);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u64(a1, v46);
							v51 = add_r(v17, splat(40u32 as u32));
							v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(v34) as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v57 = i50d5b4783242e3c2(cx, fp.wrapping_add(12800), v46, a0, a1, v56, a3);
							v59 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
							v60 = and_r(v46, v59);
							v61 = bsl_r(v60, splat(0u32 as u32), v35);
							v62 = orr_r(v36, v60);
							v63 = bic_r(v46, v62);
							v64 = any(&v63);
							if v64 {
								v67 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36) = (v63, v67, v61, v62);
								continue 'l3;
							} else {
								(v39, v40) = (v62, v61);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v21, v39);
				v42 = bsl_r(v41, splat(1u32 as u32), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v31 = splat(2u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98713d42105e0493(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7e0712efe87b64d0(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ice776e4db01d868e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989b229ce01fa065(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98a79a84dcf2bd9d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v59: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ic3769cb257134eb6(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7936), 80);
				v26 = fla((fp as u64).wrapping_add(7424), 4);
				v59 = (fp as u64).wrapping_add(7424);
				v27 = fla((fp as u64).wrapping_add(7680), 1);
				v28 = fla((fp as u64).wrapping_add(10496), 80);
				idc2545678d441c0d(cx, fp.wrapping_add(13824), v22, a0, a1, v59, v27);
				v30 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v22, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(200u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r))));
					v45 = i59dd7146e4432b86(cx, fp.wrapping_add(13824), v35, a0, v43, v44, a2);
					v48 = v45;
					break 'b9;
				} else {
					v48 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v49 = any(&v36);
				if v49 {
					v51 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r))));
					v52 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(13824), v36, v25, v51, a2);
					v53 = bsl_w(v36, v52, v48);
					v56 = v53;
					break 'b12;
				} else {
					v56 = v48;
					break 'b12;
				}
			}
			v57 = bsl_w(v22, v56, v21);
			v40 = v57;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

