//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ab33a4522ca0b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v47, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85adece0a1508725(cx: Cx) {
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
	i852d8c2307211ea2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ae6ef4626f22f5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v344: bool;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v359: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v364: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v193: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v397: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v560: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v576: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v594: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v545: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v656: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v681: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v696: bool;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v639: R<1>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v721: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v810: bool;
	let mut v725: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v828: R<1>;
	let mut v743: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v851: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v769: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v882: u32;
	let mut v800: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i3b9f42a83c9e7232(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i2efb0b9353c3725d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i3a5b404992617db9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i8819c22fbe224eaa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v141, a0, v123);
										v158 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b43: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i3a5b404992617db9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b43;
								} else {
									v178 = v151;
									break 'b43;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v180 = fla((cx.fp as u64).wrapping_add(24320), 368);
							i5fb8e1d781b513fe(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, a0, a1, v44, v78);
							v182 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v130, 368);
							ibde1a6ca83efa458(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, splat64(a0 as u64), v179, v44, v147);
							v186 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b60: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b79: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b88: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = idb6aeb8d8f37eb3b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v213, a0, v123, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 1])), v211);
															v229 = v226;
															break 'b88;
														} else {
															v229 = v211;
															break 'b88;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b79;
												} else {
													v217 = v116;
													break 'b79;
												}
											}
											'b97: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i0a923460fc2a3fda(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v221, a0, a1, v44, v78, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b110: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i065c70adf1487601(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v250, a0, v33, v79, v44, v147, v78, v189, v178);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 1])), v248);
																v259 = v256;
																break 'b110;
															} else {
																v259 = v248;
																break 'b110;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b97;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b97;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b97;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b97;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b97;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, v179);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b60;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b60;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b60;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b91: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = i257f2c777fc6b37d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v280, a0, a1, v147, a2, a3, a4, v196);
											v288 = v285;
											break 'b91;
										} else {
											v288 = splat(v14 as u32);
											break 'b91;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v293 = a0.wrapping_add(208u64);
					v294 = id299375415d3197d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, v33, v293, v44);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 16], &v297, 56);
						v303 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v304 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v309 = lda_u32(add64(v304, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294)), R([vdupq_n_u32(0); 1]))), v297);
						v310 = i00492ef75c573ace(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v293 as u64); 16], &v316, 56);
							v328 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v329 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v330 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v335 = lda_u32(add64(v328, mul64(cat_w(add_r(v330, v294), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v316);
							v336 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b63: {
												v367 = i94ec8ff69cde3d0f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, splat64(a0 as u64), a1, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v372, a0, a1, v340, v382, a3, a4, v342);
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b63;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b63;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b63;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					v400 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 16], &v323, 56);
					v402 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v403 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v404 = cle_r(v403, splat(1u32 as u32));
					v405 = v404;
					v406 = bic_r(v323, v405);
					v407 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v408 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v412 = ceq_r(orr_r(v404, ceq_r(v408, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v413 = and_r(v323, v412);
					v414 = bsl_r(v413, splat(0u32 as u32), v321);
					v415 = orr_r(v320, v413);
					v416 = bic_r(v323, v415);
					v417 = any(&v416);
					if v417 {
						'b46: {
							v420 = mul_r(splat(8u32 as u32), v44);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v423), 1);
							v429 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
							v432 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v429), 1);
							v433 = ceq_r(v426, splat(4294967295u32 as u32));
							v434 = v433;
							v435 = bic_r(v416, v434);
							v436 = any(&v435);
							if v436 {
								v439 = fla((cx.fp as u64).wrapping_add(43264), 80);
								i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v435, a0, v426);
								v441 = fla((cx.fp as u64).wrapping_add(55296), 80);
								cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v435, 80);
								v444 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v445 = bsl_r(v435, v444, splat(0u32 as u32));
								v448 = v445;
								break 'b46;
							} else {
								v448 = splat(0u32 as u32);
								break 'b46;
							}
						}
						'b57: {
							v449 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v416, v51), 1);
							v453 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v454 = bic_r(v416, v453);
							v456 = bsl_r(v454, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v457 = i86ac51f516e4ef5b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, a0);
							v458 = v456;
							v459 = i22de70e67285a38f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v458, v457);
							v460 = sub_r(R([vdupq_n_u32(0); 1]), v458);
							v461 = i22de70e67285a38f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v460, v457);
							v463 = ceq_r(v432, splat(4294967295u32 as u32));
							v464 = and_r(v416, v463);
							v465 = any(&v464);
							if v465 {
								v469 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
								v470 = and_r(v464, v469);
								v471 = bsl_r(v470, splat(0u32 as u32), v414);
								v472 = orr_r(v415, v470);
								v473 = bic_r(v464, v472);
								v474 = any(&v473);
								if v474 {
									v483 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v484 = fla((cx.fp as u64).wrapping_add(24576), 368);
									ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, a0, v426);
									v486 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v473, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v473, 368);
									v489 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, v483);
									(v492, v493, v494, v495, v496) = (v473, v489, v472, v322, v471);
									'l64: loop {
										'b84: {
											v497 = any(&v492);
											if v497 {
												v507 = cne_r(v493, splat(4294967295u32 as u32));
												v508 = and_r(v492, v507);
												v509 = any(&v508);
												if v509 {
													'b98: {
														v512 = i0a923460fc2a3fda(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v508, a0, a1, v44, v426, v493);
														v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
														v514 = v513;
														v515 = bic_r(v508, v514);
														v516 = any(&v515);
														if v516 {
															v519 = i38e9e3623db0ad1d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v515, a0, a1, v44, v493, (-1i64 as i32));
															v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 1])), v513);
															v524 = v521;
															break 'b98;
														} else {
															v524 = v513;
															break 'b98;
														}
													}
													'b113: {
														v525 = v524;
														v526 = and_r(v508, v525);
														v527 = bic_r(v508, v526);
														v528 = bic_r(v527, v494);
														v529 = any(&v528);
														if v529 {
															v531 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v528, a0, a1, v493, v460, a3, a4, v495);
															v532 = bsl_r(v528, v531, v495);
															if a2 {
																v541 = bsl_r(v528, v531, v496);
																v542 = orr_r(v494, v528);
																(v535, v536, v537) = (v542, v532, v541);
																break 'b113;
															} else {
																(v535, v536, v537) = (v494, v532, v496);
																break 'b113;
															}
														} else {
															(v535, v536, v537) = (v494, v495, v496);
															break 'b113;
														}
													}
													v538 = bic_r(v508, v535);
													v539 = any(&v538);
													if v539 {
														v545 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v538, v483);
														(v492, v493, v494, v495, v496) = (v538, v545, v535, v536, v537);
														continue 'l64;
													} else {
														(v499, v500, v501) = (v535, v536, v537);
														break 'b84;
													}
												} else {
													(v499, v500, v501) = (v494, v495, v496);
													break 'b84;
												}
											} else {
												(v499, v500, v501) = (v494, v495, v496);
												break 'b84;
											}
										}
										v502 = bic_r(v473, v499);
										v503 = bsl_r(v502, v500, v501);
										v504 = orr_r(v499, v502);
										(v477, v478, v479) = (v504, v500, v503);
										break 'b57;
									}
								} else {
									(v477, v478, v479) = (v472, v322, v471);
									break 'b57;
								}
							} else {
								(v477, v478, v479) = (v415, v322, v414);
								break 'b57;
							}
						}
						v480 = bic_r(v416, v477);
						v481 = any(&v480);
						if v481 {
							'b87: {
								v548 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v480, a0);
								v549 = v459;
								v550 = and_r(v480, v549);
								v551 = bic_r(v480, v549);
								v552 = any(&v550);
								if v552 {
									v555 = bic_r(v550, v463);
									v556 = any(&v555);
									if v556 {
										v562 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v555, a0, v432);
										v564 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v555, 80);
										v567 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v568 = bsl_r(v555, v567, splat(0u32 as u32));
										v559 = v568;
										break 'b87;
									} else {
										v559 = splat(0u32 as u32);
										break 'b87;
									}
								} else {
									v559 = splat(v14 as u32);
									break 'b87;
								}
							}
							v560 = bsl_r(v551, v448, v559);
							(v571, v572, v573, v574, v575) = (v480, v448, v477, v478, v479);
							'l94: loop {
								'b109: {
									v576 = any(&v571);
									if v576 {
										v585 = clt_r(v572, v560);
										v586 = and_r(v571, v585);
										v587 = any(&v586);
										if v587 {
											'b122: {
												if ((v548 != 0u64)) {
													{ let b = bits(&v586); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b122;
												} else {
													break 'b122;
												}
											}
											'b130: {
												v597 = idb6aeb8d8f37eb3b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v586, a0, v432, v572);
												v598 = ceq_r(v597, R([vdupq_n_u32(0); 1]));
												v599 = v598;
												v600 = bic_r(v586, v599);
												v601 = any(&v600);
												if v601 {
													v603 = i0a923460fc2a3fda(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v600, a0, a1, v44, v432, v572);
													v605 = bsl_r(v600, ceq_r(v603, R([vdupq_n_u32(0); 1])), v598);
													v608 = v605;
													break 'b130;
												} else {
													v608 = v598;
													break 'b130;
												}
											}
											'b138: {
												v609 = v608;
												v610 = bic_r(v586, v609);
												v611 = any(&v610);
												if v611 {
													v613 = i38e9e3623db0ad1d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v610, a0, a1, v44, v572, (1i64 as i32));
													v615 = bsl_r(v610, ceq_r(v613, R([vdupq_n_u32(0); 1])), v608);
													v618 = v615;
													break 'b138;
												} else {
													v618 = v608;
													break 'b138;
												}
											}
											'b147: {
												v619 = v618;
												v620 = and_r(v586, v619);
												v621 = bic_r(v586, v620);
												v622 = bic_r(v621, v573);
												v623 = any(&v622);
												if v623 {
													v625 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v622, a0, a1, v572, v458, a3, a4, v574);
													v626 = bsl_r(v622, v625, v574);
													if a2 {
														v635 = bsl_r(v622, v625, v575);
														v636 = orr_r(v573, v622);
														(v629, v630, v631) = (v636, v626, v635);
														break 'b147;
													} else {
														(v629, v630, v631) = (v573, v626, v575);
														break 'b147;
													}
												} else {
													(v629, v630, v631) = (v573, v574, v575);
													break 'b147;
												}
											}
											v632 = bic_r(v586, v629);
											v633 = any(&v632);
											if v633 {
												v639 = add_r(v572, splat(1u32 as u32));
												(v571, v572, v573, v574, v575) = (v632, v639, v629, v630, v631);
												continue 'l94;
											} else {
												(v578, v579, v580) = (v629, v630, v631);
												break 'b109;
											}
										} else {
											(v578, v579, v580) = (v573, v574, v575);
											break 'b109;
										}
									} else {
										(v578, v579, v580) = (v573, v574, v575);
										break 'b109;
									}
								}
								v581 = bic_r(v480, v578);
								v582 = any(&v581);
								if v582 {
									v644 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
									v645 = and_r(v581, v644);
									v646 = bsl_r(v645, v579, v580);
									v647 = orr_r(v578, v645);
									v648 = bic_r(v581, v647);
									v649 = any(&v648);
									if v649 {
										(v654, v655) = (v648, v432);
										'l129: loop {
											'b137: {
												v656 = any(&v654);
												if v656 {
													v663 = cne_r(v655, splat(4294967295u32 as u32));
													v666 = and_r(v663, cne_r(v655, v426));
													v667 = and_r(v654, v666);
													v668 = any(&v667);
													if v668 {
														v671 = fla((cx.fp as u64).wrapping_add(13312), 80);
														i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v667, a0, v655);
														v673 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v667, 80);
														v676 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v677 = bsl_r(v667, v676, v655);
														v678 = bic_r(v667, v647);
														(v654, v655) = (v678, v677);
														continue 'l129;
													} else {
														break 'b137;
													}
												} else {
													break 'b137;
												}
											}
											'b144: {
												v659 = ceq_r(v655, v426);
												v660 = and_r(v648, v659);
												v661 = any(&v660);
												if v661 {
													v681 = bsl_r(v660, v432, v655);
													(v690, v691, v692, v693, v694, v695) = (v660, v681, splat(v14 as u32), v647, v579, v646);
													'l143: loop {
														'b156: {
															v696 = any(&v690);
															if v696 {
																v703 = cne_r(v691, v426);
																v704 = and_r(v690, v703);
																v705 = any(&v704);
																if v705 {
																	v708 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v709 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, a0, v691);
																	v711 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v704, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v704, 80);
																	v715 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v716 = bsl_r(v704, v715, v692);
																	v717 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, v708);
																	(v720, v721, v722, v723, v724) = (v704, 0u32, v693, v694, v695);
																	'l158: loop {
																		'b168: {
																			v725 = any(&v720);
																			if v725 {
																				v734 = clt_r(splat(v721 as u32), v717);
																				v735 = and_r(v720, v734);
																				v736 = any(&v735);
																				if v736 {
																					'b174: {
																						if ((v548 != 0u64)) {
																							{ let b = bits(&v735); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b174;
																						} else {
																							break 'b174;
																						}
																					}
																					'b180: {
																						v746 = if7d04d4121aa5658(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v735, splat64(a0 as u64), v708, splat(v721 as u32));
																						v747 = ceq_r(v746, splat(4294967295u32 as u32));
																						v749 = orr_r(v747, cge_r(v746, v448));
																						v750 = v749;
																						v751 = bic_r(v735, v750);
																						v752 = any(&v751);
																						if v752 {
																							v754 = idb6aeb8d8f37eb3b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v751, a0, v716, v746);
																							v756 = bsl_r(v751, ceq_r(v754, R([vdupq_n_u32(0); 1])), v749);
																							v759 = v756;
																							break 'b180;
																						} else {
																							v759 = v749;
																							break 'b180;
																						}
																					}
																					'b186: {
																						v760 = v759;
																						v761 = bic_r(v735, v760);
																						v762 = any(&v761);
																						if v762 {
																							v764 = i0a923460fc2a3fda(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v761, a0, a1, v44, v426, v746);
																							v766 = bsl_r(v761, ceq_r(v764, R([vdupq_n_u32(0); 1])), v759);
																							v769 = v766;
																							break 'b186;
																						} else {
																							v769 = v759;
																							break 'b186;
																						}
																					}
																					'b192: {
																						v770 = v769;
																						v771 = bic_r(v735, v770);
																						v772 = any(&v771);
																						if v772 {
																							v774 = i38e9e3623db0ad1d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v771, a0, a1, v44, v746, (-1i64 as i32));
																							v776 = bsl_r(v771, ceq_r(v774, R([vdupq_n_u32(0); 1])), v769);
																							v779 = v776;
																							break 'b192;
																						} else {
																							v779 = v769;
																							break 'b192;
																						}
																					}
																					'b202: {
																						v780 = v779;
																						v781 = and_r(v735, v780);
																						v782 = bic_r(v735, v781);
																						v783 = bic_r(v782, v722);
																						v784 = any(&v783);
																						if v784 {
																							v786 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v783, a0, a1, v746, v460, a3, a4, v723);
																							v787 = bsl_r(v783, v786, v723);
																							if a2 {
																								v796 = bsl_r(v783, v786, v724);
																								v797 = orr_r(v722, v783);
																								(v790, v791, v792) = (v797, v787, v796);
																								break 'b202;
																							} else {
																								(v790, v791, v792) = (v722, v787, v724);
																								break 'b202;
																							}
																						} else {
																							(v790, v791, v792) = (v722, v723, v724);
																							break 'b202;
																						}
																					}
																					v793 = bic_r(v735, v790);
																					v794 = any(&v793);
																					if v794 {
																						v800 = v721.wrapping_add(1u32);
																						(v720, v721, v722, v723, v724) = (v793, v800, v790, v791, v792);
																						continue 'l158;
																					} else {
																						(v727, v728, v729) = (v790, v791, v792);
																						break 'b168;
																					}
																				} else {
																					(v727, v728, v729) = (v722, v723, v724);
																					break 'b168;
																				}
																			} else {
																				(v727, v728, v729) = (v722, v723, v724);
																				break 'b168;
																			}
																		}
																		v730 = bic_r(v704, v727);
																		v731 = bsl_r(v730, v716, v691);
																		(v690, v691, v692, v693, v694, v695) = (v730, v731, v716, v727, v728, v729);
																		continue 'l143;
																	}
																} else {
																	break 'b156;
																}
															} else {
																break 'b156;
															}
														}
														v698 = bic_r(v660, v693);
														v699 = bsl_r(v698, v694, v695);
														v700 = orr_r(v693, v698);
														(v684, v685, v686) = (v700, v694, v699);
														break 'b144;
													}
												} else {
													(v684, v685, v686) = (v647, v579, v646);
													break 'b144;
												}
											}
											v687 = bic_r(v648, v684);
											v688 = any(&v687);
											if v688 {
												(v805, v806, v807, v808, v809) = (v687, 0u32, v684, v685, v686);
												'l157: loop {
													'b165: {
														v810 = any(&v805);
														if v810 {
															v819 = clt_r(splat(v806 as u32), v448);
															v820 = and_r(v805, v819);
															v821 = any(&v820);
															if v821 {
																'b173: {
																	if ((v548 != 0u64)) {
																		{ let b = bits(&v820); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b173;
																	} else {
																		break 'b173;
																	}
																}
																'b179: {
																	v831 = i57ceca532fbea10c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v820, a0, v426, v806);
																	v832 = ceq_r(v831, R([vdupq_n_u32(0); 1]));
																	v833 = v832;
																	v834 = bic_r(v820, v833);
																	v835 = any(&v834);
																	if v835 {
																		v837 = i57ceca532fbea10c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v834, a0, v432, v806);
																		v838 = bsl_r(v834, v837, v832);
																		v841 = v838;
																		break 'b179;
																	} else {
																		v841 = v832;
																		break 'b179;
																	}
																}
																'b185: {
																	v842 = v841;
																	v843 = bic_r(v820, v842);
																	v844 = any(&v843);
																	if v844 {
																		v846 = ic0475e78b6a538c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v843, a0, a1, v44, v426, v806);
																		v848 = bsl_r(v843, ceq_r(v846, R([vdupq_n_u32(0); 1])), v841);
																		v851 = v848;
																		break 'b185;
																	} else {
																		v851 = v841;
																		break 'b185;
																	}
																}
																'b191: {
																	v852 = v851;
																	v853 = bic_r(v820, v852);
																	v854 = any(&v853);
																	if v854 {
																		v856 = i1b94298f784199b9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v853, a0, a1, v44, v806, (-1i64 as i32));
																		v858 = bsl_r(v853, ceq_r(v856, R([vdupq_n_u32(0); 1])), v851);
																		v861 = v858;
																		break 'b191;
																	} else {
																		v861 = v851;
																		break 'b191;
																	}
																}
																'b199: {
																	v862 = v861;
																	v863 = and_r(v820, v862);
																	v864 = bic_r(v820, v863);
																	v865 = bic_r(v864, v807);
																	v866 = any(&v865);
																	if v866 {
																		v868 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v865, a0, a1, splat(v806 as u32), v460, a3, a4, v808);
																		v869 = bsl_r(v865, v868, v808);
																		if a2 {
																			v878 = bsl_r(v865, v868, v809);
																			v879 = orr_r(v807, v865);
																			(v872, v873, v874) = (v879, v869, v878);
																			break 'b199;
																		} else {
																			(v872, v873, v874) = (v807, v869, v809);
																			break 'b199;
																		}
																	} else {
																		(v872, v873, v874) = (v807, v808, v809);
																		break 'b199;
																	}
																}
																v875 = bic_r(v820, v872);
																v876 = any(&v875);
																if v876 {
																	v882 = v806.wrapping_add(1u32);
																	(v805, v806, v807, v808, v809) = (v875, v882, v872, v873, v874);
																	continue 'l157;
																} else {
																	(v812, v813, v814) = (v872, v873, v874);
																	break 'b165;
																}
															} else {
																(v812, v813, v814) = (v807, v808, v809);
																break 'b165;
															}
														} else {
															(v812, v813, v814) = (v807, v808, v809);
															break 'b165;
														}
													}
													v815 = bic_r(v687, v812);
													v816 = bsl_r(v815, v813, v814);
													v63 = v816;
													break 'b5;
												}
											} else {
												v63 = v686;
												break 'b5;
											}
										}
									} else {
										v63 = v646;
										break 'b5;
									}
								} else {
									v63 = v580;
									break 'b5;
								}
							}
						} else {
							v63 = v479;
							break 'b5;
						}
					} else {
						v63 = v414;
						break 'b5;
					}
				} else {
					v63 = v321;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85da4163662af851(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i25a407740b46c3ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i861ca94efe796b87(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v11 = i018fe0c4a292ffd2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v18 = clt_r(v11, splat(v16 as u32));
	v19 = bic_r(v1, v18);
	v20 = bsl_r(v19, splat(v16 as u32), v11);
	v21 = i018fe0c4a292ffd2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v22 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
	v24 = (v22.wrapping_shr(32u64 as u32) as u32);
	v26 = i0d98a148de643398(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v24, ((v22 as u32)), 2u32, 3u32, a3);
	v27 = add_r(v21, v26);
	v29 = clt_r(v27, v20);
	v30 = bic_r(v1, v29);
	v31 = bsl_r(v30, v27, v20);
	v32 = (((v15 as u64)) as *const u32).read_unaligned();
	v34 = clt_r(v31, splat(v32 as u32));
	v35 = bic_r(v1, v34);
	return bsl_r(v35, splat(v32 as u32), v31);
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862c3f73964fe1ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v130);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v131, v127);
			v134 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v137);
			i959657a3afe67000(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i864d0f3580253ba8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v26, v22);
		v29 = (cx.fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(62464);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (cx.fp as u64).wrapping_add(25600);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				v48 = (cx.fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (cx.fp as u64).wrapping_add(32512);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (cx.fp as u64).wrapping_add(39424);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (cx.fp as u64).wrapping_add(46336);
				ic7b2a3fb4464f21a(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13, v33);
				v75 = (cx.fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86775b1721c6df19(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 1]))), v2);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86a19bff4c944739(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i40b1f416e4180bfc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ac51f516e4ef5b(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i0c8e23a0641fea0e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = id56936874f140b8d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i870402737a6c0c85(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i4503e469893a4301(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v24 = clt_r(v17, v22);
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i22ae8b9ad4cc7131(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, v22);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v26);
			v40 = bsl_r(v26, add_r(add_r(v22, mul_r(v31, v36)), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872fd6f1d14f323c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v120: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v269: bool;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v176: R<2>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v192: bool;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v298: u32;
	let mut v301: R<1>;
	let mut v305: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v194: R<1>;
	let mut v264: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v328: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v349: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v411: R<1>;
	let mut v229: u32;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v354: bool;
	let mut v413: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v356: R<1>;
	let mut v443: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: u32;
	let mut v542: R<2>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v400: R<1>;
	let mut v548: R<1>;
	v10 = k;
	v46 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v48 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ld_u32(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		v92 = fla((cx.fp as u64).wrapping_add(9472), 64);
		v93 = fla((cx.fp as u64).wrapping_add(11520), 64);
		id1ca4024cc7af06a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v89, a0, a1, a2, a3, a4, v55);
		v95 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(28672), &v89, 64);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(11520), &v89, 64);
		v99 = ld_u32(((cx.fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v100 = add_r(v48, splat(424u32 as u32));
		v101 = add_r(v100, splat(0u32 as u32));
		v104 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v101), 1);
		v106 = ne64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v107 = add_r(v100, splat(4u32 as u32));
		v110 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v107), 1);
		v111 = add_r(v55, splat(48u32 as u32));
		(v114, v115, v116, v117) = (v89, 0u32, splat64(0u64 as u64), v111);
		'l3: loop {
			'b8: {
				v118 = any(&v114);
				if v118 {
					v122 = clt_r(splat(v115 as u32), v75);
					v123 = (v115 < 64u32);
					v125 = and_r(v122, splat(if v123 { u32::MAX } else { 0 }));
					v126 = and_r(v114, v125);
					v127 = any(&v126);
					if v127 {
						'b12: {
							if v123 {
								v132 = 4u32.wrapping_mul(v115);
								v133 = add_r(v100, splat(v132 as u32));
								v136 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v126, v133), 1);
								v137 = cat_w(v136, R([vdupq_n_u32(0); 1]));
								v140 = v137;
								break 'b12;
							} else {
								v140 = splat64(0u64 as u64);
								break 'b12;
							}
						}
						'b21: {
							v141 = add_r(v48, splat(680u32 as u32));
							v142 = 4u32.wrapping_mul(v115);
							v143 = add_r(v141, splat(v142 as u32));
							v146 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v126, v143), 1);
							v147 = cat_w(v146, R([vdupq_n_u32(0); 1]));
							v149 = lt64(splat64(0u64 as u64), v140);
							v150 = and_r(v126, v149);
							v151 = any(&v150);
							if v151 {
								v153 = add64(v140, v147);
								v155 = v116;
								v156 = add64(v155, v153);
								v158 = lt64(v156, v155);
								v159 = bic_r(v150, v158);
								v161 = bsl_w(v150, bsl_w(v159, v156, splat64(18446744073709551615u64 as u64)), v116);
								v162 = add_r(v117, splat(16u32 as u32));
								v165 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v162), 1);
								v167 = sx64(v165);
								v168 = add_r(v117, splat(20u32 as u32));
								v171 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v168), 1);
								v173 = sx64(v171);
								(v189, v190, v191) = (v150, 0u32, splat(4294967295u32 as u32));
								'l20: loop {
									'b33: {
										v192 = any(&v189);
										if v192 {
											v201 = clt_r(splat(v190 as u32), v99);
											v204 = and_r(v201, ceq_r(v191, splat(4294967295u32 as u32)));
											v205 = and_r(v189, v204);
											v206 = any(&v205);
											if v206 {
												'b43: {
													v209 = if33233e8c3b5a6b2(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v205, splat64(a0 as u64), v92, splat(v190 as u32));
													v210 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v205, a0, v46, v209, 2u32);
													v211 = eq64(v210, v167);
													v212 = v211;
													v213 = and_r(v205, v212);
													v214 = any(&v213);
													if v214 {
														v217 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v213, a0, v46, v209, 3u32);
														v219 = bsl_r(v213, eq64(v217, v173), v211);
														v222 = v219;
														break 'b43;
													} else {
														v222 = v211;
														break 'b43;
													}
												}
												v223 = v222;
												v224 = and_r(v205, v223);
												v225 = bsl_r(v224, splat(v190 as u32), v191);
												v226 = bic_r(v205, v88);
												v227 = any(&v226);
												if v227 {
													v229 = v190.wrapping_add(1u32);
													(v189, v190, v191) = (v226, v229, v225);
													continue 'l20;
												} else {
													v194 = v225;
													break 'b33;
												}
											} else {
												v194 = v191;
												break 'b33;
											}
										} else {
											v194 = v191;
											break 'b33;
										}
									}
									v195 = bic_r(v150, v88);
									v197 = cne_r(v194, splat(4294967295u32 as u32));
									v198 = and_r(v195, v197);
									v199 = any(&v198);
									if v199 {
										'b51: {
											v232 = add_r(v48, splat(936u32 as u32));
											v234 = add_r(v232, mul_r(splat(8u32 as u32), v194));
											v236 = add64(splat64(a3 as u64), cat_w(v234, R([vdupq_n_u32(0); 1])));
											v237 = v115.wrapping_add(1u32);
											if ((v237 < 64u32)) {
												v241 = 4u32.wrapping_mul(v237);
												v242 = add_r(v100, splat(v241 as u32));
												v245 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v198, v242), 1);
												v246 = cat_w(v245, R([vdupq_n_u32(0); 1]));
												v249 = v246;
												break 'b51;
											} else {
												v249 = splat64(0u64 as u64);
												break 'b51;
											}
										}
										v250 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v198, v249, 65536u64);
										{ let i = words1(v234); stj_u64(v198, bsl_w(v198, { let w0 = l64(v250); let w1 = l64(v140); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v253 = add_r(v48, splat(1448u32 as u32));
										v255 = add_r(v253, mul_r(splat(4u32 as u32), v194));
										v257 = add64(splat64(a3 as u64), cat_w(v255, R([vdupq_n_u32(0); 1])));
										v258 = add_r(v117, splat(28u32 as u32));
										v261 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v198, v258), 1);
										{ let i = words1(v255); stj_u32(v198, v261, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v176 = v161;
										break 'b21;
									} else {
										v176 = v161;
										break 'b21;
									}
								}
							} else {
								v176 = v116;
								break 'b21;
							}
						}
						v177 = add_r(v117, splat(8u32 as u32));
						v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v177), 1);
						v185 = bsl_r(v126, add_r(v117, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v180)))), v117);
						v186 = bic_r(v126, v88);
						v187 = any(&v186);
						if v187 {
							v264 = v115.wrapping_add(1u32);
							(v114, v115, v116, v117) = (v186, v264, v176, v185);
							continue 'l3;
						} else {
							v120 = v176;
							break 'b8;
						}
					} else {
						v120 = v116;
						break 'b8;
					}
				} else {
					v120 = v116;
					break 'b8;
				}
			}
			(v267, v268) = (v89, 0u32);
			'l11: loop {
				'b19: {
					v269 = any(&v267);
					if v269 {
						v276 = clt_r(splat(v268 as u32), add_r(v75, splat(1u32 as u32)));
						v279 = and_r(v276, splat(if ((v268 < 64u32)) { u32::MAX } else { 0 }));
						v280 = and_r(v267, v279);
						v281 = any(&v280);
						if v281 {
							v284 = 4u32.wrapping_mul(v268);
							v285 = add_r(v100, splat(v284 as u32));
							{ let i = words1(v285); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v290 = add_r(add_r(v48, splat(680u32 as u32)), splat(v284 as u32));
							{ let i = words1(v290); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v294 = bic_r(v280, v88);
							v295 = any(&v294);
							if v295 {
								v298 = v268.wrapping_add(1u32);
								(v267, v268) = (v294, v298);
								continue 'l11;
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
				'b30: {
					v271 = v106;
					v272 = and_r(v89, v271);
					v273 = any(&v272);
					if v273 {
						v301 = add_r(v48, splat(420u32 as u32));
						{ let i = words1(v301); stj_u32(v272, v110, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v305 = add_r(v48, splat(408u32 as u32));
						{ let i = words1(v305); stj_u64(v272, v120, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b42: {
					v311 = add_r(v48, splat(16u32 as u32));
					v314 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v311), 1);
					v316 = ceq_r(v314, splat(0u32 as u32));
					v317 = and_r(v89, v316);
					v318 = bic_r(v89, v316);
					v319 = any(&v317);
					if v319 {
						'b46: {
							v322 = cne_r(v63, splat(4294967295u32 as u32));
							v323 = and_r(v317, v322);
							v324 = any(&v323);
							if v324 {
								v330 = fla((cx.fp as u64).wrapping_add(15360), 4);
								v331 = fla((cx.fp as u64).wrapping_add(15616), 4);
								v332 = iaa53f178508045ee(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v323, splat64(a0 as u64), v92, v63, v330, v331);
								v333 = cne_r(v332, splat(4294967295u32 as u32));
								v334 = v333;
								v335 = and_r(v323, v334);
								v336 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(16 * r))));
								v338 = and_r(v333, cne_r(v336, splat(4294967295u32 as u32)));
								v339 = v338;
								v340 = and_r(v323, v339);
								v341 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(16 * r))));
								v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
								v345 = bsl_r(v323, and_r(v338, cne_r(v341, v342)), splat(if false { u32::MAX } else { 0 }));
								v348 = v345;
								break 'b46;
							} else {
								v348 = splat(if false { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v349 = fla((cx.fp as u64).wrapping_add(15360), 4);
						{ let i = words1(iota(0)); stj_u32(v317, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v352, v353) = (v317, v348);
						'l52: loop {
							'b63: {
								v354 = any(&v352);
								if v354 {
									v362 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
									v363 = clt_r(v362, v99);
									v366 = and_r(v363, ceq_r(v353, R([vdupq_n_u32(0); 1])));
									v367 = and_r(v352, v366);
									v368 = any(&v367);
									if v368 {
										'b71: {
											v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
											v372 = cne_r(v371, v63);
											v373 = v372;
											v374 = and_r(v367, v373);
											v375 = any(&v374);
											if v375 {
												v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
												v379 = i90ef769ad25d987e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v374, splat64(a0 as u64), v92, v378);
												v380 = bsl_r(v374, v379, v372);
												v383 = v380;
												break 'b71;
											} else {
												v383 = v372;
												break 'b71;
											}
										}
										'b83: {
											v384 = v383;
											v385 = and_r(v367, v384);
											v386 = any(&v385);
											if v386 {
												v388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
												v389 = (((cx.fp as u64).wrapping_add(15360).wrapping_add(first(&v385) as u64 * 4)) as *const u32).read_unaligned();
												v390 = iffbf90dacfc8c0e9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v385, splat64(a0 as u64), v92, v389);
												v392 = bsl_r(v385, lt64(splat64(0u64 as u64), v390), v383);
												v395 = v392;
												break 'b83;
											} else {
												v395 = v383;
												break 'b83;
											}
										}
										v396 = bsl_r(v367, v395, v353);
										v397 = bic_r(v367, v88);
										v398 = any(&v397);
										if v398 {
											v400 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v397, add_r(v400, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v352, v353) = (v397, v396);
											continue 'l52;
										} else {
											v356 = v396;
											break 'b63;
										}
									} else {
										v356 = v353;
										break 'b63;
									}
								} else {
									v356 = v353;
									break 'b63;
								}
							}
							v357 = bic_r(v317, v88);
							v358 = v356;
							v359 = and_r(v357, v358);
							v360 = bsl_r(v359, splat(1u32 as u32), splat(0u32 as u32));
							v327 = v360;
							break 'b42;
						}
					} else {
						v327 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b55: {
					v328 = any(&v318);
					if v328 {
						v406 = cne_r(v314, splat(4u32 as u32));
						v407 = and_r(v318, v406);
						v408 = any(&v407);
						if v408 {
							v413 = add_r(v48, splat(408u32 as u32));
							v416 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v407, v413), 1);
							v417 = add_r(v48, splat(0u32 as u32));
							v420 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v407, v417), 1);
							v421 = v420;
							v422 = add_r(v48, splat(420u32 as u32));
							v425 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v407, v422), 1);
							v426 = cat_w(v425, R([vdupq_n_u32(0); 1]));
							v427 = v421;
							v429 = lt64(splat64(1u64 as u64), v426);
							v430 = bic_r(v407, v429);
							v432 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v407, v427, bsl_w(v430, splat64(1u64 as u64), v426));
							v434 = lt64(splat64(1u64 as u64), v416);
							v435 = bic_r(v407, v434);
							v436 = bsl_w(v435, splat64(1u64 as u64), v416);
							(v439, v440, v441, v442) = (v407, 0u32, v436, splat(if false { u32::MAX } else { 0 }));
							'l58: loop {
								'b70: {
									v443 = any(&v439);
									if v443 {
										v451 = clt_r(splat(v440 as u32), v99);
										v452 = and_r(v439, v451);
										v453 = any(&v452);
										if v453 {
											'b80: {
												v456 = i90ef769ad25d987e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v452, splat64(a0 as u64), v92, splat(v440 as u32));
												v458 = ceq_r(v456, R([vdupq_n_u32(0); 1]));
												v459 = and_r(v452, v458);
												v460 = bic_r(v452, v459);
												v461 = bic_r(v460, v88);
												v462 = any(&v461);
												if v462 {
													'b84: {
														v465 = add_r(v48, splat(152u32 as u32));
														v466 = 4u32.wrapping_mul(v440);
														v467 = add_r(v465, splat(v466 as u32));
														v470 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v461, v467), 1);
														v471 = cat_w(v470, R([vdupq_n_u32(0); 1]));
														v472 = iffbf90dacfc8c0e9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v461, splat64(a0 as u64), v92, v440);
														v473 = lt64(splat64(0u64 as u64), v471);
														v476 = and_r(v473, lt64(v471, v472));
														v477 = and_r(v461, v476);
														v478 = any(&v477);
														if v478 {
															v486 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v477, v441, v472);
															v488 = bsl_w(v477, bsl_w(v477, { let w0 = l64(v486); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v441);
															v491 = v488;
															break 'b84;
														} else {
															v491 = v441;
															break 'b84;
														}
													}
													v492 = eq64(v416, splat64(0u64 as u64));
													v493 = v492;
													v494 = and_r(v461, v493);
													v496 = add_r(add_r(v48, splat(88u32 as u32)), splat(v440 as u32));
													v499 = ld_u8(base_on(&v494, 0u64.wrapping_add((a3 as u64))), ix_on(v494, v496), 1);
													v502 = and_r(v492, cne_r(v499, splat(0u32 as u32)));
													v503 = v502;
													v504 = and_r(v461, v503);
													v506 = lt64(splat64(1u64 as u64), v471);
													v507 = bic_r(v504, v506);
													v512 = and_r(v502, ge64(v472, mul64(splat64(2u64 as u64), bsl_w(v507, splat64(1u64 as u64), v471))));
													v513 = and_r(v461, v512);
													v514 = bsl_r(v513, splat(if true { u32::MAX } else { 0 }), v442);
													(v481, v482) = (v491, v514);
													break 'b80;
												} else {
													(v481, v482) = (v441, v442);
													break 'b80;
												}
											}
											v483 = bic_r(v452, v88);
											v484 = any(&v483);
											if v484 {
												v516 = v440.wrapping_add(1u32);
												(v439, v440, v441, v442) = (v483, v516, v481, v482);
												continue 'l58;
											} else {
												(v445, v446) = (v481, v482);
												break 'b70;
											}
										} else {
											(v445, v446) = (v441, v442);
											break 'b70;
										}
									} else {
										(v445, v446) = (v441, v442);
										break 'b70;
									}
								}
								v447 = bic_r(v407, v88);
								v448 = any(&v447);
								if v448 {
									'b89: {
										v519 = and_r(v447, v271);
										v520 = any(&v519);
										if v520 {
											'b92: {
												v523 = lt64(v432, splat64(250u64 as u64));
												v525 = and_r(v523, ge64(v416, splat64(250u64 as u64)));
												v526 = v525;
												v527 = bic_r(v519, v526);
												v528 = any(&v527);
												if v528 {
													v542 = i4cc07dd432118dc9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v527, 8u64, v432);
													v544 = bsl_r(v527, lt64(v542, v416), v525);
													v547 = v544;
													break 'b92;
												} else {
													v547 = v525;
													break 'b92;
												}
											}
											v548 = bsl_r(v519, v547, v106);
											v531 = v548;
											break 'b89;
										} else {
											v531 = v106;
											break 'b89;
										}
									}
									v532 = v531;
									v533 = and_r(v447, v532);
									v534 = bic_r(v447, v532);
									v535 = bsl_r(v533, splat(2u32 as u32), v327);
									v538 = orr_r(ge64(v445, splat64(250u64 as u64)), v446);
									v539 = and_r(v534, v538);
									v540 = bsl_r(v539, splat(1u32 as u32), v535);
									v411 = v540;
									break 'b55;
								} else {
									v411 = v327;
									break 'b55;
								}
							}
						} else {
							v411 = v327;
							break 'b55;
						}
					} else {
						v411 = v327;
						break 'b55;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v411, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a85bad45fcb902(cx: Cx) {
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
	i6172d81ad1076eb5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

