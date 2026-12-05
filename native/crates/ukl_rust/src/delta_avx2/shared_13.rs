//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i303887a79701027f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3046c1b897375a6f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i87bf1b62df766ccc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = splat64(v35 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `ch_sk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3076a6e8adba1d59(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30b08caca6d55ff3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v351: bool;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v192: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v490: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v399: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v558: bool;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v538: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v633: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v658: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v615: R<1>;
	let mut v673: bool;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v781: bool;
	let mut v702: bool;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v740: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v847: u32;
	let mut v771: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v70 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v77 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v70, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v79 = i69110ade5118a2ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, a1, v39, v65, v77);
						v80 = lda_u64(v31, v55);
						v81 = add64(a0, splat64(200u64 as u64));
						v82 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v80, v81, v39);
						v84 = ceq_r(v79, splat(4294967295u32 as u32));
						v85 = and_r(v55, v84);
						v86 = any(&v85);
						if v86 {
							'b14: {
								v96 = cne_r(v82, splat(4294967295u32 as u32));
								v97 = and_r(v85, v96);
								v98 = bic_r(v85, v96);
								v99 = any(&v97);
								if v99 {
									v107 = i331fccabcfa44e0d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v97, a0, a1, a2, v82, a3, a4, a5, splat(0u32 as u32));
									v110 = v107;
									break 'b14;
								} else {
									v110 = splat(v12 as u32);
									break 'b14;
								}
							}
							v112 = bsl_r(v85, bsl_r(v98, splat(0u32 as u32), v110), splat(0u32 as u32));
							v113 = orr_r(v42, v85);
							(v102, v103) = (v113, v112);
							break 'b11;
						} else {
							(v102, v103) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v104 = bic_r(v55, v102);
					v105 = any(&v104);
					if v105 {
						v115 = lda_u64(v33, v104);
						v117 = lda_u32(add64(v115, v48), v104);
						v120 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v117.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v121 = lda_u64(v31, v104);
						v128 = lda_u32(add64(v121, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
						v131 = and_r(v120, ceq_r(v128, splat(4294967295u32 as u32)));
						v132 = and_r(v104, v131);
						v133 = bsl_r(v132, splat(0u32 as u32), v103);
						v134 = orr_r(v102, v132);
						v135 = bic_r(v104, v134);
						v136 = any(&v135);
						if v136 {
							'b29: {
								v139 = v120;
								v140 = and_r(v135, v139);
								v141 = bic_r(v135, v139);
								v142 = any(&v140);
								if v142 {
									v145 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v140, a0, v128);
									v148 = v145;
									break 'b29;
								} else {
									v148 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v149 = bsl_r(v141, splat(0u32 as u32), v148);
								v150 = lda_u64(v31, v135);
								v151 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, v150, v81, v39);
								v152 = lda_u64(v33, v135);
								v154 = lda_u32(add64(v152, v48), v135);
								v157 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v158 = v157;
								v159 = and_r(v135, v158);
								v160 = any(&v159);
								if v160 {
									v162 = lda_u64(v66, v159);
									v163 = lda_u64(v66, v159);
									v165 = lda_u32(add64(v163, splat64(324u64 as u64)), v159);
									v172 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v165, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v159);
									v175 = bsl_r(v159, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v172.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v157);
									v178 = v175;
									break 'b41;
								} else {
									v178 = v157;
									break 'b41;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v180 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i4fc887e6b7903e32(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, a0, a1, a2, v39, v79);
							v182 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v135, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v135, 352);
							v185 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, v179);
							(v187, v188, v189, v190, v191) = (v135, v185, v134, splat(0u32 as u32), v133);
							'l47: loop {
								'b64: {
									v192 = any(&v187);
									if v192 {
										v201 = cne_r(v188, splat(4294967295u32 as u32));
										v202 = and_r(v187, v201);
										v203 = any(&v202);
										if v203 {
											'b78: {
												v206 = and_r(v202, v139);
												v207 = any(&v206);
												if v207 {
													'b84: {
														v210 = cge_r(v188, v149);
														v211 = v210;
														v212 = bic_r(v206, v211);
														v213 = any(&v212);
														if v213 {
															v223 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v212, a0, v128, v188);
															v225 = bsl_r(v212, ceq_r(v223, R([vdupq_n_u32(0); 1])), v210);
															v228 = v225;
															break 'b84;
														} else {
															v228 = v210;
															break 'b84;
														}
													}
													v229 = bsl_r(v206, v228, v120);
													v216 = v229;
													break 'b78;
												} else {
													v216 = v120;
													break 'b78;
												}
											}
											'b95: {
												v217 = v216;
												v218 = and_r(v202, v217);
												v219 = bic_r(v202, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													v231 = ifd237b6d2c2a81cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v220, a0, a1, a2, v39, v79, v188);
													v233 = ceq_r(v231, R([vdupq_n_u32(0); 1]));
													v234 = and_r(v220, v233);
													v235 = orr_r(v218, v234);
													v236 = bic_r(v220, v235);
													v237 = bic_r(v236, v189);
													v238 = any(&v237);
													if v238 {
														'b112: {
															v247 = cne_r(v151, splat(4294967295u32 as u32));
															v248 = v247;
															v249 = and_r(v237, v248);
															v250 = any(&v249);
															if v250 {
																v253 = lda_u64(v31, v249);
																v254 = ia9aa3ab0f60e5e0d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v249, a0, v253, v81, v39, v151, v79, v188, v178);
																v256 = bsl_r(v249, ceq_r(v254, R([vdupq_n_u32(0); 1])), v247);
																v259 = v256;
																break 'b112;
															} else {
																v259 = v247;
																break 'b112;
															}
														}
														v260 = v259;
														v261 = and_r(v237, v260);
														v262 = orr_r(v235, v261);
														v263 = bic_r(v237, v262);
														v264 = bic_r(v263, v189);
														v265 = any(&v264);
														if v265 {
															v267 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v264, a0, a1, a2, v188, splat((1i64 as i32) as u32), a4, a5, v190);
															v268 = bsl_r(v264, v267, v190);
															if a3 {
																v271 = bsl_r(v264, v267, v191);
																v272 = orr_r(v189, v264);
																(v241, v242, v243) = (v272, v268, v271);
																break 'b95;
															} else {
																(v241, v242, v243) = (v189, v268, v191);
																break 'b95;
															}
														} else {
															(v241, v242, v243) = (v189, v190, v191);
															break 'b95;
														}
													} else {
														(v241, v242, v243) = (v189, v190, v191);
														break 'b95;
													}
												} else {
													(v241, v242, v243) = (v189, v190, v191);
													break 'b95;
												}
											}
											v244 = bic_r(v202, v241);
											v245 = any(&v244);
											if v245 {
												v275 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v244, v179);
												(v187, v188, v189, v190, v191) = (v244, v275, v241, v242, v243);
												continue 'l47;
											} else {
												(v194, v195, v196) = (v241, v242, v243);
												break 'b64;
											}
										} else {
											(v194, v195, v196) = (v189, v190, v191);
											break 'b64;
										}
									} else {
										(v194, v195, v196) = (v189, v190, v191);
										break 'b64;
									}
								}
								v197 = bic_r(v135, v194);
								v198 = any(&v197);
								if v198 {
									'b87: {
										v279 = cne_r(v151, splat(4294967295u32 as u32));
										v280 = and_r(v197, v279);
										v281 = bic_r(v197, v279);
										v282 = any(&v280);
										if v282 {
											v285 = i331fccabcfa44e0d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v280, a0, a1, a2, v151, a3, a4, a5, v195);
											v288 = v285;
											break 'b87;
										} else {
											v288 = splat(v12 as u32);
											break 'b87;
										}
									}
									v290 = bsl_r(v197, bsl_r(v281, v195, v288), v196);
									v291 = orr_r(v194, v197);
									(v89, v90, v91) = (v291, v290, v195);
									break 'b8;
								} else {
									(v89, v90, v91) = (v194, v196, v195);
									break 'b8;
								}
							}
						} else {
							(v89, v90, v91) = (v134, v133, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v89, v90, v91) = (v102, v103, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v89, v90, v91) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v92 = bic_r(v43, v89);
			v93 = any(&v92);
			if v93 {
				'b23: {
					v293 = lda_u64(v31, v92);
					v294 = add64(a0, splat64(200u64 as u64));
					v295 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v92, v293, v294, v39);
					v297 = cne_r(v295, splat(4294967295u32 as u32));
					v298 = and_r(v92, v297);
					v299 = any(&v298);
					if v299 {
						v302 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v298, 48);
						v304 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v305 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v307 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v295));
						v310 = lda_u32(add64(v305, cat_w(v307, R([vdupq_n_u32(0); 1]))), v298);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v298, 48);
						v312 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v316 = lda_u32(add64(v312, cat_w(add_r(v307, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v298);
						v318 = cge_r(v310, v316);
						v319 = and_r(v298, v318);
						v320 = bsl_r(v319, splat(0u32 as u32), v90);
						v321 = orr_r(v89, v319);
						v322 = bic_r(v298, v321);
						v323 = any(&v322);
						if v323 {
							v332 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v294), &v322, 48);
							v334 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v335 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v336 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v341 = lda_u32(add64(v334, mul64(cat_w(add_r(v336, v295), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v322);
							v342 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v322, a0, v341);
							(v345, v346, v347, v348, v349, v350) = (v322, v310, v321, splat(v27 as u32), v91, v320);
							'l26: loop {
								'b38: {
									v351 = any(&v345);
									if v351 {
										v361 = clt_r(v346, v316);
										v362 = and_r(v345, v361);
										v363 = any(&v362);
										if v363 {
											'b50: {
												v366 = i52b521d9998630ad(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v362, a0, a1, a2, v342, v346);
												v368 = ceq_r(v366, R([vdupq_n_u32(0); 1]));
												v369 = and_r(v362, v368);
												v370 = bic_r(v362, v369);
												v371 = bic_r(v370, v347);
												v372 = any(&v371);
												if v372 {
													v376 = lda_u64(add64(v342, splat64(600u64 as u64)), v371);
													v382 = lda_u32(add64(v342, add64(v376, cat_w(mul_r(splat(4u32 as u32), v346), R([vdupq_n_u32(0); 1])))), v371);
													v383 = bsl_r(v371, v382, v348);
													v384 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v371, a0, a1, a2, v346, v383, a4, a5, v349);
													v385 = bsl_r(v371, v384, v349);
													if a3 {
														v395 = bsl_r(v371, v384, v350);
														v396 = orr_r(v347, v371);
														(v388, v389, v390, v391) = (v396, v383, v385, v395);
														break 'b50;
													} else {
														(v388, v389, v390, v391) = (v347, v383, v385, v350);
														break 'b50;
													}
												} else {
													(v388, v389, v390, v391) = (v347, v348, v349, v350);
													break 'b50;
												}
											}
											v392 = bic_r(v362, v388);
											v393 = any(&v392);
											if v393 {
												v399 = add_r(v346, splat(1u32 as u32));
												(v345, v346, v347, v348, v349, v350) = (v392, v399, v388, v389, v390, v391);
												continue 'l26;
											} else {
												(v353, v354, v355) = (v388, v390, v391);
												break 'b38;
											}
										} else {
											(v353, v354, v355) = (v347, v349, v350);
											break 'b38;
										}
									} else {
										(v353, v354, v355) = (v347, v349, v350);
										break 'b38;
									}
								}
								v356 = bic_r(v322, v353);
								v357 = bsl_r(v356, v354, v355);
								v358 = orr_r(v353, v356);
								(v326, v327, v328) = (v358, v357, v354);
								break 'b23;
							}
						} else {
							(v326, v327, v328) = (v321, v320, v91);
							break 'b23;
						}
					} else {
						(v326, v327, v328) = (v89, v90, v91);
						break 'b23;
					}
				}
				v329 = bic_r(v92, v326);
				v330 = any(&v329);
				if v330 {
					v402 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v329, 48);
					v404 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v405 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v406 = cle_r(v405, splat(1u32 as u32));
					v407 = v406;
					v408 = bic_r(v329, v407);
					v409 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v414 = ceq_r(orr_r(v406, ceq_r(v410, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v415 = and_r(v329, v414);
					v416 = bsl_r(v415, splat(0u32 as u32), v327);
					v417 = orr_r(v326, v415);
					v418 = bic_r(v329, v417);
					v419 = any(&v418);
					if v419 {
						'b46: {
							v422 = lda_u64(v31, v418);
							v423 = mul_r(splat(8u32 as u32), v39);
							v429 = lda_u32(add64(v422, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v423, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v418);
							v430 = lda_u64(v31, v418);
							v436 = lda_u32(add64(v430, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v423, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v418);
							v437 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, a0, v429);
							v438 = lda_u64(v33, v418);
							v440 = lda_u32(add64(v438, v48), v418);
							v444 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v440.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v445 = bic_r(v418, v444);
							v447 = bsl_r(v445, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v448 = if3ce816034923757(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, a0, a1);
							v449 = v447;
							v450 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, v294, v449, v448);
							v451 = sub_r(R([vdupq_n_u32(0); 1]), v449);
							v452 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, v294, v451, v448);
							v454 = ceq_r(v436, splat(4294967295u32 as u32));
							v455 = and_r(v418, v454);
							v456 = any(&v455);
							if v456 {
								v459 = ceq_r(v429, splat(4294967295u32 as u32));
								v462 = orr_r(v459, ceq_r(v452, R([vdupq_n_u32(0); 1])));
								v463 = and_r(v455, v462);
								v464 = bsl_r(v463, splat(0u32 as u32), v416);
								v465 = orr_r(v417, v463);
								v466 = bic_r(v455, v465);
								v467 = any(&v466);
								if v467 {
									v476 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v477 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i051c4c6dd11a2f04(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v466, a0, v429);
									v479 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v466, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v466, 352);
									v482 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v466, v476);
									(v485, v486, v487, v488, v489) = (v466, v482, v465, v328, v464);
									'l51: loop {
										'b67: {
											v490 = any(&v485);
											if v490 {
												v500 = cne_r(v486, splat(4294967295u32 as u32));
												v501 = and_r(v485, v500);
												v502 = any(&v501);
												if v502 {
													'b81: {
														v505 = ifd237b6d2c2a81cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v501, a0, a1, a2, v39, v429, v486);
														v506 = ceq_r(v505, R([vdupq_n_u32(0); 1]));
														v507 = v506;
														v508 = bic_r(v501, v507);
														v509 = any(&v508);
														if v509 {
															v512 = i86feef72e301bb27(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v508, a0, a1, a2, v39, v486, (-1i64 as i32));
															v514 = bsl_r(v508, ceq_r(v512, R([vdupq_n_u32(0); 1])), v506);
															v517 = v514;
															break 'b81;
														} else {
															v517 = v506;
															break 'b81;
														}
													}
													'b98: {
														v518 = v517;
														v519 = and_r(v501, v518);
														v520 = bic_r(v501, v519);
														v521 = bic_r(v520, v487);
														v522 = any(&v521);
														if v522 {
															v524 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v521, a0, a1, a2, v486, v451, a4, a5, v488);
															v525 = bsl_r(v521, v524, v488);
															if a3 {
																v534 = bsl_r(v521, v524, v489);
																v535 = orr_r(v487, v521);
																(v528, v529, v530) = (v535, v525, v534);
																break 'b98;
															} else {
																(v528, v529, v530) = (v487, v525, v489);
																break 'b98;
															}
														} else {
															(v528, v529, v530) = (v487, v488, v489);
															break 'b98;
														}
													}
													v531 = bic_r(v501, v528);
													v532 = any(&v531);
													if v532 {
														v538 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v531, v476);
														(v485, v486, v487, v488, v489) = (v531, v538, v528, v529, v530);
														continue 'l51;
													} else {
														(v492, v493, v494) = (v528, v529, v530);
														break 'b67;
													}
												} else {
													(v492, v493, v494) = (v487, v488, v489);
													break 'b67;
												}
											} else {
												(v492, v493, v494) = (v487, v488, v489);
												break 'b67;
											}
										}
										v495 = bic_r(v466, v492);
										v496 = bsl_r(v495, v493, v494);
										v497 = orr_r(v492, v495);
										(v470, v471, v472) = (v497, v493, v496);
										break 'b46;
									}
								} else {
									(v470, v471, v472) = (v465, v328, v464);
									break 'b46;
								}
							} else {
								(v470, v471, v472) = (v417, v328, v416);
								break 'b46;
							}
						}
						v473 = bic_r(v418, v470);
						v474 = any(&v473);
						if v474 {
							'b68: {
								v541 = v450;
								v542 = and_r(v473, v541);
								v543 = bic_r(v473, v541);
								v544 = any(&v542);
								if v544 {
									v547 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v542, a0, v436);
									v550 = v547;
									break 'b68;
								} else {
									v550 = splat(v12 as u32);
									break 'b68;
								}
							}
							v551 = bsl_r(v543, v437, v550);
							(v553, v554, v555, v556, v557) = (v473, v437, v470, v471, v472);
							'l75: loop {
								'b92: {
									v558 = any(&v553);
									if v558 {
										v567 = clt_r(v554, v551);
										v568 = and_r(v553, v567);
										v569 = any(&v568);
										if v569 {
											'b109: {
												v572 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v568, a0, v436, v554);
												v573 = ceq_r(v572, R([vdupq_n_u32(0); 1]));
												v574 = v573;
												v575 = bic_r(v568, v574);
												v576 = any(&v575);
												if v576 {
													v579 = ifd237b6d2c2a81cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v575, a0, a1, a2, v39, v436, v554);
													v581 = bsl_r(v575, ceq_r(v579, R([vdupq_n_u32(0); 1])), v573);
													v584 = v581;
													break 'b109;
												} else {
													v584 = v573;
													break 'b109;
												}
											}
											'b118: {
												v585 = v584;
												v586 = bic_r(v568, v585);
												v587 = any(&v586);
												if v587 {
													v589 = i86feef72e301bb27(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v586, a0, a1, a2, v39, v554, (1i64 as i32));
													v591 = bsl_r(v586, ceq_r(v589, R([vdupq_n_u32(0); 1])), v584);
													v594 = v591;
													break 'b118;
												} else {
													v594 = v584;
													break 'b118;
												}
											}
											'b130: {
												v595 = v594;
												v596 = and_r(v568, v595);
												v597 = bic_r(v568, v596);
												v598 = bic_r(v597, v555);
												v599 = any(&v598);
												if v599 {
													v601 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v598, a0, a1, a2, v554, v449, a4, a5, v556);
													v602 = bsl_r(v598, v601, v556);
													if a3 {
														v611 = bsl_r(v598, v601, v557);
														v612 = orr_r(v555, v598);
														(v605, v606, v607) = (v612, v602, v611);
														break 'b130;
													} else {
														(v605, v606, v607) = (v555, v602, v557);
														break 'b130;
													}
												} else {
													(v605, v606, v607) = (v555, v556, v557);
													break 'b130;
												}
											}
											v608 = bic_r(v568, v605);
											v609 = any(&v608);
											if v609 {
												v615 = add_r(v554, splat(1u32 as u32));
												(v553, v554, v555, v556, v557) = (v608, v615, v605, v606, v607);
												continue 'l75;
											} else {
												(v560, v561, v562) = (v605, v606, v607);
												break 'b92;
											}
										} else {
											(v560, v561, v562) = (v555, v556, v557);
											break 'b92;
										}
									} else {
										(v560, v561, v562) = (v555, v556, v557);
										break 'b92;
									}
								}
								v563 = bic_r(v473, v560);
								v564 = any(&v563);
								if v564 {
									v618 = ceq_r(v429, splat(4294967295u32 as u32));
									v621 = orr_r(v618, ceq_r(v452, R([vdupq_n_u32(0); 1])));
									v622 = and_r(v563, v621);
									v623 = bsl_r(v622, v561, v562);
									v624 = orr_r(v560, v622);
									v625 = bic_r(v563, v624);
									v626 = any(&v625);
									if v626 {
										(v631, v632) = (v625, v436);
										'l115: loop {
											'b127: {
												v633 = any(&v631);
												if v633 {
													v640 = cne_r(v632, splat(4294967295u32 as u32));
													v643 = and_r(v640, cne_r(v632, v429));
													v644 = and_r(v631, v643);
													v645 = any(&v644);
													if v645 {
														v648 = fla((cx.fp as u64).wrapping_add(12032), 80);
														i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v644, a0, v632);
														v650 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v644, 80);
														v653 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v654 = bsl_r(v644, v653, v632);
														v655 = bic_r(v644, v624);
														(v631, v632) = (v655, v654);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v636 = ceq_r(v632, v429);
												v637 = and_r(v625, v636);
												v638 = any(&v637);
												if v638 {
													v658 = bsl_r(v637, v436, v632);
													(v667, v668, v669, v670, v671, v672) = (v637, v658, splat(v12 as u32), v624, v561, v623);
													'l135: loop {
														'b143: {
															v673 = any(&v667);
															if v673 {
																v680 = cne_r(v668, v429);
																v681 = and_r(v667, v680);
																v682 = any(&v681);
																if v682 {
																	v685 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v686 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v681, a0, v668);
																	v688 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v681, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v681, 80);
																	v692 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v693 = bsl_r(v681, v692, v669);
																	v694 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v681, v685);
																	(v697, v698, v699, v700, v701) = (v681, 0u32, v670, v671, v672);
																	'l145: loop {
																		'b155: {
																			v702 = any(&v697);
																			if v702 {
																				v711 = clt_r(splat(v698 as u32), v694);
																				v712 = and_r(v697, v711);
																				v713 = any(&v712);
																				if v713 {
																					'b161: {
																						v716 = i714f04f156661c21(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v712, a0, v685, splat(v698 as u32));
																						v717 = ceq_r(v716, splat(4294967295u32 as u32));
																						v719 = orr_r(v717, cge_r(v716, v437));
																						v720 = v719;
																						v721 = bic_r(v712, v720);
																						v722 = any(&v721);
																						if v722 {
																							v725 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v721, a0, v693, v716);
																							v727 = bsl_r(v721, ceq_r(v725, R([vdupq_n_u32(0); 1])), v719);
																							v730 = v727;
																							break 'b161;
																						} else {
																							v730 = v719;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v731 = v730;
																						v732 = bic_r(v712, v731);
																						v733 = any(&v732);
																						if v733 {
																							v735 = ifd237b6d2c2a81cf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v732, a0, a1, a2, v39, v429, v716);
																							v737 = bsl_r(v732, ceq_r(v735, R([vdupq_n_u32(0); 1])), v730);
																							v740 = v737;
																							break 'b167;
																						} else {
																							v740 = v730;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v741 = v740;
																						v742 = bic_r(v712, v741);
																						v743 = any(&v742);
																						if v743 {
																							v745 = i86feef72e301bb27(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v742, a0, a1, a2, v39, v716, (-1i64 as i32));
																							v747 = bsl_r(v742, ceq_r(v745, R([vdupq_n_u32(0); 1])), v740);
																							v750 = v747;
																							break 'b173;
																						} else {
																							v750 = v740;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v751 = v750;
																						v752 = and_r(v712, v751);
																						v753 = bic_r(v712, v752);
																						v754 = bic_r(v753, v699);
																						v755 = any(&v754);
																						if v755 {
																							v757 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v754, a0, a1, a2, v716, v451, a4, a5, v700);
																							v758 = bsl_r(v754, v757, v700);
																							if a3 {
																								v767 = bsl_r(v754, v757, v701);
																								v768 = orr_r(v699, v754);
																								(v761, v762, v763) = (v768, v758, v767);
																								break 'b183;
																							} else {
																								(v761, v762, v763) = (v699, v758, v701);
																								break 'b183;
																							}
																						} else {
																							(v761, v762, v763) = (v699, v700, v701);
																							break 'b183;
																						}
																					}
																					v764 = bic_r(v712, v761);
																					v765 = any(&v764);
																					if v765 {
																						v771 = v698.wrapping_add(1u32);
																						(v697, v698, v699, v700, v701) = (v764, v771, v761, v762, v763);
																						continue 'l145;
																					} else {
																						(v704, v705, v706) = (v761, v762, v763);
																						break 'b155;
																					}
																				} else {
																					(v704, v705, v706) = (v699, v700, v701);
																					break 'b155;
																				}
																			} else {
																				(v704, v705, v706) = (v699, v700, v701);
																				break 'b155;
																			}
																		}
																		v707 = bic_r(v681, v704);
																		v708 = bsl_r(v707, v693, v668);
																		(v667, v668, v669, v670, v671, v672) = (v707, v708, v693, v704, v705, v706);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v675 = bic_r(v637, v670);
														v676 = bsl_r(v675, v671, v672);
														v677 = orr_r(v670, v675);
														(v661, v662, v663) = (v677, v671, v676);
														break 'b136;
													}
												} else {
													(v661, v662, v663) = (v624, v561, v623);
													break 'b136;
												}
											}
											v664 = bic_r(v625, v661);
											v665 = any(&v664);
											if v665 {
												(v776, v777, v778, v779, v780) = (v664, 0u32, v661, v662, v663);
												'l144: loop {
													'b152: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(splat(v777 as u32), v437);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b160: {
																	v795 = i5f45ebfe396177bd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v791, a0, v429, v777);
																	v796 = ceq_r(v795, R([vdupq_n_u32(0); 1]));
																	v797 = v796;
																	v798 = bic_r(v791, v797);
																	v799 = any(&v798);
																	if v799 {
																		v802 = i5f45ebfe396177bd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v798, a0, v436, v777);
																		v803 = bsl_r(v798, v802, v796);
																		v806 = v803;
																		break 'b160;
																	} else {
																		v806 = v796;
																		break 'b160;
																	}
																}
																'b166: {
																	v807 = v806;
																	v808 = bic_r(v791, v807);
																	v809 = any(&v808);
																	if v809 {
																		v811 = i32e2c9b28c8dea33(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v808, a0, a1, a2, v39, v429, v777);
																		v813 = bsl_r(v808, ceq_r(v811, R([vdupq_n_u32(0); 1])), v806);
																		v816 = v813;
																		break 'b166;
																	} else {
																		v816 = v806;
																		break 'b166;
																	}
																}
																'b172: {
																	v817 = v816;
																	v818 = bic_r(v791, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = i1f2a4a5cc83aeb6f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, a2, v39, v777, (-1i64 as i32));
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																		v826 = v823;
																		break 'b172;
																	} else {
																		v826 = v816;
																		break 'b172;
																	}
																}
																'b180: {
																	v827 = v826;
																	v828 = and_r(v791, v827);
																	v829 = bic_r(v791, v828);
																	v830 = bic_r(v829, v778);
																	v831 = any(&v830);
																	if v831 {
																		v833 = iff3ab094dd670b63(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v830, a0, a1, a2, splat(v777 as u32), v451, a4, a5, v779);
																		v834 = bsl_r(v830, v833, v779);
																		if a3 {
																			v843 = bsl_r(v830, v833, v780);
																			v844 = orr_r(v778, v830);
																			(v837, v838, v839) = (v844, v834, v843);
																			break 'b180;
																		} else {
																			(v837, v838, v839) = (v778, v834, v780);
																			break 'b180;
																		}
																	} else {
																		(v837, v838, v839) = (v778, v779, v780);
																		break 'b180;
																	}
																}
																v840 = bic_r(v791, v837);
																v841 = any(&v840);
																if v841 {
																	v847 = v777.wrapping_add(1u32);
																	(v776, v777, v778, v779, v780) = (v840, v847, v837, v838, v839);
																	continue 'l144;
																} else {
																	(v783, v784, v785) = (v837, v838, v839);
																	break 'b152;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b152;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b152;
														}
													}
													v786 = bic_r(v664, v783);
													v787 = bsl_r(v786, v784, v785);
													v59 = v787;
													break 'b5;
												}
											} else {
												v59 = v663;
												break 'b5;
											}
										}
									} else {
										v59 = v623;
										break 'b5;
									}
								} else {
									v59 = v562;
									break 'b5;
								}
							}
						} else {
							v59 = v472;
							break 'b5;
						}
					} else {
						v59 = v416;
						break 'b5;
					}
				} else {
					v59 = v327;
					break 'b5;
				}
			} else {
				v59 = v90;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30cec492f60443e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i564e56d3998e95f7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i80c2dc0c873c25a3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30fd948737d2d6e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, splat(v23 as u32));
							v38 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = i802b13e23115af99(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3111462fb6eaa0d4(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i311280b490e8b15c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: bool;
	let mut v126: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v231: u32;
	let mut v249: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 7] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v147)) {
				return ;
			} else {
				'b18: {
					v151 = (v86 == 0u32);
					if v151 {
						v155 = v87;
						break 'b18;
					} else {
						v155 = splat(if v151 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v156 = v155;
					v157 = and_r(v11, v156);
					v158 = any(&v157);
					if v158 {
						v160 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v162 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v60, v162);
						v164 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v157, 16);
						{ let i = words1(iota(0)); stj_u64(v157, splat64(v163 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v167 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v169 = (((v163.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v157, splat(v169 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v157, 16);
						v173 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v157, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v157, 16);
						if v158 {
							(v186, v187, v188) = (splat(v43 as u32), 0u32, splat(v43 as u32));
							'l24: loop {
								v189 = fla((cx.fp as u64).wrapping_add(23296), 24);
								v191 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v192 = bsl_r(v157, splat(v191 as u32), v186);
								v194 = add_r(sub_r(v192, splat(3u32 as u32)), splat(v187 as u32));
								v195 = fla((cx.fp as u64).wrapping_add(24064), 24);
								ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v139, v194);
								v197 = fla((cx.fp as u64).wrapping_add(36864), 24);
								cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v157, 24);
								cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v157, 24);
								v200 = ie224bebcea1ae74a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v189);
								v201 = i1857467f5518245a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v160, v189, v200);
								v205 = v131.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v187)) as u64)));
								v207 = ceq_r(v201, splat(4294967295u32 as u32));
								v208 = and_r(v157, v207);
								v209 = bic_r(v157, v207);
								v211 = bsl_r(v209, v201, bsl_r(v208, splat(0u32 as u32), v188));
								(((v205 as u64)) as *mut u32).write_unaligned((words1(v211)[last(&v157)] as u32));
								if v158 {
									v216 = v187.wrapping_add(1u32);
									if v158 {
										if ((v216 < 3u32)) {
											(v186, v187, v188) = (v192, v216, v211);
											continue 'l24;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				v178 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v179 = fla((cx.fp as u64).wrapping_add(27392), 168);
				ifffc136f5f4ca9dc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v139, v86);
				v181 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v11, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v11, 168);
				v184 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v86);
				(v224, v225, v226, v227) = (v11, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v228 = any(&v224);
						if v228 {
							v234 = clt_r(v225, splat(v184 as u32));
							v235 = and_r(v224, v234);
							v236 = any(&v235);
							if v236 {
								v239 = i2172ab8a72ed061c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v235, v178, v225);
								v240 = v239;
								v241 = and_r(v235, v240);
								v242 = bic_r(v235, v240);
								v244 = bsl_r(v242, splat(0u32 as u32), bsl_r(v241, splat(1u32 as u32), v226));
								v246 = bsl_r(v235, add_r(v227, v244), v227);
								if v236 {
									v249 = add_r(v225, splat(a31 as u32));
									(v224, v225, v226, v227) = (v235, v249, v244, v246);
									continue 'l25;
								} else {
									v230 = v246;
									break 'b34;
								}
							} else {
								v230 = v227;
								break 'b34;
							}
						} else {
							v230 = v227;
							break 'b34;
						}
					}
					v231 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v230, a30, a31, a27);
					if v90 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3127f4285613854a(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = i8fff8069048bfda6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i313ae62981978017(cx: Cx) {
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
	i4a46d538bc5189e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31554fa0fdc4d050(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v33: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v53: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v54: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v58: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v171: bool;
	let mut v59: bool;
	let mut v82: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v157: u32;
	let mut v93: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: bool;
	let mut v177: u32;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v179: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	let mut v194: u32;
	let mut v199: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v208: bool;
	let mut v213: u32;
	let mut v214: u32;
	let mut v122: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v219: u32;
	let mut v104: bool;
	let mut v137: u32;
	let mut v149: u32;
	let mut v106: bool;
	let mut v145: u32;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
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
	'l4: loop {
		'b12: {
			if v17 {
				(v43, v44) = (0u32, false);
				'l11: loop {
					'b19: {
						v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v43));
						v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v51 = (v50 == 0u32);
						if v51 {
							v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v65 = (v64 > 0u32);
							v68 = v65;
							break 'b19;
						} else {
							v68 = v51;
							break 'b19;
						}
					}
					'b27: {
						if ((!v68)) {
							v58 = v44;
							break 'b27;
						} else {
							v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
							v75 = (((v74 as u64)) as *const u32).read_unaligned();
							if ((((v75 & 4u32)) != 0u32)) {
								v58 = v44;
								break 'b27;
							} else {
								v82 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
								v87 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v87.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v17 {
									v93 = 0u32;
									'l41: loop {
										'b49: {
											v95 = 1200u32.wrapping_add(16u32.wrapping_mul(v93));
											v99 = (((a0.wrapping_add(((v95.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v100 = (v99 == 0u32);
											if v100 {
												v112 = (((a0.wrapping_add(((v95.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v113 = (v112 > 0u32);
												v116 = v113;
												break 'b49;
											} else {
												v116 = v100;
												break 'b49;
											}
										}
										'b57: {
											if ((!v116)) {
												break 'b57;
											} else {
												'b66: {
													v122 = (((a0.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
													v127 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *const u32).read_unaligned();
													v131 = (((a0.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v131 != a3)) {
														v137 = (((a0.wrapping_add(((v95.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v137 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v106 = idc0efc0e32949178(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v93, v91);
												if ((!v106)) {
													break 'b57;
												} else {
													v145 = (((v74 as u64)) as *const u32).read_unaligned();
													(((v74 as u64)) as *mut u32).write_unaligned(((v145 | 4u32)));
													v58 = true;
													break 'b27;
												}
											}
										}
										v104 = any(&v2);
										if v104 {
											v149 = v93.wrapping_add(1u32);
											if v104 {
												if ((v149 < a1)) {
													v93 = v149;
													continue 'l41;
												} else {
													v58 = v44;
													break 'b27;
												}
											} else {
												v58 = v44;
												break 'b27;
											}
										} else {
											v58 = v44;
											break 'b27;
										}
									}
								} else {
									v58 = v44;
									break 'b27;
								}
							}
						}
					}
					v59 = any(&v2);
					if v59 {
						v157 = v43.wrapping_add(1u32);
						if v59 {
							if ((v157 < a1)) {
								(v43, v44) = (v157, v58);
								continue 'l11;
							} else {
								v53 = v58;
								break 'b12;
							}
						} else {
							v53 = v58;
							break 'b12;
						}
					} else {
						v53 = v58;
						break 'b12;
					}
				}
			} else {
				v53 = false;
				break 'b12;
			}
		}
		'b22: {
			v54 = any(&v2);
			if v54 {
				if v53 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v54 {
				if v54 {
					if v17 {
						(v173, v174, v175, v176, v177) = (0u32, v9, v9, false, v9);
						'l42: loop {
							'b52: {
								v179 = 1200u32.wrapping_add(16u32.wrapping_mul(v173));
								v182 = a0.wrapping_add(((v179.wrapping_add(8u32) as u64)));
								v183 = (((v182 as u64)) as *const u32).read_unaligned();
								v184 = if any(&v2) { v183 } else { v174 };
								if ((((v184 & 4u32)) != 0u32)) {
									v194 = (((a0.wrapping_add(((v179 as u64))) as u64)) as *const u32).read_unaligned();
									v199 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v194)) as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((a0.wrapping_add(((v199.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = if any(&v2) { v203 } else { v175 };
									if ((v204 == a4)) {
										v208 = if any(&v2) { true } else { v176 };
										(v211, v212) = (v204, v208);
										break 'b52;
									} else {
										(v211, v212) = (v204, v176);
										break 'b52;
									}
								} else {
									(v211, v212) = (v175, v176);
									break 'b52;
								}
							}
							v213 = (((v182 as u64)) as *const u32).read_unaligned();
							v214 = if any(&v2) { v213 } else { v177 };
							(((v182 as u64)) as *mut u32).write_unaligned(((v214 & ((!4u32)))));
							if v54 {
								v219 = v173.wrapping_add(1u32);
								if v54 {
									if ((v219 < a1)) {
										(v173, v174, v175, v176, v177) = (v219, v184, v211, v212, v214);
										continue 'l42;
									} else {
										v171 = v212;
										break 'b32;
									}
								} else {
									v171 = v212;
									break 'b32;
								}
							} else {
								v171 = v212;
								break 'b32;
							}
						}
					} else {
						v171 = false;
						break 'b32;
					}
				} else {
					v171 = false;
					break 'b32;
				}
			} else {
				v171 = v15;
				break 'b32;
			}
		}
		return v171;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ac96214b45afa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31b3c02f3dbd040d(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i2e4aa545a3c2bb05(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ec32e2019b5dcf(cx: Cx) {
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
	i3af9b12674c7be23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i320900aa284ee979(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			v24 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i0e419b8df8be9c7b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, v28);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3273add54b1f5b3e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i327d9d7435a7a668(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32ab8ce0d32ed812(cx: Cx) {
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
	i49ecddea06642f3a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32b8cb2c7df12ad9(cx: Cx) {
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
	i0c95c57da7b834db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32e2c9b28c8dea33(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v35: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	v2 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	(v24, v25, v26, v27, v28, v29, v30) = (v2, 0u32, splat(v10 as u32), splat(v10 as u32), splat(if v22 { u32::MAX } else { 0 }), v11, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v24);
			if v31 {
				v38 = add64(a0, splat64(176u64 as u64));
				v39 = lda_u64(v38, v24);
				v43 = lda_u32(add64(v39, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v44 = bsl_r(v24, v43, v26);
				v46 = clt_r(splat(v25 as u32), v44);
				v47 = and_r(v24, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v55 = bsl_r(v47, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25))) as u32)), v27);
						v56 = lda_u64(v38, v47);
						v57 = cat_w(v55, R([vdupq_n_u32(0); 1]));
						v59 = lda_u32(add64(v56, v57), v47);
						v61 = ceq_r(v59, splat(3u32 as u32));
						v62 = and_r(v47, v61);
						v63 = bic_r(v47, v61);
						v64 = any(&v62);
						if v64 {
							v67 = add64(a0, splat64(184u64 as u64));
							v68 = lda_u64(v67, v62);
							v69 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v68, a3, a4, splat(a5 as u32), splat(v25 as u32));
							v70 = lda_u64(v67, v62);
							v71 = lda_u64(v38, v62);
							v75 = lda_u32(add64(v71, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
							v78 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v70, a3, a4, splat(a5 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(v75.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v80 = ne64(v69, v78);
							v81 = and_r(v62, v80);
							v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v28);
							v83 = orr_r(v29, v81);
							(v86, v87) = (v82, v83);
							break 'b9;
						} else {
							(v86, v87) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v88 = any(&v63);
						if v88 {
							'b15: {
								v90 = lda_u64(v38, v63);
								v92 = lda_u32(add64(v90, v57), v63);
								v93 = ceq_r(v92, splat(2u32 as u32));
								v95 = orr_r(v93, ceq_r(v92, splat(4u32 as u32)));
								v98 = bsl_r(v63, orr_r(v95, ceq_r(v92, splat(5u32 as u32))), v30);
								v99 = v98;
								v100 = and_r(v63, v99);
								v101 = any(&v100);
								if v101 {
									v111 = lda_u64(add64(a0, splat64(184u64 as u64)), v100);
									v112 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, v111, a3, a4, splat(a5 as u32), splat(v25 as u32));
									v113 = i4af459b09e23cdb6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, a1, v55);
									v115 = bsl_r(v100, ne64(v112, v113), v98);
									v118 = v115;
									break 'b15;
								} else {
									v118 = v98;
									break 'b15;
								}
							}
							v119 = v118;
							v120 = and_r(v63, v119);
							v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v86);
							v122 = orr_r(v87, v120);
							(v104, v105, v106) = (v122, v121, v98);
							break 'b14;
						} else {
							(v104, v105, v106) = (v87, v86, v30);
							break 'b14;
						}
					}
					v107 = bic_r(v47, v104);
					v108 = any(&v107);
					if v108 {
						v124 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30) = (v107, v124, v44, v55, v105, v104, v106);
						continue 'l1;
					} else {
						(v33, v34) = (v104, v105);
						break 'b6;
					}
				} else {
					(v33, v34) = (v29, v28);
					break 'b6;
				}
			} else {
				(v33, v34) = (v29, v28);
				break 'b6;
			}
		}
		v35 = bic_r(v2, v33);
		return bsl_r(v35, splat(if true { u32::MAX } else { 0 }), v34);
	}
}

