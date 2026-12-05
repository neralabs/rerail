//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e6cd1afe3a29265(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v113: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v115: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v233: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v235: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v190: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v318: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v281: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v330: bool;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v294: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v760: R<2>;
	let mut v762: R<1>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v332: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<1>;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v779: R<1>;
	let mut v780: R<2>;
	let mut v375: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v809: bool;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v377: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v811: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v869: R<1>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v823: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v830: R<2>;
	let mut v832: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<2>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v848: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v812: R<1>;
	let mut v813: R<2>;
	let mut v814: R<1>;
	let mut v886: bool;
	let mut v409: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v641: R<1>;
	let mut v658: R<1>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v862: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v888: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v677: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v889: R<2>;
	let mut v890: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v539: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v679: R<2>;
	let mut v905: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v690: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v719: R<2>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v736: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: bool;
	let mut v490: bool;
	let mut v750: R<1>;
	let mut v946: R<1>;
	let mut v950: R<2>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v907: R<1>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v912: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<2>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v928: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v963: R<1>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v535: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v42 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v46 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v50 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v54 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v58 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v62 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v66 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v71 = ceq_r(v42, splat(1u32 as u32));
		v72 = ceq_r(v42, splat(3u32 as u32));
		v74 = orr_r(v71, v72);
		v75 = and_r(v7, v74);
		v76 = any(&v75);
		if v76 {
			v79 = ceq_r(v46, splat(0u32 as u32));
			v80 = and_r(v75, v79);
			v81 = bic_r(v75, v80);
			v82 = any(&v81);
			if v82 {
				v92 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v93 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v95 = lo::<1, 2>(bsl_w(v81, { let w0 = l64(v92); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v96 = add64(v92, splat64(63u64 as u64));
				v98 = add64(bsl_w(v81, { let w0 = l64(v96); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v101 = lt64(v98, cat_w(v50, R([vdupq_n_u32(0); 1])));
				v102 = bic_r(v81, v101);
				v104 = bsl_r(v102, v50, (lo::<1, 2>(v98)));
				(v107, v108, v109, v110, v111, v112) = (v81, v95, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v113 = any(&v107);
						if v113 {
							v120 = clt_r(v108, v104);
							v121 = and_r(v107, v120);
							v122 = any(&v121);
							if v122 {
								'b25: {
									v125 = i4f9b4986869f98cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
									v126 = v125;
									v128 = sub64(v126, v62);
									v129 = v72;
									v130 = and_r(v121, v129);
									v131 = any(&v130);
									if v131 {
										v134 = cat_w(v108, R([vdupq_n_u32(0); 1]));
										v137 = mul64(v134, cat_w((lo::<1, 2>(v66)), R([vdupq_n_u32(0); 1])));
										v138 = cat_w(v108, R([vdupq_n_u32(0); 1]));
										v144 = shl64(mul64(v138, sar64(v66, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v148 = bsl_w(v130, add64(v144, shr64(v137, (16u64 as u32) % 64)), v109);
										v150 = sub64(v128, v148);
										v153 = bsl_w(v130, sub64(v150, v70), v128);
										(v156, v157) = (v153, v148);
										break 'b25;
									} else {
										(v156, v157) = (v128, v109);
										break 'b25;
									}
								}
								v159 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), v93);
								v161 = ge64(v159, add64(v92, splat64(64u64 as u64)));
								v165 = orr_r(v161, ge64(v92, add64(v159, v93)));
								v166 = and_r(v121, v165);
								v167 = bsl_w(v166, splat64(0u64 as u64), v110);
								v168 = bic_r(v121, v166);
								v170 = ge64(v159, v92);
								v171 = and_r(v168, v170);
								v172 = bic_r(v168, v170);
								v177 = bsl_w(v171, shlv64(v156, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v159, v92))), R([vdupq_n_u32(0); 1]))), splat(63))), v111);
								v182 = bsl_w(v172, shrv64(v156, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v92, v159))), R([vdupq_n_u32(0); 1]))), splat(63))), v177);
								v183 = bsl_w(v168, v182, v167);
								v185 = bsl_w(v121, orr_r(v112, v183), v112);
								v186 = bic_r(v121, v80);
								v187 = any(&v186);
								if v187 {
									v190 = bsl_r(v186, add_r(v108, splat(1u32 as u32)), v108);
									(v107, v108, v109, v110, v111, v112) = (v186, v190, v157, v183, v182, v185);
									continue 'l6;
								} else {
									v115 = v185;
									break 'b16;
								}
							} else {
								v115 = v112;
								break 'b16;
							}
						} else {
							v115 = v112;
							break 'b16;
						}
					}
					v116 = bsl_w(v81, v115, splat64(0u64 as u64));
					v117 = orr_r(v80, v81);
					(v85, v86, v87) = (v117, v115, v116);
					break 'b5;
				}
			} else {
				(v85, v86, v87) = (v80, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v85, v86, v87) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v88 = bic_r(v7, v85);
		v89 = any(&v88);
		if v89 {
			'b18: {
				v194 = ceq_r(v42, splat(2u32 as u32));
				v195 = and_r(v88, v194);
				v196 = any(&v195);
				if v196 {
					v202 = ceq_r(a4, splat(0u32 as u32));
					v203 = bic_r(v195, v202);
					v204 = bsl_r(v203, v54, v46);
					v206 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v207 = cat_w(v204, R([vdupq_n_u32(0); 1]));
					v209 = lo::<1, 2>(bsl_w(v195, { let w0 = l64(v206); let w1 = l64(v207); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v210 = add64(v206, splat64(63u64 as u64));
					v212 = add64(bsl_w(v195, { let w0 = l64(v210); let w1 = l64(v207); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v215 = lt64(v212, cat_w(v58, R([vdupq_n_u32(0); 1])));
					v216 = bic_r(v195, v215);
					v218 = bsl_r(v216, v58, (lo::<1, 2>(v212)));
					(v227, v228, v229, v230, v231, v232) = (v195, v209, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v86);
					'l17: loop {
						'b28: {
							v233 = any(&v227);
							if v233 {
								v241 = clt_r(v228, v218);
								v242 = and_r(v227, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = i97c3d0256dd14a6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a0, a3, v228);
										v247 = and_r(v242, v202);
										v248 = bic_r(v242, v202);
										v249 = any(&v247);
										if v249 {
											v252 = i4f9b4986869f98cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, a0, a3, v246);
											v253 = v252;
											v256 = bsl_w(v247, sub64(v253, v62), v229);
											v259 = v256;
											break 'b38;
										} else {
											v259 = v229;
											break 'b38;
										}
									}
									v261 = bsl_w(v248, cat_w(v246, R([vdupq_n_u32(0); 1])), v259);
									v263 = mul64(cat_w(v228, R([vdupq_n_u32(0); 1])), v207);
									v265 = ge64(v263, add64(v206, splat64(64u64 as u64)));
									v269 = orr_r(v265, ge64(v206, add64(v263, v207)));
									v270 = and_r(v242, v269);
									v271 = bsl_w(v270, splat64(0u64 as u64), v230);
									v272 = bic_r(v242, v270);
									v274 = ge64(v263, v206);
									v275 = and_r(v272, v274);
									v276 = bic_r(v272, v274);
									v281 = bsl_w(v275, shlv64(v261, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v263, v206))), R([vdupq_n_u32(0); 1]))), splat(63))), v231);
									v286 = bsl_w(v276, shrv64(v261, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v206, v263))), R([vdupq_n_u32(0); 1]))), splat(63))), v281);
									v287 = bsl_w(v272, v286, v271);
									v289 = bsl_w(v242, orr_r(v232, v287), v232);
									v290 = bic_r(v242, v85);
									v291 = any(&v290);
									if v291 {
										v294 = bsl_r(v290, add_r(v228, splat(1u32 as u32)), v228);
										(v227, v228, v229, v230, v231, v232) = (v290, v294, v261, v287, v286, v289);
										continue 'l17;
									} else {
										v235 = v289;
										break 'b28;
									}
								} else {
									v235 = v232;
									break 'b28;
								}
							} else {
								v235 = v232;
								break 'b28;
							}
						}
						v236 = bic_r(v195, v85);
						v237 = bsl_w(v236, v235, v87);
						v238 = orr_r(v85, v236);
						(v221, v222, v223) = (v238, v235, v237);
						break 'b18;
					}
				} else {
					(v221, v222, v223) = (v85, v86, v87);
					break 'b18;
				}
			}
			v224 = bic_r(v88, v221);
			v225 = any(&v224);
			if v225 {
				'b37: {
					v298 = ceq_r(v42, splat(4u32 as u32));
					v299 = and_r(v224, v298);
					v300 = any(&v299);
					if v300 {
						'b40: {
							v304 = lda_u64(add64(a0, splat64(240u64 as u64)), v299);
							v306 = ceq_r(a4, splat(0u32 as u32));
							v307 = and_r(v299, v306);
							v308 = any(&v307);
							if v308 {
								v318 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v327, v328, v329) = (v307, v58, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v330 = any(&v327);
										if v330 {
											v336 = cgt_r(sub_r(v328, v329), splat(1u32 as u32));
											v337 = and_r(v327, v336);
											v338 = any(&v337);
											if v338 {
												v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v329, v328).0[r], vdupq_n_s32(-1))));
												v344 = lda_u32(add64(a3, splat64(24u64 as u64)), v337);
												v346 = lda_u32(add64(a3, splat64(28u64 as u64)), v337);
												v352 = lda_u64(add64(v304, cat_w(add_r(add_r(v344, mul_r(v342, v346)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v337);
												v354 = ge64(v318, v352);
												v355 = and_r(v337, v354);
												v356 = bic_r(v337, v354);
												v357 = bsl_r(v355, v342, v329);
												v358 = bsl_r(v356, v342, v328);
												v359 = bic_r(v337, v221);
												(v327, v328, v329) = (v359, v358, v357);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v332 = bic_r(v307, v221);
									(v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374) = (v332, v329, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v222);
									'l59: loop {
										'b76: {
											v375 = any(&v362);
											if v375 {
												v382 = clt_r(v363, v58);
												v383 = and_r(v362, v382);
												v384 = any(&v383);
												if v384 {
													'b96: {
														v388 = lda_u32(add64(a3, splat64(24u64 as u64)), v383);
														v390 = lda_u32(add64(a3, splat64(28u64 as u64)), v383);
														v392 = add_r(v388, mul_r(v363, v390));
														v396 = lda_u64(add64(v304, cat_w(add_r(v392, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v383);
														v397 = add64(v318, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v383, v399);
														v401 = orr_r(v364, v400);
														v402 = bic_r(v383, v401);
														v403 = bic_r(v402, v221);
														v404 = any(&v403);
														if v404 {
															v409 = lda_u64(add64(v304, cat_w(v392, R([vdupq_n_u32(0); 1]))), v403);
															v413 = lda_u64(add64(v304, cat_w(add_r(v392, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v403);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<1, 2>(v417)), v365);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v366);
															v422 = mul_r(v363, splat(128u32 as u32));
															v423 = sub_r(v50, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v367));
															v430 = bsl_r(v403, v429, v368);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v221);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v318);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v369);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v318, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																		v463 = bsl_r(v454, (lo::<1, 2>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v318, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																v472 = add_r((lo::<1, 2>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v370));
																v479 = bsl_r(v436, v478, v371);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v372, v373, v374);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = i4f9b4986869f98cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 1])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v318, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v318);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v504, v318))), R([vdupq_n_u32(0); 1]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v318, v504))), R([vdupq_n_u32(0); 1]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v221);
																			v531 = any(&v530);
																			if v531 {
																				v535 = bsl_r(v530, add_r(v486, splat(1u32 as u32)), v486);
																				(v485, v486, v487, v488, v489) = (v530, v535, v527, v526, v529);
																				continue 'l114;
																			} else {
																				(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v527, v526, v529);
																				break 'b96;
																			}
																		} else {
																			(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																			break 'b96;
																		}
																	} else {
																		(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																		break 'b96;
																	}
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v369, v370, v371, v372, v373, v374);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v365, v366, v367, v368, v369, v370, v371, v372, v373, v374);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v363, splat(1u32 as u32)), v363);
														(v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v377 = v449;
														break 'b76;
													}
												} else {
													v377 = v374;
													break 'b76;
												}
											} else {
												v377 = v374;
												break 'b76;
											}
										}
										v378 = bsl_w(v332, v377, v223);
										v379 = orr_r(v221, v332);
										(v321, v322, v323) = (v379, v377, v378);
										break 'b40;
									}
								}
							} else {
								(v321, v322, v323) = (v221, v222, v223);
								break 'b40;
							}
						}
						v324 = bic_r(v299, v321);
						v325 = any(&v324);
						if v325 {
							'b61: {
								v543 = cgt_r(v46, splat(0u32 as u32));
								v544 = and_r(v324, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v58, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v322);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v606 = lda_u64(add64(v304, cat_w(add_r(v599, mul_r(v584, v601)), R([vdupq_n_u32(0); 1]))), v592);
												v607 = v606;
												v609 = sub64(v607, v62);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v321);
												v637 = any(&v636);
												if v637 {
													v641 = bsl_r(v636, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v636, v641, v633, v632, v635);
													continue 'l60;
												} else {
													v564 = v635;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v322;
									break 'b61;
								}
							}
							v565 = cat_w(v58, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v46, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v324, v576);
							v578 = bsl_w(v577, v564, v323);
							v579 = orr_r(v321, v577);
							v580 = bic_r(v324, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v645 = lt64(v571, v573);
									v646 = and_r(v580, v645);
									v647 = bic_r(v580, v645);
									v648 = any(&v646);
									if v648 {
										v651 = sub64(v573, v571);
										v652 = cat_w(v54, R([vdupq_n_u32(0); 1]));
										v654 = lo::<1, 2>(bsl_w(v646, { let w0 = l64(v651); let w1 = l64(v652); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v657 = v654;
										break 'b89;
									} else {
										v657 = splat(v16 as u32);
										break 'b89;
									}
								}
								v658 = bsl_r(v647, splat(0u32 as u32), v657);
								v660 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v661 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v664 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v660); let w1 = l64(v661); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v666 = clt_r(v58, v664);
								v667 = bic_r(v580, v666);
								v668 = bsl_r(v667, v664, v58);
								(v670, v671, v672, v673, v674, v675, v676) = (v580, v658, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v677 = any(&v670);
										if v677 {
											v684 = clt_r(v671, v668);
											v685 = and_r(v670, v684);
											v686 = any(&v685);
											if v686 {
												v690 = lda_u32(add64(a3, splat64(24u64 as u64)), v685);
												v692 = lda_u32(add64(a3, splat64(28u64 as u64)), v685);
												v694 = add_r(v690, mul_r(v671, v692));
												v698 = lda_u64(add64(v304, cat_w(add_r(v694, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v685);
												v699 = v698;
												v702 = lda_u64(add64(v304, cat_w(v694, R([vdupq_n_u32(0); 1]))), v685);
												v704 = sub64(v699, v702);
												v705 = { let w0 = l64(v704); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v707 = bsl_r(v685, (lo::<1, 2>(v705)), v672);
												v709 = bsl_r(v685, sub_r(splat(64u32 as u32), v707), v673);
												v713 = lda_u64(add64(v304, cat_w(add_r(v694, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v685);
												v714 = shl64(v713, (7u64 as u32) % 64);
												v716 = orr_r(v714, cat_w(v709, R([vdupq_n_u32(0); 1])));
												v719 = add64(v571, mul64(cat_w(v671, R([vdupq_n_u32(0); 1])), v661));
												v720 = ge64(v719, v574);
												v724 = orr_r(v720, ge64(v573, add64(v719, v661)));
												v725 = and_r(v685, v724);
												v726 = bsl_w(v725, splat64(0u64 as u64), v674);
												v727 = bic_r(v685, v725);
												v729 = ge64(v719, v573);
												v730 = and_r(v727, v729);
												v731 = bic_r(v727, v729);
												v736 = bsl_w(v730, shlv64(v716, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v719, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v675);
												v741 = bsl_w(v731, shrv64(v716, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v719))), R([vdupq_n_u32(0); 1]))), splat(63))), v736);
												v742 = bsl_w(v727, v741, v726);
												v744 = bsl_w(v685, orr_r(v676, v742), v676);
												v745 = bic_r(v685, v579);
												v746 = any(&v745);
												if v746 {
													v750 = bsl_r(v745, add_r(v671, splat(1u32 as u32)), v671);
													(v670, v671, v672, v673, v674, v675, v676) = (v745, v750, v707, v709, v742, v741, v744);
													continue 'l97;
												} else {
													v679 = v744;
													break 'b111;
												}
											} else {
												v679 = v676;
												break 'b111;
											}
										} else {
											v679 = v676;
											break 'b111;
										}
									}
									v680 = bsl_w(v580, v679, v578);
									v681 = orr_r(v579, v580);
									(v311, v312, v313) = (v681, v679, v680);
									break 'b37;
								}
							} else {
								(v311, v312, v313) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v311, v312, v313) = (v321, v322, v323);
							break 'b37;
						}
					} else {
						(v311, v312, v313) = (v221, v222, v223);
						break 'b37;
					}
				}
				v314 = bic_r(v224, v311);
				v315 = any(&v314);
				if v315 {
					'b58: {
						v754 = ceq_r(v42, splat(5u32 as u32));
						v755 = and_r(v314, v754);
						v756 = any(&v755);
						if v756 {
							'b63: {
								v760 = lda_u64(add64(a0, splat64(240u64 as u64)), v755);
								v762 = lda_u32(add64(a0, splat64(296u64 as u64)), v755);
								v764 = add64(v760, cat_w(v762, R([vdupq_n_u32(0); 1])));
								v765 = mul_r(splat(8u32 as u32), a5);
								v767 = lda_u32(add64(a0, splat64(304u64 as u64)), v755);
								v770 = add64(v764, cat_w(mul_r(v765, v767), R([vdupq_n_u32(0); 1])));
								v772 = ceq_r(a4, splat(1u32 as u32));
								v773 = and_r(v755, v772);
								v774 = any(&v773);
								if v774 {
									v783 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v784 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v786 = lo::<1, 2>(bsl_w(v773, { let w0 = l64(v783); let w1 = l64(v784); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v787 = add64(v783, splat64(63u64 as u64));
									v789 = add64(bsl_w(v773, { let w0 = l64(v787); let w1 = l64(v784); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v792 = lt64(v789, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v793 = bic_r(v773, v792);
									v795 = bsl_r(v793, v58, (lo::<1, 2>(v789)));
									(v804, v805, v806, v807, v808) = (v773, v786, splat64(v25 as u64), splat64(v25 as u64), v312);
									'l62: loop {
										'b83: {
											v809 = any(&v804);
											if v809 {
												v817 = clt_r(v805, v795);
												v818 = and_r(v804, v817);
												v819 = any(&v818);
												if v819 {
													v823 = mul64(cat_w(v805, R([vdupq_n_u32(0); 1])), v784);
													v827 = lda_u64(add64(v770, cat_w(mul_r(splat(8u32 as u32), v805), R([vdupq_n_u32(0); 1]))), v818);
													v828 = v827;
													v830 = sub64(v828, v62);
													v832 = ge64(v823, add64(v783, splat64(64u64 as u64)));
													v836 = orr_r(v832, ge64(v783, add64(v823, v784)));
													v837 = and_r(v818, v836);
													v838 = bsl_w(v837, splat64(0u64 as u64), v806);
													v839 = bic_r(v818, v837);
													v841 = ge64(v823, v783);
													v842 = and_r(v839, v841);
													v843 = bic_r(v839, v841);
													v848 = bsl_w(v842, shlv64(v830, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v823, v783))), R([vdupq_n_u32(0); 1]))), splat(63))), v807);
													v853 = bsl_w(v843, shrv64(v830, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v783, v823))), R([vdupq_n_u32(0); 1]))), splat(63))), v848);
													v854 = bsl_w(v839, v853, v838);
													v856 = bsl_w(v818, orr_r(v808, v854), v808);
													v857 = bic_r(v818, v311);
													v858 = any(&v857);
													if v858 {
														v862 = bsl_r(v857, add_r(v805, splat(1u32 as u32)), v805);
														(v804, v805, v806, v807, v808) = (v857, v862, v854, v853, v856);
														continue 'l62;
													} else {
														v811 = v856;
														break 'b83;
													}
												} else {
													v811 = v808;
													break 'b83;
												}
											} else {
												v811 = v808;
												break 'b83;
											}
										}
										v812 = bic_r(v773, v311);
										v813 = bsl_w(v812, v811, v313);
										v814 = orr_r(v311, v812);
										(v798, v799, v800) = (v814, v811, v813);
										break 'b63;
									}
								} else {
									(v798, v799, v800) = (v311, v312, v313);
									break 'b63;
								}
							}
							v801 = bic_r(v755, v798);
							v802 = any(&v801);
							if v802 {
								v866 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v867 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v869 = lo::<1, 2>(bsl_w(v801, { let w0 = l64(v866); let w1 = l64(v867); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v870 = add64(v866, splat64(63u64 as u64));
								v872 = add64(bsl_w(v801, { let w0 = l64(v870); let w1 = l64(v867); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v875 = lt64(v872, cat_w(v50, R([vdupq_n_u32(0); 1])));
								v876 = bic_r(v801, v875);
								v878 = bsl_r(v876, v50, (lo::<1, 2>(v872)));
								(v881, v882, v883, v884, v885) = (v801, v869, splat64(v25 as u64), splat64(v25 as u64), v799);
								'l84: loop {
									'b100: {
										v886 = any(&v881);
										if v886 {
											v893 = clt_r(v882, v878);
											v894 = and_r(v881, v893);
											v895 = any(&v894);
											if v895 {
												v898 = i4f9b4986869f98cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v894, a0, a3, v882);
												v899 = v898;
												(v902, v903, v904) = (v894, splat(0u32 as u32), v58);
												'l107: loop {
													'b119: {
														v905 = any(&v902);
														if v905 {
															v940 = clt_r(v903, v904);
															v941 = and_r(v902, v940);
															v942 = any(&v941);
															if v942 {
																v946 = R(core::array::from_fn(|r| vshlq_u32(add_r(v903, v904).0[r], vdupq_n_s32(-1))));
																v950 = lda_u64(add64(v770, cat_w(mul_r(splat(8u32 as u32), v946), R([vdupq_n_u32(0); 1]))), v941);
																v953 = lt64s(v950, v899);
																v954 = and_r(v941, v953);
																v955 = bic_r(v941, v953);
																v957 = bsl_r(v954, add_r(v946, splat(1u32 as u32)), v903);
																v958 = bsl_r(v955, v946, v904);
																v959 = bic_r(v941, v798);
																(v902, v903, v904) = (v959, v957, v958);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v907 = bic_r(v894, v798);
													v909 = mul64(cat_w(v882, R([vdupq_n_u32(0); 1])), v867);
													v910 = cat_w(v903, R([vdupq_n_u32(0); 1]));
													v912 = ge64(v909, add64(v866, splat64(64u64 as u64)));
													v916 = orr_r(v912, ge64(v866, add64(v909, v867)));
													v917 = and_r(v907, v916);
													v918 = bsl_w(v917, splat64(0u64 as u64), v883);
													v919 = bic_r(v907, v917);
													v921 = ge64(v909, v866);
													v922 = and_r(v919, v921);
													v923 = bic_r(v919, v921);
													v928 = bsl_w(v922, shlv64(v910, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v909, v866))), R([vdupq_n_u32(0); 1]))), splat(63))), v884);
													v933 = bsl_w(v923, shrv64(v910, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v866, v909))), R([vdupq_n_u32(0); 1]))), splat(63))), v928);
													v934 = bsl_w(v919, v933, v918);
													v936 = bsl_w(v907, orr_r(v885, v934), v885);
													v937 = any(&v907);
													if v937 {
														v963 = bsl_r(v907, add_r(v882, splat(1u32 as u32)), v882);
														(v881, v882, v883, v884, v885) = (v907, v963, v934, v933, v936);
														continue 'l84;
													} else {
														v888 = v936;
														break 'b100;
													}
												}
											} else {
												v888 = v885;
												break 'b100;
											}
										} else {
											v888 = v885;
											break 'b100;
										}
									}
									v889 = bsl_w(v801, v888, v800);
									v890 = orr_r(v798, v801);
									(v777, v778) = (v890, v889);
									break 'b58;
								}
							} else {
								(v777, v778) = (v798, v800);
								break 'b58;
							}
						} else {
							(v777, v778) = (v311, v313);
							break 'b58;
						}
					}
					v779 = bic_r(v314, v777);
					v780 = bsl_w(v779, splat64(0u64 as u64), v778);
					v199 = v780;
					break 'b13;
				} else {
					v199 = v313;
					break 'b13;
				}
			} else {
				v199 = v223;
				break 'b13;
			}
		} else {
			v199 = v87;
			break 'b13;
		}
	}
	return v199;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eb327fcf450ede1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v57: R<1>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = i51467cab82ad1503(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ec56bed2d18f07e(cx: Cx) {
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
	iedfc4ddd1e8af77d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f193332f0a24b37(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f30984ca76c08c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f5937760f64d02c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v34: R<1>;
	'b4: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = (l64(a1)[first(&v3) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v3) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i39295fbdfe6d6c73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
			(v30, v31) = (v3, v24);
			'l3: loop {
				'b9: {
					v32 = any(&v30);
					if v32 {
						v39 = ne64(and_r(v31, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v40 = and_r(v30, v39);
						v41 = any(&v40);
						if v41 {
							v45 = i39295fbdfe6d6c73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v40, a0, a1, a2, (lo::<1, 2>(v31)));
							v46 = bsl_w(v40, v45, v31);
							(v30, v31) = (v40, v46);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = lo::<1, 2>(v31);
				v28 = v34;
				break 'b4;
			}
		} else {
			v26 = i3f14948b30569d3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, v12, v17, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f68d04051db5084(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i1fbe0d6972f66b1a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i1fbe0d6972f66b1a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fee159dca4fb25f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ib43433c98a56cd62(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = if42868808b38bde4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i904dc8ac059a9b1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v200: R<1>;
	let mut v203: u32;
	let mut v208: u32;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v228: u32;
	let mut v236: u32;
	v7 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v7, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v7, v112);
		v114 = bic_r(v7, v113);
		v115 = any(&v114);
		if v115 {
			v126 = fla((cx.fp as u64).wrapping_add(23808), 176);
			cpy(at((cx.fp as u64).wrapping_add(23808), iota(0), 176), [(v67 as u64); 16], &v114, 176);
			v129 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v130 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v114, v126, splat(v129 as u32));
			v131 = (((v84 as u64)) as *const u64).read_unaligned();
			v133 = add64(v130, splat64(((v131 as u64)) as u64));
			v135 = lda_u32(add64(v133, splat64(336u64 as u64)), v114);
			v137 = lda_u32(add64(v133, splat64(332u64 as u64)), v114);
			v139 = clt_r(v135, v137);
			v140 = bic_r(v114, v139);
			v143 = cge_r(v95, bsl_r(v140, v137, v135));
			v144 = and_r(v114, v143);
			v145 = orr_r(v113, v144);
			v146 = bic_r(v114, v145);
			v147 = any(&v146);
			if v147 {
				v150 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v146, v133, v95, splat(0u32 as u32));
				v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v146, v67, (lo::<1, 2>(v150)));
				v153 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v146, v133, v95, splat(1u32 as u32));
				v154 = lo::<1, 2>(v153);
				v155 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v146, v133, v95, splat(2u32 as u32));
				v156 = lo::<1, 2>(v155);
				v157 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v146, 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v160 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v162 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v164 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v166 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v168 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v170 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v172 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words1(iota(0)); stj_u32(v146, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v176 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v156, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v179, v180) = (v146, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v181 = any(&v179);
						if v181 {
							v188 = clt_r(v180, v176);
							v189 = and_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								v193 = (words1(v180)[first(&v189) & 15] as u32);
								ie8349a28708e4583(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v189, v157, v152, v154, v156, v193);
								v195 = bic_r(v189, v145);
								v196 = any(&v195);
								if v196 {
									v200 = bsl_r(v195, add_r(v180, splat(1u32 as u32)), v180);
									(v179, v180) = (v195, v200);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v184 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v146, v67, v184);
					if v147 {
						v203 = 0u32;
						'l23: loop {
							'b27: {
								if v147 {
									v208 = 0u32;
									'l26: loop {
										v210 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v95));
										v211 = 4u32.wrapping_mul(v203);
										v213 = add_r(add_r(v210, splat(v211 as u32)), splat(v208 as u32));
										v215 = add64(splat64(v185 as u64), cat_w(v213, R([vdupq_n_u32(0); 1])));
										v217 = ((v203 as u64)).wrapping_mul(4u64);
										v219 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v217 as u64))) as *const u8, iota(0), 32);
										v221 = 24u32.wrapping_sub(8u32.wrapping_mul(v208));
										{ let i = words1(v213); stj_u8(v146, and_r(R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-(((v221 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v147 {
											v228 = v208.wrapping_add(1u32);
											if v147 {
												if ((v228 < 4u32)) {
													v208 = v228;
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
							if v147 {
								v236 = v203.wrapping_add(1u32);
								if v147 {
									if ((v236 < 8u32)) {
										v203 = v236;
										continue 'l23;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a43fb4cceba996(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	return v6;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cdcb03ad24a692(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v29: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v30: R<2>;
	let mut v45: R<1>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
			(v24, v25, v26) = (v2, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v33 = clt_r(v25, v18);
						v34 = and_r(v24, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i0d6a2a73c07f5da5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, a1, v25);
							v40 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, 0u64, 0u32, v26, v38);
							v41 = bsl_w(v34, v40, v26);
							if v35 {
								v45 = bsl_r(v34, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v34, v45, v41);
								continue 'l3;
							} else {
								v29 = v41;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v30 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v29, 24301u64);
				v22 = v30;
				break 'b4;
			}
		} else {
			v20 = idb9324b8ba7d3801(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90dd40ddba607d7e(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ice94858dbd2029a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9139fec58ed4dc0a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = ia9033eedd6432089(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, mul_r(a3, splat(776u32 as u32))), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = i095772b7d885e1a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9148c3092aca6e5b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), [(a0 as u64); 16], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91874f70d5b30ec5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = if91771df194b2ef4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i77b620a888a5c5c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9191b52d7c022494(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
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
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v177: u32;
	let mut v187: R<1>;
	let mut v191: R<1>;
	v10 = k;
	v40 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words1(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v119 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v120 = i109492a689b10c88(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v121 = fla((cx.fp as u64).wrapping_add(27136), 136);
				zrob((cx.fp as u64).wrapping_add(27136), &v104, 136);
				zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v125 = fla((cx.fp as u64).wrapping_add(27168), 136);
				zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v128 = fla((cx.fp as u64).wrapping_add(27200), 136);
				zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v104, 64);
				{ let i = words1(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v131 = fla((cx.fp as u64).wrapping_add(27264), 136);
				{ let i = words1(iota(0)); stj_u8(v104, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v133 = fla((cx.fp as u64).wrapping_add(27268), 136);
				{ let i = words1(iota(0)); stj_u32(v104, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v135 = i2e5bbf0be6420b97(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v118, v121, v120, v116);
				v137 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v137);
				v139 = fla((cx.fp as u64).wrapping_add(33792), 176);
				cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v57 as u64); 16], &v104, 176);
				v141 = (((v74 as u64)) as *const u64).read_unaligned();
				v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v104, v139, splat(((v141 as u32)) as u32));
				v145 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v145);
				v148 = lda_u64(add64(v143, splat64(328u64 as u64)), v104);
				v149 = lo::<1, 2>(v148);
				if v105 {
					(v152, v153) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v157 = bsl_r(v104, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32)))), v152);
						v161 = add_r(v157, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v153 as u32))));
						v163 = add64(splat64(v138 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
						v165 = ((v153 as u64)).wrapping_mul(4u64);
						v167 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v165 as u64))) as *const u8, iota(0), 136);
						{ let i = words1(v161); stj_u32(v104, v167, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v105 {
							v177 = v153.wrapping_add(1u32);
							if v105 {
								if ((v177 < 8u32)) {
									(v152, v153) = (v157, v177);
									continue 'l13;
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
				} else {
					break 'b14;
				}
			}
			v171 = cne_r(v135, splat(4294967295u32 as u32));
			v172 = and_r(v104, v171);
			v173 = any(&v172);
			if v173 {
				v187 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32))));
				v191 = add_r(v187, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(0u32 as u32))));
				{ let i = words1(v191); stj_u32(v172, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91c080024df28bbd(cx: Cx) {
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
	i75e4f88b99b9e9dd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91ce93b2708ce72f(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v75: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v86: R<2>;
	let mut v94: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v120: u64;
	let mut v105: u32;
	let mut v110: u32;
	let mut v112: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v125: u64;
	let mut v132: u64;
	let mut v127: i64;
	let mut v129: bool;
	let mut v140: u32;
	v3 = k;
	v12 = 0u64;
	v15 = and_r(a2, splat(15));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-4))));
	v17 = a3.checked_div(16u32).unwrap_or(0);
	(v19, v20, v21, v22) = (a1, 1u32, splat64(v12 as u64), splat64(v12 as u64));
	'l1: loop {
		'b4: {
			v23 = lo::<1, 2>(v19);
			v24 = (v20 & 15u32);
			v25 = { let v = words1(v23); let l = words1(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v28 = { let v = words1((lo::<1, 2>(shr64(v19, (32u64 as u32) % 64)))); let l = words1(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v30 = shl64(cat_w(v28, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v32 = orr_r(v30, cat_w(v25, R([vdupq_n_u32(0); 1])));
			v33 = (a0 == 0u32);
			if v33 {
				v37 = add64(v19, v32);
				(v44, v45, v46) = (v37, v21, v22);
				break 'b4;
			} else {
				v39 = v19;
				v41 = lt64s(v39, v32);
				if ((a0 == 1u32)) {
					v49 = v41;
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v49);
					v53 = bsl_w(v51, v32, bsl_w(v50, v19, v21));
					(v44, v45, v46) = (v53, v53, v22);
					break 'b4;
				} else {
					v55 = v41;
					v56 = and_r(v3, v55);
					v57 = bic_r(v3, v55);
					v59 = bsl_w(v57, v19, bsl_w(v56, v32, v22));
					(v44, v45, v46) = (v59, v21, v59);
					break 'b4;
				}
			}
		}
		'b11: {
			v47 = any(&v3);
			if v47 {
				v61 = v20.wrapping_shl(1u32 as u32);
				if v47 {
					if ((v61 < 16u32)) {
						(v19, v20, v21, v22) = (v44, v61, v45, v46);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v17 <= 1u32)) {
				v75 = v44;
				break 'b16;
			} else {
				'b19: {
					v71 = ceq_r(v15, splat(0u32 as u32));
					v72 = and_r(v3, v71);
					v73 = any(&v72);
					if v73 {
						v77 = mul_r(splat(2u32 as u32), v16);
						v80 = add64(splat64(a4 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v77); stj_u32(v72, (lo::<1, 2>(v44)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v83 = add_r(v77, splat(1u32 as u32));
						v86 = add64(splat64(a4 as u64), mul64(cat_w(v83, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v83); stj_u32(v72, (lo::<1, 2>(shr64(v44, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v94 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v96 = ((v94 as u64)).wrapping_shl(32u64 as u32);
					v98 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v100 = (v96 | ((v98 as u64)));
					if ((1u32 < v17)) {
						(v103, v104) = (v100, 1u32);
						'l22: loop {
							'b26: {
								v105 = 2u32.wrapping_mul(v104);
								v110 = (((a4.wrapping_add((((v105.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v112 = ((v110 as u64)).wrapping_shl(32u64 as u32);
								v116 = (((a4.wrapping_add((((v105 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v118 = (v112 | ((v116 as u64)));
								if v33 {
									v125 = v103.wrapping_add(v118);
									v132 = v125;
									break 'b26;
								} else {
									v127 = (v103 as i64);
									v129 = (v127 < ((v118 as i64)));
									if ((a0 == 1u32)) {
										if v129 {
											v132 = v103;
											break 'b26;
										} else {
											v132 = v118;
											break 'b26;
										}
									} else {
										if v129 {
											v132 = v118;
											break 'b26;
										} else {
											v132 = v103;
											break 'b26;
										}
									}
								}
							}
							if v47 {
								v140 = v104.wrapping_add(1u32);
								if v47 {
									if ((v140 < v17)) {
										(v103, v104) = (v132, v140);
										continue 'l22;
									} else {
										v120 = v132;
										break 'b23;
									}
								} else {
									v120 = v132;
									break 'b23;
								}
							} else {
								v120 = v132;
								break 'b23;
							}
						}
					} else {
						v120 = v100;
						break 'b23;
					}
				}
				v75 = splat64(v120 as u64);
				break 'b16;
			}
		}
		return v75;
	}
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d9f29e655dc068(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `wave_seed_seed_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91f4295a6f2bea07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	v3 = k;
	v10 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v10);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v13);
	v16 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v16);
	v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v19);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v23 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v11, v14, v17, v20, v22);
	return v23;
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i921122f9d87b9ef8(cx: Cx) {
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
	i2899e4a79555fdf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92bc53ed3d4e94a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ic3ad4cab15aa2f66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9329d79dabc3b5c7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0) & 15] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i90a43fb4cceba996(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i935a30af1d764947(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = ibe9fb98337243422(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i6219987ca09464c8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i938d4790f92c5551(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = id5f165efd070a56f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = id5f165efd070a56f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9396a7b51992598c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

