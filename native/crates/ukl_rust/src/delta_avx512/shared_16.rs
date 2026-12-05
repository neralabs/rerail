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
pub(super) unsafe fn i3e4ada6221994cf4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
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
									v125 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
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
										v246 = i8e48a5a3e125ba13(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a0, a3, v228);
										v247 = and_r(v242, v202);
										v248 = bic_r(v242, v202);
										v249 = any(&v247);
										if v249 {
											v252 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, a0, a3, v246);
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
																			v499 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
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
												v898 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v894, a0, a3, v882);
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

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ee452877bef0eba(cx: Cx) {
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
	ifccdc404a5862afb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ef71d202563ca51(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v133: u64;
	let mut v134: bool;
	let mut v137: bool;
	let mut v91: u32;
	let mut v94: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v111: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v162: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v175: u64;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = (cx.fp as u64).wrapping_add(6216);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	(((v30 as u64)) as *mut u64).write_unaligned(v31);
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b7: {
			v37 = (cx.fp as u64).wrapping_add(6208);
			(((v37 as u64)) as *mut u8).write_unaligned((true as u8));
			v39 = (cx.fp as u64).wrapping_add(6144);
			(((v39 as u64)) as *mut u64).write_unaligned(v29);
			v41 = (cx.fp as u64).wrapping_add(6152);
			(((v41 as u64)) as *mut u64).write_unaligned(v29);
			v43 = (cx.fp as u64).wrapping_add(6160);
			(((v43 as u64)) as *mut u64).write_unaligned(v29);
			v45 = (cx.fp as u64).wrapping_add(6196);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v84 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 > 0u32);
				v88 = v85;
				break 'b7;
			} else {
				v88 = v48;
				break 'b7;
			}
		}
		'b13: {
			if v88 {
				v91 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v94 = v91;
				break 'b13;
			} else {
				v94 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			(((v45 as u64)) as *mut u32).write_unaligned(v94);
			v96 = (cx.fp as u64).wrapping_add(6188);
			v97 = (((v45 as u64)) as *const u32).read_unaligned();
			v98 = ic80b774fabd37642(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v97);
			v99 = (words1(v98)[first(&v21) & 15] as u32);
			(((v96 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(6192);
			v102 = (((v96 as u64)) as *const u32).read_unaligned();
			v104 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v104 < v106)) {
				v111 = v104;
				break 'b19;
			} else {
				v111 = v106;
				break 'b19;
			}
		}
		(((v101 as u64)) as *mut u32).write_unaligned(v102.wrapping_add(v111));
		v114 = (cx.fp as u64).wrapping_add(6200);
		v115 = v29.wrapping_add(344u64);
		v116 = (((v115 as u64)) as *const u32).read_unaligned();
		(((v114 as u64)) as *mut u32).write_unaligned(v116);
		v118 = (cx.fp as u64).wrapping_add(6204);
		v120 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		(((v118 as u64)) as *mut u32).write_unaligned(v120);
		v122 = (cx.fp as u64).wrapping_add(6168);
		(((v122 as u64)) as *mut u64).write_unaligned(v115.wrapping_add(48u64));
		v125 = (cx.fp as u64).wrapping_add(6176);
		(((v125 as u64)) as *mut u64).write_unaligned(0u64);
		v127 = (cx.fp as u64).wrapping_add(6184);
		(((v127 as u64)) as *mut u32).write_unaligned(0u32);
		v129 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v39 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
		return ;
	} else {
		'b8: {
			v50 = (cx.fp as u64).wrapping_add(6208);
			(((v50 as u64)) as *mut u8).write_unaligned((false as u8));
			v52 = (cx.fp as u64).wrapping_add(6144);
			v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			(((v52 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v54 as u64))));
			v58 = (cx.fp as u64).wrapping_add(6152);
			v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			(((v58 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v60 as u64))));
			v64 = (cx.fp as u64).wrapping_add(6160);
			v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			(((v64 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v66 as u64))));
			v70 = (cx.fp as u64).wrapping_add(6188);
			v71 = (((v52 as u64)) as *const u64).read_unaligned();
			v73 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			(((v70 as u64)) as *mut u32).write_unaligned(v73);
			v75 = (cx.fp as u64).wrapping_add(6184);
			v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			(((v75 as u64)) as *mut u32).write_unaligned(v77);
			v79 = (cx.fp as u64).wrapping_add(6176);
			v80 = (((v75 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v133 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 != 0u64);
				v137 = v134;
				break 'b8;
			} else {
				v137 = v81;
				break 'b8;
			}
		}
		'b14: {
			if v137 {
				v140 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v142 = v29.wrapping_add(((v140 as u64)));
				v145 = v142;
				break 'b14;
			} else {
				v145 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			(((v79 as u64)) as *mut u64).write_unaligned(v145);
			v147 = (cx.fp as u64).wrapping_add(6192);
			v148 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
			(((v147 as u64)) as *mut u32).write_unaligned(v148);
			v150 = (cx.fp as u64).wrapping_add(6196);
			v151 = (((v52 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v153 & 64u32)) != 0u32)) {
				v157 = (((v52 as u64)) as *const u64).read_unaligned();
				v159 = (((v157.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v162 = v159;
				break 'b20;
			} else {
				v162 = 4294967295u32;
				break 'b20;
			}
		}
		(((v150 as u64)) as *mut u32).write_unaligned(v162);
		v164 = (cx.fp as u64).wrapping_add(6200);
		v165 = v29.wrapping_add(432u64);
		v166 = (((v165 as u64)) as *const u32).read_unaligned();
		(((v164 as u64)) as *mut u32).write_unaligned(v166);
		v168 = (cx.fp as u64).wrapping_add(6204);
		v170 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		(((v168 as u64)) as *mut u32).write_unaligned(v170);
		v172 = (cx.fp as u64).wrapping_add(6168);
		(((v172 as u64)) as *mut u64).write_unaligned(v165.wrapping_add(48u64));
		v175 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v52 as u64) as *const u8, (v175 as u64) as *mut u8, 80);
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f52f059b5cb5d2c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v24: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v12 = 0i64;
	v13 = false;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = clt_r(v16, splat(a5 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, a1, a2);
					v34 = fla((cx.fp as u64).wrapping_add(14080), 80);
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v29, 80);
					v38 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, v34, a2, v16);
					v39 = bsl_w(v29, v38, v17);
					v40 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v29, a3, a4, v16);
					v42 = ne64(v39, v40);
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(if false { u32::MAX } else { 0 }), v18);
					v45 = orr_r(v19, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v46, v51, v39, v44, v45);
						continue 'l1;
					} else {
						(v22, v23) = (v45, v44);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_r(v24, splat(if true { u32::MAX } else { 0 }), v23);
	}
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f5a486d0e3dc019(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = if745ef9fe07f143c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f63b2ef13ea1db9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v73: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v172: i64;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v277: i64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v288: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v316: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v376: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v350: i64;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v389: i64;
	let mut v390: R<2>;
	let mut v391: i64;
	let mut v393: i64;
	let mut v394: R<2>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v435: i64;
	let mut v436: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = ia0bcc0b44e30eef7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = ic673ae997fd7c540(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i6d51801785e633dc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								v111 = bsl_r(v106, v110, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v111, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v115 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v116 = orr_r(v54, v80);
						(v119, v120) = (v116, v115);
						break 'b17;
					} else {
						(v119, v120) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v121 = bic_r(v77, v119);
				v122 = any(&v121);
				if v122 {
					'b22: {
						v124 = i9d4e512a77e3fb01(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v121, a0, v76, 29u32);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v121, v126);
						v128 = any(&v127);
						if v128 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v76)[last(&v127)] as u32));
							v132 = bsl_r(v127, splat(6u32 as u32), v120);
							v133 = orr_r(v119, v127);
							(v136, v137) = (v133, v132);
							break 'b22;
						} else {
							(v136, v137) = (v119, v120);
							break 'b22;
						}
					}
					v138 = bic_r(v121, v136);
					v139 = any(&v138);
					if v139 {
						'b27: {
							v141 = i47b43fac0fa6eddc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v138, a0, a2, 28u32);
							v143 = cne_r(v141, splat(4294967295u32 as u32));
							v144 = and_r(v138, v143);
							v145 = any(&v144);
							if v145 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v149 = bsl_r(v144, splat(7u32 as u32), v137);
								v150 = orr_r(v136, v144);
								(v153, v154) = (v150, v149);
								break 'b27;
							} else {
								(v153, v154) = (v136, v137);
								break 'b27;
							}
						}
						v155 = bic_r(v138, v153);
						v156 = any(&v155);
						if v156 {
							v158 = (cx.fp as u64).wrapping_add(1792);
							v159 = i137387c1dea76e79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v155, a0, v76, v158, a3);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v155, v161);
							v163 = bsl_r(v162, v159, v154);
							v164 = orr_r(v153, v162);
							v165 = bic_r(v155, v164);
							v166 = any(&v165);
							if v166 {
								'b34: {
									v169 = a0.wrapping_add(168u64);
									v170 = (((v169 as u64)) as *const i64).read_unaligned();
									v171 = (a2 as i64);
									v172 = (((v158 as u64)) as *const i64).read_unaligned();
									i8280a1cf86c70a60(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a1, 0u32, splat64(v170 as u64), splat64(v171 as u64), splat64(v172 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v174 = i9d4e512a77e3fb01(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a0, v76, 30u32);
									v176 = cne_r(v174, splat(4294967295u32 as u32));
									v177 = and_r(v165, v176);
									v178 = any(&v177);
									if v178 {
										v181 = id4fdbeaf6f4883e4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v177, a0, a1, a2, (-1i64 as i32), v174, a3);
										v183 = cne_r(v181, splat(4294967295u32 as u32));
										v184 = and_r(v177, v183);
										v185 = bsl_r(v184, v181, v163);
										v186 = orr_r(v164, v184);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v164, v163);
										break 'b34;
									}
								}
								v191 = bic_r(v165, v189);
								v192 = any(&v191);
								if v192 {
									v194 = i47b43fac0fa6eddc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, a2, 27u32);
									v196 = ceq_r(v194, splat(4294967295u32 as u32));
									v197 = and_r(v191, v196);
									v198 = bsl_r(v197, splat(4294967295u32 as u32), v190);
									v199 = orr_r(v189, v197);
									v200 = bic_r(v191, v199);
									v201 = any(&v200);
									if v201 {
										'b41: {
											v204 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v194);
											v207 = cne_r(and_r(v204, splat(65535u32 as u32)), splat(23u32 as u32));
											v208 = and_r(v200, v207);
											v209 = any(&v208);
											if v209 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v194)[last(&v208)] as u32));
												v213 = bsl_r(v208, splat(8u32 as u32), v198);
												v214 = orr_r(v199, v208);
												(v217, v218) = (v214, v213);
												break 'b41;
											} else {
												(v217, v218) = (v199, v198);
												break 'b41;
											}
										}
										v219 = bic_r(v200, v217);
										v220 = any(&v219);
										if v220 {
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = (((v58 as u64)) as *const u64).read_unaligned();
											v224 = ic673ae997fd7c540(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v219, v222, v60, v223, v194);
											(v227, v228, v229, v230, v231, v232, v233, v234) = (v219, v224, v217, splat(v8 as u32), splat((0i64 as i32) as u32), v218, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v235 = any(&v227);
													if v235 {
														v243 = cne_r(v228, splat(4294967295u32 as u32));
														v244 = and_r(v227, v243);
														v245 = any(&v244);
														if v245 {
															'b54: {
																v248 = ib680d2e753bd9a0b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v244, a0, v228);
																v250 = ceq_r(v248, R([vdupq_n_u32(0); 1]));
																v251 = and_r(v244, v250);
																v252 = bic_r(v244, v251);
																v253 = bic_r(v252, v229);
																v254 = any(&v253);
																if v254 {
																	'b55: {
																		v257 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v253, a0, v228);
																		v259 = bsl_r(v253, and_r(v257, splat(65535u32 as u32)), v230);
																		v261 = ceq_r(v259, splat(25u32 as u32));
																		v262 = and_r(v253, v261);
																		v263 = bic_r(v253, v261);
																		v264 = any(&v262);
																		if v264 {
																			v277 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v278 = i0ba04983734f9e49(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, a0, a1, a2, v231, v277, v228, a3);
																			v280 = cne_r(v278, splat(4294967295u32 as u32));
																			v281 = and_r(v262, v280);
																			v282 = bsl_r(v281, v278, v232);
																			v283 = orr_r(v229, v281);
																			(v286, v287) = (v282, v283);
																			break 'b55;
																		} else {
																			(v286, v287) = (v232, v229);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v288 = any(&v263);
																		if v288 {
																			'b65: {
																				v291 = ceq_r(v259, splat(26u32 as u32));
																				v292 = and_r(v263, v291);
																				v293 = bic_r(v263, v291);
																				v294 = any(&v292);
																				if v294 {
																					'b66: {
																						v306 = i9d4e512a77e3fb01(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v292, a0, v228, 33u32);
																						v308 = ceq_r(v306, splat(4294967295u32 as u32));
																						v309 = and_r(v292, v308);
																						v310 = any(&v309);
																						if v310 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v309)] as u32));
																							v319 = bsl_r(v309, splat(9u32 as u32), v286);
																							v320 = orr_r(v287, v309);
																							(v323, v324) = (v320, v319);
																							break 'b66;
																						} else {
																							(v323, v324) = (v287, v286);
																							break 'b66;
																						}
																					}
																					v325 = bic_r(v292, v251);
																					v326 = bic_r(v325, v323);
																					v327 = any(&v326);
																					if v327 {
																						'b78: {
																							v329 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v326, a0, v306);
																							v331 = bsl_r(v326, and_r(v329, splat(65535u32 as u32)), v233);
																							v333 = cne_r(v331, splat(25u32 as u32));
																							v334 = and_r(v326, v333);
																							v335 = any(&v334);
																							if v335 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v306)[last(&v334)] as u32));
																								v339 = bsl_r(v334, splat(10u32 as u32), v324);
																								v340 = orr_r(v323, v334);
																								(v343, v344) = (v340, v339);
																								break 'b78;
																							} else {
																								(v343, v344) = (v323, v324);
																								break 'b78;
																							}
																						}
																						v345 = bic_r(v326, v251);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							v350 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v351 = i0ba04983734f9e49(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v346, a0, a1, a2, v231, v350, v306, a3);
																							v353 = cne_r(v351, splat(4294967295u32 as u32));
																							v354 = and_r(v346, v353);
																							v355 = bsl_r(v354, v351, v344);
																							v356 = orr_r(v343, v354);
																							(v313, v314, v315) = (v355, v356, v331);
																							break 'b65;
																						} else {
																							(v313, v314, v315) = (v344, v343, v331);
																							break 'b65;
																						}
																					} else {
																						(v313, v314, v315) = (v324, v323, v233);
																						break 'b65;
																					}
																				} else {
																					(v313, v314, v315) = (v286, v287, v233);
																					break 'b65;
																				}
																			}
																			v316 = any(&v293);
																			if v316 {
																				'b77: {
																					v360 = ceq_r(v259, splat(27u32 as u32));
																					v361 = and_r(v293, v360);
																					v362 = bic_r(v293, v360);
																					v363 = any(&v361);
																					if v363 {
																						'b79: {
																							v366 = i9d4e512a77e3fb01(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v361, a0, v228, 35u32);
																							v368 = ceq_r(v366, splat(4294967295u32 as u32));
																							v369 = and_r(v361, v368);
																							v370 = any(&v369);
																							if v370 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v369)] as u32));
																								v379 = bsl_r(v369, splat(11u32 as u32), v313);
																								v380 = orr_r(v314, v369);
																								(v383, v384) = (v380, v379);
																								break 'b79;
																							} else {
																								(v383, v384) = (v314, v313);
																								break 'b79;
																							}
																						}
																						v385 = bic_r(v361, v251);
																						v386 = bic_r(v385, v383);
																						v387 = any(&v386);
																						if v387 {
																							v389 = (((v169 as u64)) as *const i64).read_unaligned();
																							v390 = sx64(v231);
																							v391 = ((-1i64 as i32) as i64);
																							v393 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v394 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a0, v366);
																							i717c1ba3e7834132(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a1, 1u32, v389, v171, v390, v391, v393, v394);
																							(v398, v399, v400, v401, v402) = (v386, splat(0u32 as u32), v234, v384, v383);
																							'l86: loop {
																								v403 = any(&v398);
																								if v403 {
																									v406 = clt_r(v399, splat(2u32 as u32));
																									v407 = and_r(v398, v406);
																									v408 = any(&v407);
																									if v408 {
																										'b93: {
																											v412 = ceq_r(v399, splat(0u32 as u32));
																											v413 = and_r(v407, v412);
																											v414 = bic_r(v407, v412);
																											v416 = bsl_r(v414, splat(36u32 as u32), bsl_r(v413, splat(34u32 as u32), v400));
																											v417 = (words1(v416)[first(&v407) & 15] as u32);
																											v418 = i9d4e512a77e3fb01(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v228, v417);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v407, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v421)] as u32));
																												v426 = bsl_r(v421, splat(12u32 as u32), v401);
																												v427 = orr_r(v402, v421);
																												(v430, v431) = (v427, v426);
																												break 'b93;
																											} else {
																												(v430, v431) = (v402, v401);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v432 = bic_r(v407, v430);
																											v433 = any(&v432);
																											if v433 {
																												v435 = (((v169 as u64)) as *const i64).read_unaligned();
																												v436 = cat_w(v399, R([vdupq_n_u32(0); 1]));
																												ie66d79023e037737(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a1, 2u32, v435, v171, v390, v391, v436, cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v439 = ie0eaf671bc6333fa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a0, a1, v418, a3);
																												v441 = cne_r(v439, splat(4294967295u32 as u32));
																												v442 = and_r(v432, v441);
																												v443 = bsl_r(v442, v439, v431);
																												v444 = orr_r(v430, v442);
																												(v447, v448) = (v444, v443);
																												break 'b96;
																											} else {
																												(v447, v448) = (v430, v431);
																												break 'b96;
																											}
																										}
																										v449 = bic_r(v407, v447);
																										v450 = any(&v449);
																										if v450 {
																											v453 = bsl_r(v449, add_r(v399, splat(1u32 as u32)), v399);
																											(v398, v399, v400, v401, v402) = (v449, v453, v416, v448, v447);
																											continue 'l86;
																										} else {
																											(v373, v374, v375) = (v448, v447, v416);
																											break 'b77;
																										}
																									} else {
																										(v373, v374, v375) = (v401, v402, v400);
																										break 'b77;
																									}
																								} else {
																									(v373, v374, v375) = (v401, v402, v400);
																									break 'b77;
																								}
																							}
																						} else {
																							(v373, v374, v375) = (v384, v383, v234);
																							break 'b77;
																						}
																					} else {
																						(v373, v374, v375) = (v313, v314, v234);
																						break 'b77;
																					}
																				}
																				v376 = any(&v362);
																				if v376 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v362)] as u32));
																					v457 = bsl_r(v362, splat(13u32 as u32), v373);
																					v458 = orr_r(v374, v362);
																					(v297, v298, v299, v300) = (v458, v457, v315, v375);
																					break 'b62;
																				} else {
																					(v297, v298, v299, v300) = (v374, v373, v315, v375);
																					break 'b62;
																				}
																			} else {
																				(v297, v298, v299, v300) = (v314, v313, v315, v234);
																				break 'b62;
																			}
																		} else {
																			(v297, v298, v299, v300) = (v287, v286, v233, v234);
																			break 'b62;
																		}
																	}
																	v301 = bic_r(v253, v251);
																	v302 = bic_r(v301, v297);
																	v304 = bsl_r(v302, add_r(v231, splat((1i64 as i32) as u32)), v231);
																	(v267, v268, v269, v270, v271, v272) = (v297, v259, v304, v298, v299, v300);
																	break 'b54;
																} else {
																	(v267, v268, v269, v270, v271, v272) = (v229, v230, v231, v232, v233, v234);
																	break 'b54;
																}
															}
															v273 = bic_r(v244, v267);
															v274 = any(&v273);
															if v274 {
																v461 = i69ad983641edb990(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v194, v228);
																v462 = bsl_r(v273, v461, v228);
																(v227, v228, v229, v230, v231, v232, v233, v234) = (v273, v462, v267, v268, v269, v270, v271, v272);
																continue 'l44;
															} else {
																(v237, v238) = (v267, v270);
																break 'b49;
															}
														} else {
															(v237, v238) = (v229, v232);
															break 'b49;
														}
													} else {
														(v237, v238) = (v229, v232);
														break 'b49;
													}
												}
												v239 = bic_r(v219, v237);
												v240 = bsl_r(v239, splat(4294967295u32 as u32), v238);
												v65 = v240;
												break 'b7;
											}
										} else {
											v65 = v218;
											break 'b7;
										}
									} else {
										v65 = v198;
										break 'b7;
									}
								} else {
									v65 = v190;
									break 'b7;
								}
							} else {
								v65 = v163;
								break 'b7;
							}
						} else {
							v65 = v154;
							break 'b7;
						}
					} else {
						v65 = v137;
						break 'b7;
					}
				} else {
					v65 = v120;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fd63f448ae2e352(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = ife7402a04ef5bf91(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = i926652b76625b9b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fde545eafa27482(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
			v20 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
			v21 = add_r(v20, a1);
			v22 = add64(a0, splat64(304u64 as u64));
			v23 = lda_u32(v22, v0);
			v30 = lda_u32(add64(v16, cat_w(add_r(v18, mul_r(splat(4u32 as u32), add_r(mul_r(v21, v23), a2))), R([vdupq_n_u32(0); 1]))), v0);
			v31 = lda_u32(v22, v0);
			v32 = bsl_r(v0, { let w0 = words1(v30); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i405dcf2b3354f53e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i405ae51a35ad2ed3(cx: Cx) {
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
	ib9ba90b1a78dd1d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i405dcf2b3354f53e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i411b88d8a9857ba4(cx: Cx, k: R<1>, a0: u64) -> bool {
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
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v26, v39, v50);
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
					v70 = i1633e2646379264f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i5f2a2c461f4c00d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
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

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41270c76119fd6b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i81945b3ffeb5400f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i81945b3ffeb5400f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4132f5a33747504d(cx: Cx) {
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
	ie5015f88c49b9247(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4170163f7c70966a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i419f9d99a12de318(cx: Cx) {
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
	ie50d1f3c30d1a6b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41afa8dd6ee1107e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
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
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i16f92caa687996e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

