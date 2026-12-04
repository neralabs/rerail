//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib78fc52924046f22(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v376: bool;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v399: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: u64;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v522: R<2>;
	let mut v526: R<2>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v411: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v221: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v537: bool;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v435: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v607: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v564: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v628: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v692: bool;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v707: R<2>;
	let mut v708: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v716: R<2>;
	let mut v720: R<2>;
	let mut v728: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v742: bool;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v674: R<1>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: u64;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v872: bool;
	let mut v764: R<2>;
	let mut v768: R<2>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v779: bool;
	let mut v893: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v802: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v911: R<1>;
	let mut v913: R<1>;
	let mut v916: R<1>;
	let mut v813: R<2>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v820: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v948: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v862: R<1>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v32 = (l64(a0)[first(&v3)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = i8bfc66b2e1f28cd0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = ic563648891ea4e97(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v12 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v147 = and_r(v136, ceq_r(v144, splat(4294967295u32 as u32)));
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b31: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v156, a0, v144);
										v164 = v161;
										break 'b31;
									} else {
										v164 = splat(v12 as u32);
										break 'b31;
									}
								}
								'b43: {
									v165 = bsl_r(v157, splat(0u32 as u32), v164);
									v166 = lda_u64(v43, v151);
									v167 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v166, v97, v51);
									v168 = lda_u64(v45, v151);
									v170 = lda_u32(add64(v168, v64), v151);
									v173 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v174 = v173;
									v175 = and_r(v151, v174);
									v176 = any(&v175);
									if v176 {
										v178 = lda_u64(v80, v175);
										v179 = lda_u64(v80, v175);
										v180 = lda_u32(v83, v175);
										v182 = lda_u32(add64(v179, splat64(324u64 as u64)), v175);
										v189 = lda_u32(add64(v178, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v182, v180), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v175);
										v192 = bsl_r(v175, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v189.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v173);
										v195 = v192;
										break 'b43;
									} else {
										v195 = v173;
										break 'b43;
									}
								}
								'b56: {
									v196 = fla(cx.fp as u64 + 12288, 368);
									v197 = fla(cx.fp as u64 + 24064, 368);
									v198 = (l64(a0)[first(&v151)] as u64);
									v200 = eq64(a0, splat64(v198 as u64));
									v201 = bic_r(v151, v200);
									v202 = any(&v201);
									if v202 {
										i730e54bd59e466fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, a1, v51, v95);
										v205 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									} else {
										i15f513885b63d7df(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v198, a1, v51, v95);
										v209 = fla(cx.fp as u64 + 71680, 368);
										cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v151, 368);
										break 'b56;
									}
								}
								cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v151, 368);
								i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, a0, v196, v51, v167);
								v214 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v151, v196);
								(v216, v217, v218, v219, v220) = (v151, v214, v150, splat(0u32 as u32), v149);
								'l62: loop {
									'b77: {
										v221 = any(&v216);
										if v221 {
											v230 = cne_r(v217, splat(4294967295u32 as u32));
											v231 = and_r(v216, v230);
											v232 = any(&v231);
											if v232 {
												'b94: {
													v235 = and_r(v231, v155);
													v236 = any(&v235);
													if v236 {
														'b102: {
															v239 = cge_r(v217, v165);
															v240 = v239;
															v241 = bic_r(v235, v240);
															v242 = any(&v241);
															if v242 {
																v252 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v241, a0, v144, v217);
																v254 = bsl_r(v241, ceq_r(v252, R([vdupq_n_u32(0); 1])), v239);
																v257 = v254;
																break 'b102;
															} else {
																v257 = v239;
																break 'b102;
															}
														}
														v258 = bsl_r(v235, v257, v136);
														v245 = v258;
														break 'b94;
													} else {
														v245 = v136;
														break 'b94;
													}
												}
												'b113: {
													v246 = v245;
													v247 = and_r(v231, v246);
													v248 = bic_r(v231, v247);
													v249 = bic_r(v248, v218);
													v250 = any(&v249);
													if v250 {
														v260 = ibbcfcc2f29feca34(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v249, a0, a1, v51, v95, v217);
														v262 = ceq_r(v260, R([vdupq_n_u32(0); 1]));
														v263 = and_r(v249, v262);
														v264 = orr_r(v247, v263);
														v265 = bic_r(v249, v264);
														v266 = bic_r(v265, v218);
														v267 = any(&v266);
														if v267 {
															'b129: {
																v276 = cne_r(v167, splat(4294967295u32 as u32));
																v277 = v276;
																v278 = and_r(v266, v277);
																v279 = any(&v278);
																if v279 {
																	v282 = lda_u64(v43, v278);
																	v283 = i25e751caa8447ac2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v278, a0, v282, v97, v51, v167, v95, v217, v195);
																	v285 = bsl_r(v278, ceq_r(v283, R([vdupq_n_u32(0); 1])), v276);
																	v288 = v285;
																	break 'b129;
																} else {
																	v288 = v276;
																	break 'b129;
																}
															}
															v289 = v288;
															v290 = and_r(v266, v289);
															v291 = orr_r(v264, v290);
															v292 = bic_r(v266, v291);
															v293 = bic_r(v292, v218);
															v294 = any(&v293);
															if v294 {
																v296 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v293, a0, a1, v217, splat((1i64 as i32) as u32), a3, a4, v219);
																v297 = bsl_r(v293, v296, v219);
																if a2 {
																	v300 = bsl_r(v293, v296, v220);
																	v301 = orr_r(v218, v293);
																	(v270, v271, v272) = (v301, v297, v300);
																	break 'b113;
																} else {
																	(v270, v271, v272) = (v218, v297, v220);
																	break 'b113;
																}
															} else {
																(v270, v271, v272) = (v218, v219, v220);
																break 'b113;
															}
														} else {
															(v270, v271, v272) = (v218, v219, v220);
															break 'b113;
														}
													} else {
														(v270, v271, v272) = (v218, v219, v220);
														break 'b113;
													}
												}
												v273 = bic_r(v231, v270);
												v274 = any(&v273);
												if v274 {
													v304 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v273, v196);
													v305 = bsl_r(v273, v304, v217);
													(v216, v217, v218, v219, v220) = (v273, v305, v270, v271, v272);
													continue 'l62;
												} else {
													(v223, v224, v225) = (v270, v271, v272);
													break 'b77;
												}
											} else {
												(v223, v224, v225) = (v218, v219, v220);
												break 'b77;
											}
										} else {
											(v223, v224, v225) = (v218, v219, v220);
											break 'b77;
										}
									}
									v226 = bic_r(v151, v223);
									v227 = any(&v226);
									if v227 {
										'b105: {
											v309 = cne_r(v167, splat(4294967295u32 as u32));
											v310 = and_r(v226, v309);
											v311 = bic_r(v226, v309);
											v312 = any(&v310);
											if v312 {
												v315 = ic563648891ea4e97(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v310, a0, a1, v167, a2, a3, a4, v224);
												v318 = v315;
												break 'b105;
											} else {
												v318 = splat(v12 as u32);
												break 'b105;
											}
										}
										v320 = bsl_r(v226, bsl_r(v311, v224, v318), v225);
										v321 = orr_r(v223, v226);
										(v105, v106, v107) = (v321, v320, v224);
										break 'b10;
									} else {
										(v105, v106, v107) = (v223, v225, v224);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v323 = lda_u64(v43, v108);
						v324 = add64(a0, splat64(208u64 as u64));
						v325 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v323, v324, v51);
						v327 = cne_r(v325, splat(4294967295u32 as u32));
						v328 = and_r(v108, v327);
						v329 = any(&v328);
						if v329 {
							v332 = fla(cx.fp as u64 + 36864, 48);
							cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v328, 48);
							v334 = fla(cx.fp as u64 + 36872, 48);
							v335 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
							v340 = lda_u32(add64(v335, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v325)), R([vdupq_n_u32(0); 1]))), v328);
							v341 = i23b8d26362f67cda(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v328, v324, v325);
							v343 = cge_r(v340, v341);
							v344 = and_r(v328, v343);
							v345 = bsl_r(v344, splat(0u32 as u32), v106);
							v346 = orr_r(v105, v344);
							v347 = bic_r(v328, v346);
							v348 = any(&v347);
							if v348 {
								v357 = fla(cx.fp as u64 + 42496, 48);
								cpy(at((cx.fp as u64 + 42496), iota(0), 48), l64(v324), &v347, 48);
								v359 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
								v360 = fla(cx.fp as u64 + 42520, 48);
								v361 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
								v366 = lda_u32(add64(v359, mul64(cat_w(add_r(v361, v325), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v347);
								v367 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v347, a0, v366);
								(v370, v371, v372, v373, v374, v375) = (v347, v340, v346, splat(v28 as u32), v107, v345);
								'l28: loop {
									'b40: {
										v376 = any(&v370);
										if v376 {
											v386 = clt_r(v371, v341);
											v387 = and_r(v370, v386);
											v388 = any(&v387);
											if v388 {
												'b51: {
													v391 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0);
													v393 = ne64(v391, splat64(0u64 as u64));
													v394 = and_r(v387, v393);
													v395 = any(&v394);
													if v395 {
														{ let a = l64(add64(v391, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v394); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v402 = i407dc66f9060a77c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v387, a0, a1, v367, v371);
													v404 = ceq_r(v402, R([vdupq_n_u32(0); 1]));
													v405 = and_r(v387, v404);
													v406 = bic_r(v387, v405);
													v407 = bic_r(v406, v372);
													v408 = any(&v407);
													if v408 {
														v411 = lda_u64(add64(v367, splat64(600u64 as u64)), v407);
														v417 = lda_u32(add64(v367, add64(v411, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 1])))), v407);
														v418 = bsl_r(v407, v417, v373);
														v419 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v407, a0, a1, v371, v418, a3, a4, v374);
														v420 = bsl_r(v407, v419, v374);
														if a2 {
															v430 = bsl_r(v407, v419, v375);
															v431 = orr_r(v372, v407);
															(v423, v424, v425, v426) = (v431, v418, v420, v430);
															break 'b65;
														} else {
															(v423, v424, v425, v426) = (v372, v418, v420, v375);
															break 'b65;
														}
													} else {
														(v423, v424, v425, v426) = (v372, v373, v374, v375);
														break 'b65;
													}
												}
												v427 = bic_r(v387, v423);
												v428 = any(&v427);
												if v428 {
													v435 = bsl_r(v427, add_r(v371, splat(1u32 as u32)), v371);
													(v370, v371, v372, v373, v374, v375) = (v427, v435, v423, v424, v425, v426);
													continue 'l28;
												} else {
													(v378, v379, v380) = (v423, v425, v426);
													break 'b40;
												}
											} else {
												(v378, v379, v380) = (v372, v374, v375);
												break 'b40;
											}
										} else {
											(v378, v379, v380) = (v372, v374, v375);
											break 'b40;
										}
									}
									v381 = bic_r(v347, v378);
									v382 = bsl_r(v381, v379, v380);
									v383 = orr_r(v378, v381);
									(v351, v352, v353) = (v383, v382, v379);
									break 'b25;
								}
							} else {
								(v351, v352, v353) = (v346, v345, v107);
								break 'b25;
							}
						} else {
							(v351, v352, v353) = (v105, v106, v107);
							break 'b25;
						}
					}
					v354 = bic_r(v108, v351);
					v355 = any(&v354);
					if v355 {
						v438 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), l64(v324), &v354, 48);
						v440 = fla(cx.fp as u64 + 36896, 48);
						v441 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
						v442 = cle_r(v441, splat(1u32 as u32));
						v443 = v442;
						v444 = bic_r(v354, v443);
						v445 = fla(cx.fp as u64 + 36900, 48);
						v446 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
						v450 = ceq_r(orr_r(v442, ceq_r(v446, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v451 = and_r(v354, v450);
						v452 = bsl_r(v451, splat(0u32 as u32), v352);
						v453 = orr_r(v351, v451);
						v454 = bic_r(v354, v453);
						v455 = any(&v454);
						if v455 {
							'b48: {
								v458 = lda_u64(v43, v454);
								v459 = mul_r(splat(8u32 as u32), v51);
								v465 = lda_u32(add64(v458, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v454);
								v466 = lda_u64(v43, v454);
								v472 = lda_u32(add64(v466, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v459, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v454);
								v473 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v465);
								v474 = lda_u64(v45, v454);
								v476 = lda_u32(add64(v474, v64), v454);
								v480 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v476.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v481 = bic_r(v454, v480);
								v483 = bsl_r(v481, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v484 = i2e331c4a6fb47f86(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0);
								v485 = v483;
								v486 = i70e0705646897fe5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v485, v484);
								v487 = sub_r(R([vdupq_n_u32(0); 1]), v485);
								v488 = i70e0705646897fe5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v324, v487, v484);
								v490 = ceq_r(v472, splat(4294967295u32 as u32));
								v491 = and_r(v454, v490);
								v492 = any(&v491);
								if v492 {
									v495 = ceq_r(v465, splat(4294967295u32 as u32));
									v498 = orr_r(v495, ceq_r(v488, R([vdupq_n_u32(0); 1])));
									v499 = and_r(v491, v498);
									v500 = bsl_r(v499, splat(0u32 as u32), v452);
									v501 = orr_r(v453, v499);
									v502 = bic_r(v491, v501);
									v503 = any(&v502);
									if v503 {
										'b59: {
											v512 = fla(cx.fp as u64 + 12544, 368);
											v513 = fla(cx.fp as u64 + 24320, 368);
											v514 = (l64(a0)[first(&v502)] as u64);
											v516 = eq64(a0, splat64(v514 as u64));
											v517 = bic_r(v502, v516);
											v518 = any(&v517);
											if v518 {
												i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, a0, v465);
												v522 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											} else {
												i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v514, v465);
												v526 = fla(cx.fp as u64 + 54784, 368);
												cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v502, 368);
												break 'b59;
											}
										}
										cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v502, 368);
										v530 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v502, v512);
										(v532, v533, v534, v535, v536) = (v502, v530, v501, v353, v500);
										'l66: loop {
											'b80: {
												v537 = any(&v532);
												if v537 {
													v547 = cne_r(v533, splat(4294967295u32 as u32));
													v548 = and_r(v532, v547);
													v549 = any(&v548);
													if v549 {
														'b97: {
															v552 = ibbcfcc2f29feca34(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v548, a0, a1, v51, v465, v533);
															v553 = ceq_r(v552, R([vdupq_n_u32(0); 1]));
															v554 = v553;
															v555 = bic_r(v548, v554);
															v556 = any(&v555);
															if v556 {
																v559 = i8c5d68c2ab51baff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v555, a0, a1, v51, v533, (-1i64 as i32));
																v561 = bsl_r(v555, ceq_r(v559, R([vdupq_n_u32(0); 1])), v553);
																v564 = v561;
																break 'b97;
															} else {
																v564 = v553;
																break 'b97;
															}
														}
														'b116: {
															v565 = v564;
															v566 = and_r(v548, v565);
															v567 = bic_r(v548, v566);
															v568 = bic_r(v567, v534);
															v569 = any(&v568);
															if v569 {
																v571 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v533, v487, a3, a4, v535);
																v572 = bsl_r(v568, v571, v535);
																if a2 {
																	v581 = bsl_r(v568, v571, v536);
																	v582 = orr_r(v534, v568);
																	(v575, v576, v577) = (v582, v572, v581);
																	break 'b116;
																} else {
																	(v575, v576, v577) = (v534, v572, v536);
																	break 'b116;
																}
															} else {
																(v575, v576, v577) = (v534, v535, v536);
																break 'b116;
															}
														}
														v578 = bic_r(v548, v575);
														v579 = any(&v578);
														if v579 {
															v585 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, v512);
															v586 = bsl_r(v578, v585, v533);
															(v532, v533, v534, v535, v536) = (v578, v586, v575, v576, v577);
															continue 'l66;
														} else {
															(v539, v540, v541) = (v575, v576, v577);
															break 'b80;
														}
													} else {
														(v539, v540, v541) = (v534, v535, v536);
														break 'b80;
													}
												} else {
													(v539, v540, v541) = (v534, v535, v536);
													break 'b80;
												}
											}
											v542 = bic_r(v502, v539);
											v543 = bsl_r(v542, v540, v541);
											v544 = orr_r(v539, v542);
											(v506, v507, v508) = (v544, v540, v543);
											break 'b48;
										}
									} else {
										(v506, v507, v508) = (v501, v353, v500);
										break 'b48;
									}
								} else {
									(v506, v507, v508) = (v453, v353, v452);
									break 'b48;
								}
							}
							v509 = bic_r(v454, v506);
							v510 = any(&v509);
							if v510 {
								'b67: {
									v589 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, a0);
									v590 = v486;
									v591 = and_r(v509, v590);
									v592 = bic_r(v509, v590);
									v593 = any(&v591);
									if v593 {
										v596 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v591, a0, v472);
										v599 = v596;
										break 'b67;
									} else {
										v599 = splat(v12 as u32);
										break 'b67;
									}
								}
								v600 = bsl_r(v592, v473, v599);
								(v602, v603, v604, v605, v606) = (v509, v473, v506, v507, v508);
								'l74: loop {
									'b91: {
										v607 = any(&v602);
										if v607 {
											v616 = clt_r(v603, v600);
											v617 = and_r(v602, v616);
											v618 = any(&v617);
											if v618 {
												'b108: {
													v622 = ne64(v589, splat64(0u64 as u64));
													v623 = and_r(v617, v622);
													v624 = any(&v623);
													if v624 {
														{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v623); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v631 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v617, a0, v472, v603);
													v632 = ceq_r(v631, R([vdupq_n_u32(0); 1]));
													v633 = v632;
													v634 = bic_r(v617, v633);
													v635 = any(&v634);
													if v635 {
														v637 = ibbcfcc2f29feca34(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v634, a0, a1, v51, v472, v603);
														v639 = bsl_r(v634, ceq_r(v637, R([vdupq_n_u32(0); 1])), v632);
														v642 = v639;
														break 'b126;
													} else {
														v642 = v632;
														break 'b126;
													}
												}
												'b137: {
													v643 = v642;
													v644 = bic_r(v617, v643);
													v645 = any(&v644);
													if v645 {
														v647 = i8c5d68c2ab51baff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v644, a0, a1, v51, v603, (1i64 as i32));
														v649 = bsl_r(v644, ceq_r(v647, R([vdupq_n_u32(0); 1])), v642);
														v652 = v649;
														break 'b137;
													} else {
														v652 = v642;
														break 'b137;
													}
												}
												'b151: {
													v653 = v652;
													v654 = and_r(v617, v653);
													v655 = bic_r(v617, v654);
													v656 = bic_r(v655, v604);
													v657 = any(&v656);
													if v657 {
														v659 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v656, a0, a1, v603, v485, a3, a4, v605);
														v660 = bsl_r(v656, v659, v605);
														if a2 {
															v669 = bsl_r(v656, v659, v606);
															v670 = orr_r(v604, v656);
															(v663, v664, v665) = (v670, v660, v669);
															break 'b151;
														} else {
															(v663, v664, v665) = (v604, v660, v606);
															break 'b151;
														}
													} else {
														(v663, v664, v665) = (v604, v605, v606);
														break 'b151;
													}
												}
												v666 = bic_r(v617, v663);
												v667 = any(&v666);
												if v667 {
													v674 = bsl_r(v666, add_r(v603, splat(1u32 as u32)), v603);
													(v602, v603, v604, v605, v606) = (v666, v674, v663, v664, v665);
													continue 'l74;
												} else {
													(v609, v610, v611) = (v663, v664, v665);
													break 'b91;
												}
											} else {
												(v609, v610, v611) = (v604, v605, v606);
												break 'b91;
											}
										} else {
											(v609, v610, v611) = (v604, v605, v606);
											break 'b91;
										}
									}
									v612 = bic_r(v509, v609);
									v613 = any(&v612);
									if v613 {
										v677 = ceq_r(v465, splat(4294967295u32 as u32));
										v680 = orr_r(v677, ceq_r(v488, R([vdupq_n_u32(0); 1])));
										v681 = and_r(v612, v680);
										v682 = bsl_r(v681, v610, v611);
										v683 = orr_r(v609, v681);
										v684 = bic_r(v612, v683);
										v685 = any(&v684);
										if v685 {
											(v690, v691) = (v684, v472);
											'l119: loop {
												'b134: {
													v692 = any(&v690);
													if v692 {
														v699 = cne_r(v691, splat(4294967295u32 as u32));
														v702 = and_r(v699, cne_r(v691, v465));
														v703 = and_r(v690, v702);
														v704 = any(&v703);
														if v704 {
															'b146: {
																v707 = fla(cx.fp as u64 + 13056, 80);
																v708 = (l64(a0)[first(&v703)] as u64);
																v710 = eq64(a0, splat64(v708 as u64));
																v711 = bic_r(v703, v710);
																v712 = any(&v711);
																if v712 {
																	i410364107f662e32(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, a0, v691);
																	v716 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																} else {
																	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, v708, v691);
																	v720 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v703, 80);
																	break 'b146;
																}
															}
															v724 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v725 = bsl_r(v703, v724, v691);
															v726 = bic_r(v703, v683);
															(v690, v691) = (v726, v725);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v695 = ceq_r(v691, v465);
													v696 = and_r(v684, v695);
													v697 = any(&v696);
													if v697 {
														v728 = bsl_r(v696, v472, v691);
														(v737, v738, v739, v740, v741) = (v696, v728, v683, v610, v682);
														'l147: loop {
															'b160: {
																v742 = any(&v737);
																if v742 {
																	v749 = cne_r(v738, v465);
																	v750 = and_r(v737, v749);
																	v751 = any(&v750);
																	if v751 {
																		'b166: {
																			v754 = fla(cx.fp as u64 + 13056, 80);
																			v755 = fla(cx.fp as u64 + 15616, 80);
																			v756 = (l64(a0)[first(&v750)] as u64);
																			v758 = eq64(a0, splat64(v756 as u64));
																			v759 = bic_r(v750, v758);
																			v760 = any(&v759);
																			if v760 {
																				i410364107f662e32(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, a0, v738);
																				v764 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			} else {
																				i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v756, v738);
																				v768 = fla(cx.fp as u64 + 45568, 80);
																				cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v750, 80);
																				break 'b166;
																			}
																		}
																		cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v750, 80);
																		v772 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v750, v754);
																		(v774, v775, v776, v777, v778) = (v750, splat(0u32 as u32), v739, v740, v741);
																		'l170: loop {
																			'b178: {
																				v779 = any(&v774);
																				if v779 {
																					v790 = clt_r(v775, v772);
																					v791 = and_r(v774, v790);
																					v792 = any(&v791);
																					if v792 {
																						'b184: {
																							v796 = ne64(v589, splat64(0u64 as u64));
																							v797 = and_r(v791, v796);
																							v798 = any(&v797);
																							if v798 {
																								{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v797); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v805 = i5ca103bc46c13b46(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v754, v775);
																							v806 = ceq_r(v805, splat(4294967295u32 as u32));
																							v808 = orr_r(v806, cge_r(v805, v473));
																							v809 = v808;
																							v810 = bic_r(v791, v809);
																							v811 = any(&v810);
																							if v811 {
																								v813 = fla(cx.fp as u64 + 13108, 80);
																								v814 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																								v815 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v810, a0, v814, v805);
																								v817 = bsl_r(v810, ceq_r(v815, R([vdupq_n_u32(0); 1])), v808);
																								v820 = v817;
																								break 'b190;
																							} else {
																								v820 = v808;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v821 = v820;
																							v822 = bic_r(v791, v821);
																							v823 = any(&v822);
																							if v823 {
																								v825 = ibbcfcc2f29feca34(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v822, a0, a1, v51, v465, v805);
																								v827 = bsl_r(v822, ceq_r(v825, R([vdupq_n_u32(0); 1])), v820);
																								v830 = v827;
																								break 'b196;
																							} else {
																								v830 = v820;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v831 = v830;
																							v832 = bic_r(v791, v831);
																							v833 = any(&v832);
																							if v833 {
																								v835 = i8c5d68c2ab51baff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v832, a0, a1, v51, v805, (-1i64 as i32));
																								v837 = bsl_r(v832, ceq_r(v835, R([vdupq_n_u32(0); 1])), v830);
																								v840 = v837;
																								break 'b204;
																							} else {
																								v840 = v830;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v841 = v840;
																							v842 = and_r(v791, v841);
																							v843 = bic_r(v791, v842);
																							v844 = bic_r(v843, v776);
																							v845 = any(&v844);
																							if v845 {
																								v847 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v844, a0, a1, v805, v487, a3, a4, v777);
																								v848 = bsl_r(v844, v847, v777);
																								if a2 {
																									v857 = bsl_r(v844, v847, v778);
																									v858 = orr_r(v776, v844);
																									(v851, v852, v853) = (v858, v848, v857);
																									break 'b211;
																								} else {
																									(v851, v852, v853) = (v776, v848, v778);
																									break 'b211;
																								}
																							} else {
																								(v851, v852, v853) = (v776, v777, v778);
																								break 'b211;
																							}
																						}
																						v854 = bic_r(v791, v851);
																						v855 = any(&v854);
																						if v855 {
																							v862 = bsl_r(v854, add_r(v775, splat(1u32 as u32)), v775);
																							(v774, v775, v776, v777, v778) = (v854, v862, v851, v852, v853);
																							continue 'l170;
																						} else {
																							(v781, v782, v783) = (v851, v852, v853);
																							break 'b178;
																						}
																					} else {
																						(v781, v782, v783) = (v776, v777, v778);
																						break 'b178;
																					}
																				} else {
																					(v781, v782, v783) = (v776, v777, v778);
																					break 'b178;
																				}
																			}
																			v784 = bic_r(v750, v781);
																			v785 = fla(cx.fp as u64 + 13108, 80);
																			v786 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																			v787 = bsl_r(v784, v786, v738);
																			(v737, v738, v739, v740, v741) = (v784, v787, v781, v782, v783);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v744 = bic_r(v696, v739);
															v745 = bsl_r(v744, v740, v741);
															v746 = orr_r(v739, v744);
															(v731, v732, v733) = (v746, v740, v745);
															break 'b148;
														}
													} else {
														(v731, v732, v733) = (v683, v610, v682);
														break 'b148;
													}
												}
												v734 = bic_r(v684, v731);
												v735 = any(&v734);
												if v735 {
													(v867, v868, v869, v870, v871) = (v734, splat(0u32 as u32), v731, v732, v733);
													'l161: loop {
														'b169: {
															v872 = any(&v867);
															if v872 {
																v881 = clt_r(v868, v473);
																v882 = and_r(v867, v881);
																v883 = any(&v882);
																if v883 {
																	'b175: {
																		v887 = ne64(v589, splat64(0u64 as u64));
																		v888 = and_r(v882, v887);
																		v889 = any(&v888);
																		if v889 {
																			{ let a = l64(add64(v589, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v888); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v896 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v882, a0, v465, v868);
																		v897 = ceq_r(v896, R([vdupq_n_u32(0); 1]));
																		v898 = v897;
																		v899 = bic_r(v882, v898);
																		v900 = any(&v899);
																		if v900 {
																			v902 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v899, a0, v472, v868);
																			v903 = bsl_r(v899, v902, v897);
																			v906 = v903;
																			break 'b183;
																		} else {
																			v906 = v897;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v907 = v906;
																		v908 = bic_r(v882, v907);
																		v909 = any(&v908);
																		if v909 {
																			v911 = ibbcfcc2f29feca34(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v908, a0, a1, v51, v465, v868);
																			v913 = bsl_r(v908, ceq_r(v911, R([vdupq_n_u32(0); 1])), v906);
																			v916 = v913;
																			break 'b189;
																		} else {
																			v916 = v906;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v917 = v916;
																		v918 = bic_r(v882, v917);
																		v919 = any(&v918);
																		if v919 {
																			v921 = i8c5d68c2ab51baff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v918, a0, a1, v51, v868, (-1i64 as i32));
																			v923 = bsl_r(v918, ceq_r(v921, R([vdupq_n_u32(0); 1])), v916);
																			v926 = v923;
																			break 'b195;
																		} else {
																			v926 = v916;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v927 = v926;
																		v928 = and_r(v882, v927);
																		v929 = bic_r(v882, v928);
																		v930 = bic_r(v929, v869);
																		v931 = any(&v930);
																		if v931 {
																			v933 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v930, a0, a1, v868, v487, a3, a4, v870);
																			v934 = bsl_r(v930, v933, v870);
																			if a2 {
																				v943 = bsl_r(v930, v933, v871);
																				v944 = orr_r(v869, v930);
																				(v937, v938, v939) = (v944, v934, v943);
																				break 'b203;
																			} else {
																				(v937, v938, v939) = (v869, v934, v871);
																				break 'b203;
																			}
																		} else {
																			(v937, v938, v939) = (v869, v870, v871);
																			break 'b203;
																		}
																	}
																	v940 = bic_r(v882, v937);
																	v941 = any(&v940);
																	if v941 {
																		v948 = bsl_r(v940, add_r(v868, splat(1u32 as u32)), v868);
																		(v867, v868, v869, v870, v871) = (v940, v948, v937, v938, v939);
																		continue 'l161;
																	} else {
																		(v874, v875, v876) = (v937, v938, v939);
																		break 'b169;
																	}
																} else {
																	(v874, v875, v876) = (v869, v870, v871);
																	break 'b169;
																}
															} else {
																(v874, v875, v876) = (v869, v870, v871);
																break 'b169;
															}
														}
														v877 = bic_r(v734, v874);
														v878 = bsl_r(v877, v875, v876);
														v60 = v878;
														break 'b5;
													}
												} else {
													v60 = v733;
													break 'b5;
												}
											}
										} else {
											v60 = v682;
											break 'b5;
										}
									} else {
										v60 = v611;
										break 'b5;
									}
								}
							} else {
								v60 = v508;
								break 'b5;
							}
						} else {
							v60 = v452;
							break 'b5;
						}
					} else {
						v60 = v352;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = idd1406391c881159(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib793088cb63d3360(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<1>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v228: u32;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v243: R<2>;
	let mut v285: R<1>;
	let mut v286: u32;
	let mut v287: R<1>;
	let mut v426: u32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v450: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v272: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v458: R<2>;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v461: R<2>;
	let mut v503: R<1>;
	let mut v504: u32;
	let mut v505: R<1>;
	let mut v644: R<2>;
	let mut v645: u64;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v655: R<2>;
	let mut v656: u64;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: u32;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v670: R<2>;
	let mut v671: u64;
	let mut v674: R<2>;
	let mut v675: u64;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: bool;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v412: R<1>;
	let mut v481: R<1>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: u32;
	let mut v490: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v688: R<2>;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v696: R<1>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v501: bool;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v630: R<1>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v708: u32;
	let mut v710: bool;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v393: u32;
	let mut v368: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<2>;
	let mut v381: u32;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: u32;
	let mut v638: u32;
	let mut v639: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v715: R<2>;
	let mut v716: u64;
	let mut v718: R<1>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v384: u32;
	let mut v385: u32;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v567: u32;
	let mut v721: R<2>;
	let mut v723: u32;
	let mut v724: u64;
	let mut v726: R<2>;
	let mut v727: u64;
	let mut v729: u32;
	let mut v730: R<2>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: u64;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v388: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v611: u32;
	let mut v586: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v595: R<2>;
	let mut v599: u32;
	let mut v743: R<2>;
	let mut v747: R<2>;
	let mut v404: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v602: u32;
	let mut v603: u32;
	let mut v752: u64;
	let mut v753: u32;
	let mut v754: bool;
	let mut v606: u64;
	let mut v607: u32;
	let mut v609: u32;
	let mut v762: R<1>;
	let mut v758: u32;
	let mut v760: R<1>;
	let mut v622: u32;
	let mut v764: i32;
	let mut v768: R<2>;
	let mut v769: bool;
	let mut v776: R<2>;
	let mut v780: R<2>;
	let mut v772: u32;
	let mut v773: bool;
	let mut v791: R<1>;
	let mut v787: u32;
	let mut v789: R<1>;
	let mut v793: i32;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v802: R<2>;
	let mut v806: R<2>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v53 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v93 = (cx.fp as u64 + 102400);
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v13, v11, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v13, v11, v96);
			v104 = v9.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v10.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v12.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v40.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words1(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words1(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v90, v104, v107, true);
				v165 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v7, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v7, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64 + 29396).wrapping_add(first(&v7) as u64 * 216)) as *const u32).read_unaligned();
				v175 = fla(cx.fp as u64 + 45056, 64);
				v177 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v178 = bic_r(v7, v177);
				v179 = any(&v178);
				if v179 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, splat64(v171 as u64), splat(v174 as u32));
					v182 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v171, v174);
					v186 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v7, 64);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v90, v190);
				v192 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
				v194 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v195 = (((cx.fp as u64 + 85504).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v196 = fla(cx.fp as u64 + 85532, 64);
				v197 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v198 = (((cx.fp as u64 + 85532).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v199 = fla(cx.fp as u64 + 85516, 64);
				v200 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v201 = (((cx.fp as u64 + 85516).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v201)) {
					(v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l31: loop {
						'b49: {
							v211 = add_r(splat(v204 as u32), v88);
							v213 = clt_r(v211, splat(v201 as u32));
							v214 = bic_r(v7, v213);
							v216 = add_r(splat(v198 as u32), mul_r(splat(4u32 as u32), v211));
							v218 = add64(splat64(v195 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
							v219 = ld_u32(base_on(&v213, 0u64.wrapping_add((v195 as u64))), ix_on(v213, v216), 1);
							v221 = bsl_r(v214, splat(0u32 as u32), bsl_r(v213, v219, v205));
							v222 = fla(cx.fp as u64 + 92160, 8);
							v223 = and_r(v88, splat(15));
							v224 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
							v225 = v89.checked_div(16u32).unwrap_or(0);
							if ((v225 <= 1u32)) {
								v240 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
								(v245, v246, v247) = (v221, 1u32, v206);
								'l37: loop {
									v248 = { let v = words1(v245); let l = words1(splat(v246 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v249 = iota(cx.lid0 % 32);
									v251 = cge_r(v249, splat(v246 as u32));
									v252 = bic_r(v7, v251);
									v254 = bsl_r(v252, v245, bsl_r(v251, v248, v247));
									v256 = cge_r(v223, splat(v246 as u32));
									v258 = bsl_r(v256, add_r(v245, v254), v245);
									v259 = v246.wrapping_shl(1u32 as u32);
									if ((v259 < 16u32)) {
										(v245, v246, v247) = (v258, v259, v254);
										continue 'l37;
									} else {
										v263 = { let v = words1(v258); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v263; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
										v265 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v258, v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v268 = fla(cx.fp as u64 + 94980, 8);
										v269 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
										v270 = (((cx.fp as u64 + 95232).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v270 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v272 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										(v275, v276, v277, v278) = (v254, v207, v208, v209);
										break 'b49;
									}
								}
							} else {
								v243 = fla(cx.fp as u64 + 95232, 4);
								(v285, v286, v287) = (v221, 1u32, v207);
								'l38: loop {
									v288 = { let v = words1(v285); let l = words1(splat(v286 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v289 = iota(cx.lid0 % 32);
									v291 = cge_r(v289, splat(v286 as u32));
									v292 = bic_r(v7, v291);
									v294 = bsl_r(v292, v285, bsl_r(v291, v288, v287));
									v296 = cge_r(v223, splat(v286 as u32));
									v298 = bsl_r(v296, add_r(v285, v294), v285);
									v299 = v286.wrapping_shl(1u32 as u32);
									if ((v299 < 16u32)) {
										(v285, v286, v287) = (v298, v299, v294);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v298; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
											v305 = ceq_r(v223, splat(15u32 as u32));
											v306 = any(&v305);
											if v306 {
												v310 = add64(splat64(v40 as u64), mul64(cat_w(v224, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v311 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(v224); stj_u32(v305, v311, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v225 <= 16u32)) {
												v319 = clt_r(v223, splat(v225 as u32));
												v320 = bic_r(v7, v319);
												v324 = ld_u32(base_on(&v319, 0u64.wrapping_add((v40 as u64))), ix_on(v319, v223), 4);
												v326 = bsl_r(v320, splat(0u32 as u32), bsl_r(v319, v324, v208));
												(v336, v337, v338) = (v326, 1u32, v209);
												'l73: loop {
													v339 = { let v = words1(v336); let l = words1(splat(v337 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v341 = cge_r(v289, splat(v337 as u32));
													v342 = bic_r(v7, v341);
													v344 = bsl_r(v342, v336, bsl_r(v341, v339, v338));
													v346 = cge_r(v223, splat(v337 as u32));
													v348 = bsl_r(v346, add_r(v336, v344), v336);
													v349 = v337.wrapping_shl(1u32 as u32);
													if ((v349 < 16u32)) {
														(v336, v337, v338) = (v348, v349, v344);
														continue 'l73;
													} else {
														v353 = fla(cx.fp as u64 + 94976, 8);
														v354 = sub_r(v348, v326);
														v356 = { let v = words1(v354); let l = words1(and_r(v224, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v356, v357), v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v361 = fla(cx.fp as u64 + 94980, 8);
														v362 = { let v = words1(v348); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v362, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v329, v330) = (v326, v344);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v119 {
														'b94: {
															if v119 {
																if ((0u32 < v225)) {
																	(v384, v385) = (0u32, 0u32);
																	'l102: loop {
																		v388 = v40.wrapping_add((((v384 as u64)).wrapping_mul(4u64)));
																		v389 = (((v388 as u64)) as *const u32).read_unaligned();
																		(((v388 as u64)) as *mut u32).write_unaligned(v385);
																		v391 = v385.wrapping_add(v389);
																		if v119 {
																			v404 = v384.wrapping_add(1u32);
																			if v119 {
																				if ((v404 < v225)) {
																					(v384, v385) = (v404, v391);
																					continue 'l102;
																				} else {
																					v393 = v391;
																					break 'b94;
																				}
																			} else {
																				v393 = v391;
																				break 'b94;
																			}
																		} else {
																			v393 = v391;
																			break 'b94;
																		}
																	}
																} else {
																	v393 = 0u32;
																	break 'b94;
																}
															} else {
																v393 = 0u32;
																break 'b94;
															}
														}
														(((v40.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v393);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v368 = fla(cx.fp as u64 + 94976, 8);
												v372 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v224, 4);
												v373 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v372, v373), v221), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v377 = fla(cx.fp as u64 + 94980, 8);
												v381 = (((v40.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v381 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v329, v330) = (v208, v209);
												break 'b91;
											}
										}
										v332 = fla(cx.fp as u64 + 94976, 8);
										v333 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										(v275, v276, v277, v278) = (v206, v294, v329, v330);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v279 = fla(cx.fp as u64 + 96256, 8);
							v280 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v7, 8);
							v283 = any(&v213);
							if v283 {
								v412 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v216); stj_u32(v213, add_r(splat(v210 as u32), v412), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v417 = fla(cx.fp as u64 + 92164, 8);
						v418 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v419 = (((cx.fp as u64 + 92164).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v420 = v210.wrapping_add(v419);
						v421 = v204.wrapping_add(v89);
						if ((v421 < v201)) {
							(v204, v205, v206, v207, v208, v209, v210) = (v421, v221, v275, v276, v277, v278, v420);
							continue 'l31;
						} else {
							v228 = v420;
							break 'b32;
						}
					}
				} else {
					v228 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v229 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v230 = (((cx.fp as u64 + 85504).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v231 = fla(cx.fp as u64 + 85536, 64);
				v232 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 85536).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v234 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v235 = (((cx.fp as u64 + 85516).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v235)) {
					(v426, v427, v428, v429, v430, v431, v432) = (0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), 0u32);
					'l39: loop {
						'b67: {
							v433 = add_r(splat(v426 as u32), v88);
							v435 = clt_r(v433, splat(v235 as u32));
							v436 = bic_r(v7, v435);
							v438 = add_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v433));
							v440 = add64(splat64(v230 as u64), cat_w(v438, R([vdupq_n_u32(0); 1])));
							v441 = ld_u32(base_on(&v435, 0u64.wrapping_add((v230 as u64))), ix_on(v435, v438), 1);
							v443 = bsl_r(v436, splat(0u32 as u32), bsl_r(v435, v441, v427));
							v444 = fla(cx.fp as u64 + 92160, 8);
							v445 = and_r(v88, splat(15));
							v446 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
							v447 = v89.checked_div(16u32).unwrap_or(0);
							if ((v447 <= 1u32)) {
								v458 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
								(v463, v464, v465) = (v443, 1u32, v428);
								'l52: loop {
									v466 = { let v = words1(v463); let l = words1(splat(v464 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v467 = iota(cx.lid0 % 32);
									v469 = cge_r(v467, splat(v464 as u32));
									v470 = bic_r(v7, v469);
									v472 = bsl_r(v470, v463, bsl_r(v469, v466, v465));
									v474 = cge_r(v445, splat(v464 as u32));
									v476 = bsl_r(v474, add_r(v463, v472), v463);
									v477 = v464.wrapping_shl(1u32 as u32);
									if ((v477 < 16u32)) {
										(v463, v464, v465) = (v476, v477, v472);
										continue 'l52;
									} else {
										v481 = { let v = words1(v476); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v481; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
										v483 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v476, v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v486 = fla(cx.fp as u64 + 94980, 8);
										v487 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
										v488 = (((cx.fp as u64 + 95232).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v488 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v490 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										(v493, v494, v495, v496) = (v472, v429, v430, v431);
										break 'b67;
									}
								}
							} else {
								v461 = fla(cx.fp as u64 + 95232, 4);
								(v503, v504, v505) = (v443, 1u32, v429);
								'l53: loop {
									v506 = { let v = words1(v503); let l = words1(splat(v504 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v507 = iota(cx.lid0 % 32);
									v509 = cge_r(v507, splat(v504 as u32));
									v510 = bic_r(v7, v509);
									v512 = bsl_r(v510, v503, bsl_r(v509, v506, v505));
									v514 = cge_r(v445, splat(v504 as u32));
									v516 = bsl_r(v514, add_r(v503, v512), v503);
									v517 = v504.wrapping_shl(1u32 as u32);
									if ((v517 < 16u32)) {
										(v503, v504, v505) = (v516, v517, v512);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v516; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
											v523 = ceq_r(v445, splat(15u32 as u32));
											v524 = any(&v523);
											if v524 {
												v528 = add64(splat64(v40 as u64), mul64(cat_w(v446, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(v446); stj_u32(v523, v529, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v447 <= 16u32)) {
												v537 = clt_r(v445, splat(v447 as u32));
												v538 = bic_r(v7, v537);
												v542 = ld_u32(base_on(&v537, 0u64.wrapping_add((v40 as u64))), ix_on(v537, v445), 4);
												v544 = bsl_r(v538, splat(0u32 as u32), bsl_r(v537, v542, v430));
												(v554, v555, v556) = (v544, 1u32, v431);
												'l97: loop {
													v557 = { let v = words1(v554); let l = words1(splat(v555 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v559 = cge_r(v507, splat(v555 as u32));
													v560 = bic_r(v7, v559);
													v562 = bsl_r(v560, v554, bsl_r(v559, v557, v556));
													v564 = cge_r(v445, splat(v555 as u32));
													v566 = bsl_r(v564, add_r(v554, v562), v554);
													v567 = v555.wrapping_shl(1u32 as u32);
													if ((v567 < 16u32)) {
														(v554, v555, v556) = (v566, v567, v562);
														continue 'l97;
													} else {
														v571 = fla(cx.fp as u64 + 94976, 8);
														v572 = sub_r(v566, v544);
														v574 = { let v = words1(v572); let l = words1(and_r(v446, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v575 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v574, v575), v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v579 = fla(cx.fp as u64 + 94980, 8);
														v580 = { let v = words1(v566); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v580, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v547, v548) = (v544, v562);
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v119 {
														'b115: {
															if v119 {
																if ((0u32 < v447)) {
																	(v602, v603) = (0u32, 0u32);
																	'l119: loop {
																		v606 = v40.wrapping_add((((v602 as u64)).wrapping_mul(4u64)));
																		v607 = (((v606 as u64)) as *const u32).read_unaligned();
																		(((v606 as u64)) as *mut u32).write_unaligned(v603);
																		v609 = v603.wrapping_add(v607);
																		if v119 {
																			v622 = v602.wrapping_add(1u32);
																			if v119 {
																				if ((v622 < v447)) {
																					(v602, v603) = (v622, v609);
																					continue 'l119;
																				} else {
																					v611 = v609;
																					break 'b115;
																				}
																			} else {
																				v611 = v609;
																				break 'b115;
																			}
																		} else {
																			v611 = v609;
																			break 'b115;
																		}
																	}
																} else {
																	v611 = 0u32;
																	break 'b115;
																}
															} else {
																v611 = 0u32;
																break 'b115;
															}
														}
														(((v40.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v611);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v586 = fla(cx.fp as u64 + 94976, 8);
												v590 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v446, 4);
												v591 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v590, v591), v443), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v595 = fla(cx.fp as u64 + 94980, 8);
												v599 = (((v40.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v599 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v547, v548) = (v430, v431);
												break 'b112;
											}
										}
										v550 = fla(cx.fp as u64 + 94976, 8);
										v551 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										(v493, v494, v495, v496) = (v428, v512, v547, v548);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v497 = fla(cx.fp as u64 + 96256, 8);
							v498 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v7, 8);
							v501 = any(&v435);
							if v501 {
								v630 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v438); stj_u32(v435, add_r(splat(v432 as u32), v630), |j| ((0u64.wrapping_add((v230 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v635 = fla(cx.fp as u64 + 92164, 8);
						v636 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v637 = (((cx.fp as u64 + 92164).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v638 = v432.wrapping_add(v637);
						v639 = v426.wrapping_add(v89);
						if ((v639 < v235)) {
							(v426, v427, v428, v429, v430, v431, v432) = (v639, v443, v493, v494, v495, v496, v638);
							continue 'l39;
						} else {
							v450 = v638;
							break 'b40;
						}
					}
				} else {
					v450 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v451 = cne_r(v88, splat(0u32 as u32));
				v452 = v451;
				v453 = bic_r(v7, v452);
				v454 = any(&v453);
				if v454 {
					v644 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 85532).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v648 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v649 = (((cx.fp as u64 + 85516).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v645.wrapping_add(((v647.wrapping_add(4u32.wrapping_mul(v649)) as u64))) as u64)) as *mut u32).write_unaligned(v228);
					v655 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 85536).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v659 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v660 = (((cx.fp as u64 + 85516).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v656.wrapping_add(((v658.wrapping_add(4u32.wrapping_mul(v660)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					v666 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v667 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v667.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v228);
					v670 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v671 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v671.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v450);
					v674 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v675 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v676 = fla(cx.fp as u64 + 85552, 64);
					v677 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v678 = (((cx.fp as u64 + 85552).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v675.wrapping_add(((v678.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v454 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v453, 64);
					v688 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v689 = (((cx.fp as u64 + 85504).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v691 = (((v689.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v693 = bsl_r(v453, splat(if ((v691 != 0u32)) { u32::MAX } else { 0 }), v451);
					v696 = v693;
					break 'b70;
				} else {
					v696 = v451;
					break 'b70;
				}
			}
			v697 = v696;
			v698 = bic_r(v7, v697);
			v699 = any(&v698);
			if v699 {
				v701 = fla(cx.fp as u64 + 29376, 216);
				v702 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v703 = (((cx.fp as u64 + 29376).wrapping_add(first(&v698) as u64 * 216)) as *const u64).read_unaligned();
				v705 = (((v104.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v706 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v90, v705);
				v708 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v710 = ic6d9a28c513a584a(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v703, v706, v708, v191.wrapping_add(432u64));
				if ((!v710)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v698, 64);
					v715 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v716 = (((cx.fp as u64 + 85504).wrapping_add(first(&v698) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v716.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v698); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return;
				} else {
					if v699 {
						'b116: {
							v721 = fla(cx.fp as u64 + 47360, 104);
							v723 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v724 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v90, v723);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v698, 64);
							v726 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v727 = (((cx.fp as u64 + 85504).wrapping_add(first(&v698) as u64 * 64)) as *const u64).read_unaligned();
							v729 = (((v727.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v730 = fla(cx.fp as u64 + 50688, 104);
							v732 = splat(if ((v724 == v724)) { u32::MAX } else { 0 });
							v733 = bic_r(v698, v732);
							v734 = (l64(v162)[first(&v698)] as u64);
							v736 = eq64(v162, splat64(v734 as u64));
							v737 = bic_r(v698, v736);
							v738 = orr_r(v733, v737);
							v739 = any(&v738);
							if v739 {
								i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, splat64(v724 as u64), v162, splat(v729 as u32));
								v743 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v698, 104);
								break 'b116;
							} else {
								i671403a400fb4e6e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v724, v734, v729);
								v747 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v698, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v698, 104);
							i87aea5e41f4732d4(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, v168, v191, v721, 3u32, v115);
							v752 = v115.wrapping_add(360u64);
							v753 = (((v752 as u64)) as *const u32).read_unaligned();
							v754 = (v753 != 0u32);
							if v754 {
								v762 = splat(if v754 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v758 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v760 = bsl_r(v698, splat(if ((v758 != 0u32)) { u32::MAX } else { 0 }), splat(if v754 { u32::MAX } else { 0 }));
								v762 = v760;
								break 'b126;
							}
						}
						'b135: {
							v764 = (words1(and_r(v762, splat(1)))[first(&v698)] as i32);
							if ((!((v764 != 0)))) {
								'b136: {
									v768 = fla(cx.fp as u64 + 54016, 480);
									v769 = any(&v737);
									if v769 {
										i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, splat64(v191 as u64));
										v776 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
										break 'b136;
									} else {
										i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v734, v191);
										v780 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
										break 'b136;
									}
								}
								i82383ad1f81e424d(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v191, v768, v115);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v772 = (((v752 as u64)) as *const u32).read_unaligned();
							v773 = (v772 != 0u32);
							if v773 {
								v791 = splat(if v773 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v787 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v789 = bsl_r(v698, splat(if ((v787 != 0u32)) { u32::MAX } else { 0 }), splat(if v773 { u32::MAX } else { 0 }));
								v791 = v789;
								break 'b139;
							}
						}
						v793 = (words1(and_r(v791, splat(1)))[first(&v698)] as i32);
						if ((!((v793 != 0)))) {
							'b144: {
								v797 = fla(cx.fp as u64 + 69376, 480);
								v798 = any(&v737);
								if v798 {
									i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, splat64(v191 as u64));
									v802 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
									break 'b144;
								} else {
									i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v734, v191);
									v806 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v698, 480);
									break 'b144;
								}
							}
							i607e89744fd38fdd(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v698, v162, v191, v797, v115);
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		}
	}
}

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib795225bbc4c4452(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i707e2f7b116201c0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = (((a0.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c792dfd2806d08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 40960);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 48);
				v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v53, v114);
				v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = (((v70 as u64)) as *const u32).read_unaligned();
				v119 = fla(cx.fp as u64 + 21504, 48);
				v121 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v122 = bic_r(v100, v121);
				v123 = any(&v122);
				if v123 {
					ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, splat64(v115 as u64), splat64(0u64 as u64), 2u32, v117, v118);
					v127 = fla(cx.fp as u64 + 27136, 48);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 27136), iota(0), 48), &v100, 48);
					break 'b13;
				} else {
					i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118);
					v131 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v131 as u64); 16], &v100, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 21504), iota(0), 48), &v100, 48);
			v135 = i2186ed363fa02d62(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v112, v81);
			v137 = ceq_r(v135, R([vdupq_n_u32(0); 1]));
			v138 = and_r(v100, v137);
			v139 = orr_r(v99, v138);
			v140 = bic_r(v100, v139);
			v141 = any(&v140);
			if v141 {
				v144 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v140, v53, v144);
				v147 = { let b = bits(&v140); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v147));
				{ let i = words1(v149); stj_u32(v140, v81, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7d179c2498065df(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla(cx.fp as u64 + 5888, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 5892, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = ia9d0549b0bdbf0cc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 5900, 24);
	v18 = ia9d0549b0bdbf0cc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla(cx.fp as u64 + 7168, 80);
					v38 = fla(cx.fp as u64 + 9728, 80);
					i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla(cx.fp as u64 + 22016, 80);
					cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v33, 80);
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v33, 80);
					v43 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla(cx.fp as u64 + 7220, 80);
					v47 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla(cx.fp as u64 + 5908, 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla(cx.fp as u64 + 5904, 24);
			v57 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v4 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

