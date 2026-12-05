//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d4af0a8d7c73e4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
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
									v125 = if11babd3d16374e1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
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
										v246 = i5ec93c41e099a7d7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a0, a3, v228);
										v247 = and_r(v242, v202);
										v248 = bic_r(v242, v202);
										v249 = any(&v247);
										if v249 {
											v252 = if11babd3d16374e1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, a0, a3, v246);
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
																			v499 = if11babd3d16374e1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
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
												v898 = if11babd3d16374e1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v894, a0, a3, v882);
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

/// `row_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6f3eb94fe73c335(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(v29, v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, cat_w(v29, R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v29, splat(1u32 as u32)), v29);
								(v28, v29, v30, v31) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = i458abd97e278516b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia73195ae9b9a53b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia75a7ef3c40edd11(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v174: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v206: u32;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: u32;
	let mut v188: bool;
	let mut v217: u32;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v202: R<1>;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: bool;
	let mut v238: u64;
	let mut v239: bool;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v288: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v354: u64;
	let mut v355: R<2>;
	let mut v356: u64;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v304: u32;
	let mut v305: bool;
	let mut v343: R<1>;
	let mut v308: u32;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v318: u64;
	let mut v323: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v332: R<1>;
	let mut v333: u32;
	let mut v335: u64;
	let mut v340: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148, v149) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v150 = any(&v143);
						if v150 {
							v157 = clt_r(v144, splat(v136 as u32));
							v158 = and_r(v143, v157);
							v159 = any(&v158);
							if v159 {
								'b23: {
									v163 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v158, splat(v163 as u32), v145);
									v165 = v163;
									v170 = bsl_r(v158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v165 as u32), v144), splat(3u32 as u32)))), v146);
									v171 = (words1(v170)[first(&v158) & 7] as u32);
									v174 = (((v134.wrapping_add(((v171 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v174.wrapping_shr(28u32 as u32) != 3u32)) {
										(v181, v182, v183) = (v147, v148, v149);
										break 'b23;
									} else {
										if v159 {
											v187 = (words1(v144)[first(&v158) & 7] as u32);
											v188 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v158, v131, v134, v187, v140);
											if v188 {
												v193 = bsl_r(v158, add_r(v147, splat(((v174 & 268435455u32)) as u32)), v147);
												(v181, v182, v183) = (v193, v148, v149);
												break 'b23;
											} else {
												v197 = bsl_r(v158, add_r(v148, splat(((v174 & 268435455u32)) as u32)), v148);
												v199 = bsl_r(v158, add_r(v149, splat(1u32 as u32)), v149);
												(v181, v182, v183) = (v147, v197, v199);
												break 'b23;
											}
										} else {
											(v181, v182, v183) = (v147, v148, v149);
											break 'b23;
										}
									}
								}
								v184 = bic_r(v158, v124);
								v185 = any(&v184);
								if v185 {
									v202 = bsl_r(v184, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148, v149) = (v184, v202, v164, v170, v181, v182, v183);
									continue 'l13;
								} else {
									(v152, v153, v154) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v152, v153, v154) = (v148, v147, v149);
								break 'b18;
							}
						} else {
							(v152, v153, v154) = (v148, v147, v149);
							break 'b18;
						}
					}
					if v126 {
						'b32: {
							v206 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v206 != 0u32)) {
								v217 = 0u32;
								break 'b32;
							} else {
								v212 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v212);
								v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v217 = v215;
								break 'b32;
							}
						}
						v218 = v76.wrapping_add(28u64);
						v219 = (((v218 as u64)) as *const u32).read_unaligned();
						v220 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v219);
						v222 = (((v220.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v223 = 4u32.wrapping_mul(v139);
						v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
						v229 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v228);
						if ((!v229)) {
							return ;
						} else {
							if v126 {
								v238 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v222 as u32), v153))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
								v239 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v238);
								if ((!v239)) {
									return ;
								} else {
									if v126 {
										v246 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										v248 = (((v218 as u64)) as *const u32).read_unaligned();
										v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v248);
										v251 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v251);
										(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v222 as u32), splat(v42 as u32), splat(v42 as u32), splat(v217 as u32));
										'l41: loop {
											'b46: {
												v265 = any(&v255);
												if v265 {
													v271 = clt_r(v256, splat(v136 as u32));
													v272 = and_r(v255, v271);
													v273 = any(&v272);
													if v273 {
														'b51: {
															v276 = v134.wrapping_add(324u64);
															v277 = (((v276 as u64)) as *const u32).read_unaligned();
															v278 = bsl_r(v272, splat(v277 as u32), v257);
															v279 = v277;
															v284 = bsl_r(v272, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v279 as u32), v256), splat(3u32 as u32)))), v258);
															v285 = (words1(v284)[first(&v272) & 7] as u32);
															v288 = (((v134.wrapping_add(((v285 as u64))) as u64)) as *const u32).read_unaligned();
															if ((v288.wrapping_shr(28u32 as u32) != 3u32)) {
																(v295, v296, v297, v298, v299, v300) = (v259, v260, v261, v262, v263, v264);
																break 'b51;
															} else {
																if v273 {
																	v304 = (words1(v256)[first(&v272) & 7] as u32);
																	v305 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v272, v131, v134, v304, v140);
																	if v305 {
																		v308 = (((v276 as u64)) as *const u32).read_unaligned();
																		v309 = bsl_r(v272, splat(v308 as u32), v259);
																		v310 = v308;
																		v315 = bsl_r(v272, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v310 as u32), v256), splat(3u32 as u32)))), v260);
																		v316 = (words1(v315)[first(&v272) & 7] as u32);
																		v318 = v134.wrapping_add(((v316 as u64)));
																		(((v318 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v261))[last(&v272)] as u32));
																		v323 = bsl_r(v272, add_r(v261, splat(((v288 & 268435455u32)) as u32)), v261);
																		(v295, v296, v297, v298, v299, v300) = (v309, v315, v323, v262, v263, v264);
																		break 'b51;
																	} else {
																		v325 = (((v276 as u64)) as *const u32).read_unaligned();
																		v326 = bsl_r(v272, splat(v325 as u32), v262);
																		v327 = v325;
																		v332 = bsl_r(v272, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v327 as u32), v256), splat(3u32 as u32)))), v263);
																		v333 = (words1(v332)[first(&v272) & 7] as u32);
																		v335 = v134.wrapping_add(((v333 as u64)));
																		(((v335 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v264))[last(&v272)] as u32));
																		v340 = bsl_r(v272, add_r(v264, splat(((v288 & 268435455u32)) as u32)), v264);
																		(v295, v296, v297, v298, v299, v300) = (v259, v260, v261, v326, v332, v340);
																		break 'b51;
																	}
																} else {
																	(v295, v296, v297, v298, v299, v300) = (v259, v260, v261, v262, v263, v264);
																	break 'b51;
																}
															}
														}
														v301 = bic_r(v272, v124);
														v302 = any(&v301);
														if v302 {
															v343 = bsl_r(v301, add_r(v256, splat(1u32 as u32)), v256);
															(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v301, v343, v278, v284, v295, v296, v297, v298, v299, v300);
															continue 'l41;
														} else {
															(v267, v268) = (v300, v297);
															break 'b46;
														}
													} else {
														(v267, v268) = (v264, v261);
														break 'b46;
													}
												} else {
													(v267, v268) = (v264, v261);
													break 'b46;
												}
											}
											if v126 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v267)[last(&v125)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v268)[last(&v125)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v354 = v252.wrapping_add(336u64);
												v355 = cat_w(v154, R([vdupq_n_u32(0); 1]));
												v356 = (((v354 as u64)) as *const u64).read_unaligned();
												(((v354 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v356 as u64), v355))[last(&v125)] as u64));
												return ;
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

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia75ea0b45f88f102(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ia095f48d55353918(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7a5fcb8aeece574(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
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
			v20 = i9ceb5744e9fa177a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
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

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7d2696f9da1d8c6(cx: Cx) {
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
	ic89ee8db7b8e0cfa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia838795fe488b94f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v96: R<1>;
	let mut v114: bool;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v148: bool;
	let mut v296: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v194: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v238: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v206: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v25 = 0u32;
	(v27, v28, v29, v30, v31, v32) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
	'l1: loop {
		(v34, v35, v36) = (v27, v28, v29);
		'l2: loop {
			'b7: {
				v37 = any(&v34);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(316u64 as u64)), v34);
					v44 = ceq_r(v43, splat(3u32 as u32));
					v45 = v44;
					v46 = and_r(v34, v45);
					v47 = add64(a0, splat64(324u64 as u64));
					v48 = lda_u32(v47, v46);
					v51 = and_r(v44, cne_r(v48, splat(0u32 as u32)));
					v52 = and_r(v34, v51);
					v53 = any(&v52);
					if v53 {
						'b12: {
							v56 = lda_u32(v47, v52);
							v57 = sub_r(v56, splat(1u32 as u32));
							v58 = add64(a0, splat64(184u64 as u64));
							v60 = lda_u32(add64(v58, splat64(44u64 as u64)), v52);
							v61 = add_r(v60, v57);
							v62 = lda_u64(v58, v52);
							v64 = lda_u64(add64(a0, splat64(344u64 as u64)), v52);
							v70 = lda_u32(add64(v62, add64(v64, cat_w(mul_r(splat(4u32 as u32), v57), R([vdupq_n_u32(0); 1])))), v52);
							sta_u32(v47, v52, v70);
							v73 = lda_u32(add64(a0, splat64(300u64 as u64)), v52);
							v74 = i3949c4e2bfbc3d8b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v52, a0, v58, v61, v73);
							v76 = cne_r(v74, splat((0i64 as i32) as u32));
							v77 = and_r(v52, v76);
							v78 = bic_r(v52, v77);
							v79 = bic_r(v78, v35);
							v80 = any(&v79);
							if v80 {
								v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v79);
								v86 = lda_u32(add64(a0, splat64(308u64 as u64)), v79);
								v87 = i23b368b24d0ff073(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v79, a0, v84, v86, v58, v61);
								v88 = v87;
								v89 = and_r(v79, v88);
								v90 = bsl_r(v89, v61, v36);
								v91 = orr_r(v35, v89);
								(v94, v95) = (v91, v90);
								break 'b12;
							} else {
								(v94, v95) = (v35, v36);
								break 'b12;
							}
						}
						v96 = bic_r(v52, v94);
						(v34, v35, v36) = (v96, v94, v95);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b14: {
				v39 = bic_r(v27, v35);
				v40 = any(&v39);
				if v40 {
					(v108, v109, v110, v111, v112, v113) = (v39, v30, v31, v32, v35, v36);
					'l13: loop {
						'b21: {
							v114 = any(&v108);
							if v114 {
								v119 = add64(a0, splat64(324u64 as u64));
								v120 = lda_u32(v119, v108);
								v121 = add64(a0, splat64(328u64 as u64));
								v122 = lda_u32(v121, v108);
								v124 = clt_r(v120, v122);
								v125 = and_r(v108, v124);
								v126 = any(&v125);
								if v126 {
									'b26: {
										v129 = add64(a0, splat64(316u64 as u64));
										v130 = lda_u32(v129, v125);
										v132 = ceq_r(v130, splat(1u32 as u32));
										v133 = and_r(v125, v132);
										v134 = bic_r(v125, v132);
										v135 = any(&v133);
										if v135 {
											v139 = lda_u64(add64(a0, splat64(184u64 as u64)), v133);
											v141 = lda_u32(add64(a0, splat64(320u64 as u64)), v133);
											v142 = lda_u32(v119, v133);
											v143 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v133, v139, 0u32, v141, v142);
											v144 = bsl_r(v133, v143, v109);
											v147 = v144;
											break 'b26;
										} else {
											v147 = v109;
											break 'b26;
										}
									}
									'b33: {
										v148 = any(&v134);
										if v148 {
											'b34: {
												v150 = lda_u32(v129, v134);
												v152 = ceq_r(v150, splat(4u32 as u32));
												v153 = and_r(v134, v152);
												v154 = bic_r(v134, v152);
												v155 = any(&v153);
												if v155 {
													v180 = lda_u32(v119, v153);
													v182 = lda_u64(add64(a0, splat64(184u64 as u64)), v153);
													v184 = lda_u32(add64(a0, splat64(336u64 as u64)), v153);
													v189 = lda_u32(add64(v182, cat_w(add_r(v184, mul_r(splat(4u32 as u32), v180)), R([vdupq_n_u32(0); 1]))), v153);
													v190 = bsl_r(v153, v189, v110);
													v193 = v190;
													break 'b34;
												} else {
													v193 = v110;
													break 'b34;
												}
											}
											'b44: {
												v194 = any(&v154);
												if v194 {
													'b46: {
														v196 = lda_u32(v129, v154);
														v198 = ceq_r(v196, splat(5u32 as u32));
														v199 = and_r(v154, v198);
														v200 = bic_r(v154, v198);
														v201 = any(&v199);
														if v201 {
															v208 = add64(a0, splat64(184u64 as u64));
															v210 = lda_u32(add64(v208, splat64(44u64 as u64)), v199);
															v212 = lda_u64(add64(v208, splat64(32u64 as u64)), v199);
															v214 = lda_u32(add64(a0, splat64(336u64 as u64)), v199);
															v216 = add64(v212, cat_w(v214, R([vdupq_n_u32(0); 1])));
															v217 = lda_u32(v119, v199);
															v218 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v199, v216, v217);
															v221 = bsl_r(v199, add_r(v210, (lo::<1, 2>(v218))), v111);
															v224 = v221;
															break 'b46;
														} else {
															v224 = v111;
															break 'b46;
														}
													}
													v225 = lda_u32(v119, v200);
													v226 = bsl_r(v200, v225, v224);
													v227 = bsl_r(v154, v226, v193);
													(v204, v205) = (v227, v226);
													break 'b44;
												} else {
													(v204, v205) = (v193, v111);
													break 'b44;
												}
											}
											v206 = bsl_r(v134, v204, v147);
											(v158, v159, v160) = (v206, v204, v205);
											break 'b33;
										} else {
											(v158, v159, v160) = (v147, v110, v111);
											break 'b33;
										}
									}
									'b41: {
										v161 = lda_u32(v119, v125);
										sta_u32(v119, v125, add_r(v161, splat(1u32 as u32)));
										v164 = add64(a0, splat64(184u64 as u64));
										v166 = lda_u32(add64(v164, splat64(44u64 as u64)), v125);
										v167 = clt_r(v158, v166);
										v168 = v167;
										v169 = bic_r(v125, v168);
										v171 = lda_u32(add64(v164, splat64(48u64 as u64)), v169);
										v174 = orr_r(v167, cge_r(v158, v171));
										v175 = and_r(v125, v174);
										v176 = bic_r(v125, v175);
										v177 = bic_r(v176, v112);
										v178 = any(&v177);
										if v178 {
											'b45: {
												v229 = lda_u32(v129, v177);
												v230 = ceq_r(v229, splat(0u32 as u32));
												v231 = v230;
												v232 = and_r(v177, v231);
												v233 = any(&v232);
												if v233 {
													v241 = lda_u32(add64(a0, splat64(332u64 as u64)), v232);
													v242 = i3949c4e2bfbc3d8b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v232, a0, v164, v158, v241);
													v244 = bsl_r(v232, cne_r(v242, splat((0i64 as i32) as u32)), v230);
													v247 = v244;
													break 'b45;
												} else {
													v247 = v230;
													break 'b45;
												}
											}
											'b49: {
												v248 = v247;
												v249 = and_r(v177, v248);
												v250 = any(&v249);
												if v250 {
													v252 = lda_u32(v121, v249);
													sta_u32(v119, v249, v252);
													v254 = orr_r(v175, v249);
													v257 = v254;
													break 'b49;
												} else {
													v257 = v175;
													break 'b49;
												}
											}
											v258 = bic_r(v177, v257);
											v259 = bic_r(v258, v112);
											v260 = any(&v259);
											if v260 {
												v263 = lda_u32(add64(a0, splat64(300u64 as u64)), v259);
												v264 = i3949c4e2bfbc3d8b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v259, a0, v164, v158, v263);
												v266 = cne_r(v264, splat((0i64 as i32) as u32));
												v267 = and_r(v259, v266);
												v268 = orr_r(v257, v267);
												v269 = bic_r(v259, v268);
												v270 = bic_r(v269, v112);
												v271 = any(&v270);
												if v271 {
													v275 = lda_u32(add64(a0, splat64(304u64 as u64)), v270);
													v277 = lda_u32(add64(a0, splat64(308u64 as u64)), v270);
													v278 = i23b368b24d0ff073(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v270, a0, v275, v277, v164, v158);
													v279 = v278;
													v280 = and_r(v270, v279);
													v281 = bsl_r(v280, v158, v113);
													v282 = orr_r(v112, v280);
													(v236, v237) = (v282, v281);
													break 'b41;
												} else {
													(v236, v237) = (v112, v113);
													break 'b41;
												}
											} else {
												(v236, v237) = (v112, v113);
												break 'b41;
											}
										} else {
											(v236, v237) = (v112, v113);
											break 'b41;
										}
									}
									v238 = bic_r(v125, v236);
									(v108, v109, v110, v111, v112, v113) = (v238, v158, v159, v160, v236, v237);
									continue 'l13;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
						v116 = bic_r(v39, v112);
						v117 = any(&v116);
						if v117 {
							v285 = add64(a0, splat64(312u64 as u64));
							v286 = lda_u32(v285, v116);
							v288 = ceq_r(v286, splat(4294967295u32 as u32));
							v289 = and_r(v116, v288);
							v290 = bsl_r(v289, splat(4294967295u32 as u32), v113);
							v291 = orr_r(v112, v289);
							v292 = bic_r(v116, v291);
							v293 = any(&v292);
							if v293 {
								v296 = lda_u32(v285, v292);
								ib5ffba421642ade2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v292, a0, v296);
								(v100, v101, v102, v103, v104) = (v291, v290, v109, v110, v111);
								break 'b14;
							} else {
								(v100, v101, v102, v103, v104) = (v291, v290, v109, v110, v111);
								break 'b14;
							}
						} else {
							(v100, v101, v102, v103, v104) = (v112, v113, v109, v110, v111);
							break 'b14;
						}
					}
				} else {
					(v100, v101, v102, v103, v104) = (v35, v36, v30, v31, v32);
					break 'b14;
				}
			}
			v105 = bic_r(v27, v100);
			v106 = any(&v105);
			if v106 {
				(v27, v28, v29, v30, v31, v32) = (v105, v100, v101, v102, v103, v104);
				continue 'l1;
			} else {
				return v101;
			}
		}
	}
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia85bc0da7133ab33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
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
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ib758a31e5dfe7def(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_grow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia867c0a3bcca229a(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v174: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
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
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v174 = if any(&v4) { v116.wrapping_add(1u32) } else { v116 };
						if v153 {
							if ((v174 < v23)) {
								v116 = v174;
								continue 'l31;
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
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89810df6425ae11(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ac521c9a03fd5b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v176: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v208: u32;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: u32;
	let mut v190: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<1>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v240: u64;
	let mut v241: bool;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v290: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v356: u64;
	let mut v357: R<2>;
	let mut v358: u64;
	let mut v361: u64;
	let mut v362: R<2>;
	let mut v363: u64;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v306: u32;
	let mut v307: bool;
	let mut v345: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v312: u32;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v320: u64;
	let mut v325: R<1>;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v342: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v167 = v165;
									v172 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v146), splat(3u32 as u32)))), v148);
									v173 = (words1(v172)[first(&v160) & 7] as u32);
									v176 = (((v136.wrapping_add(((v173 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v176.wrapping_shr(28u32 as u32) != 2u32)) {
										(v183, v184, v185) = (v149, v150, v151);
										break 'b23;
									} else {
										if v161 {
											v189 = (words1(v146)[first(&v160) & 7] as u32);
											v190 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v160, v133, v136, v189, v142);
											if v190 {
												v195 = bsl_r(v160, add_r(v149, splat(((v176 & 268435455u32)) as u32)), v149);
												(v183, v184, v185) = (v195, v150, v151);
												break 'b23;
											} else {
												v199 = bsl_r(v160, add_r(v150, splat(((v176 & 268435455u32)) as u32)), v150);
												v201 = bsl_r(v160, add_r(v151, splat(1u32 as u32)), v151);
												(v183, v184, v185) = (v149, v199, v201);
												break 'b23;
											}
										} else {
											(v183, v184, v185) = (v149, v150, v151);
											break 'b23;
										}
									}
								}
								v186 = bic_r(v160, v126);
								v187 = any(&v186);
								if v187 {
									v204 = bsl_r(v186, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v186, v204, v166, v172, v183, v184, v185);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v184, v183, v185);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b32: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b32;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b32;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v127) & 7] as u64);
						v231 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						if ((!v231)) {
							return ;
						} else {
							if v128 {
								v240 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 1])))[first(&v127) & 7] as u64);
								v241 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 7u32, v240);
								if ((!v241)) {
									return ;
								} else {
									if v128 {
										v248 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v248);
										v250 = (((v220 as u64)) as *const u32).read_unaligned();
										v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v250);
										v253 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v253);
										(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
										'l41: loop {
											'b46: {
												v267 = any(&v257);
												if v267 {
													v273 = clt_r(v258, splat(v138 as u32));
													v274 = and_r(v257, v273);
													v275 = any(&v274);
													if v275 {
														'b51: {
															v278 = v136.wrapping_add(324u64);
															v279 = (((v278 as u64)) as *const u32).read_unaligned();
															v280 = bsl_r(v274, splat(v279 as u32), v259);
															v281 = v279;
															v286 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v281 as u32), v258), splat(3u32 as u32)))), v260);
															v287 = (words1(v286)[first(&v274) & 7] as u32);
															v290 = (((v136.wrapping_add(((v287 as u64))) as u64)) as *const u32).read_unaligned();
															if ((v290.wrapping_shr(28u32 as u32) != 2u32)) {
																(v297, v298, v299, v300, v301, v302) = (v261, v262, v263, v264, v265, v266);
																break 'b51;
															} else {
																if v275 {
																	v306 = (words1(v258)[first(&v274) & 7] as u32);
																	v307 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v274, v133, v136, v306, v142);
																	if v307 {
																		v310 = (((v278 as u64)) as *const u32).read_unaligned();
																		v311 = bsl_r(v274, splat(v310 as u32), v261);
																		v312 = v310;
																		v317 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v312 as u32), v258), splat(3u32 as u32)))), v262);
																		v318 = (words1(v317)[first(&v274) & 7] as u32);
																		v320 = v136.wrapping_add(((v318 as u64)));
																		(((v320 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v263))[last(&v274)] as u32));
																		v325 = bsl_r(v274, add_r(v263, splat(((v290 & 268435455u32)) as u32)), v263);
																		(v297, v298, v299, v300, v301, v302) = (v311, v317, v325, v264, v265, v266);
																		break 'b51;
																	} else {
																		v327 = (((v278 as u64)) as *const u32).read_unaligned();
																		v328 = bsl_r(v274, splat(v327 as u32), v264);
																		v329 = v327;
																		v334 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v329 as u32), v258), splat(3u32 as u32)))), v265);
																		v335 = (words1(v334)[first(&v274) & 7] as u32);
																		v337 = v136.wrapping_add(((v335 as u64)));
																		(((v337 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v266))[last(&v274)] as u32));
																		v342 = bsl_r(v274, add_r(v266, splat(((v290 & 268435455u32)) as u32)), v266);
																		(v297, v298, v299, v300, v301, v302) = (v261, v262, v263, v328, v334, v342);
																		break 'b51;
																	}
																} else {
																	(v297, v298, v299, v300, v301, v302) = (v261, v262, v263, v264, v265, v266);
																	break 'b51;
																}
															}
														}
														v303 = bic_r(v274, v126);
														v304 = any(&v303);
														if v304 {
															v345 = bsl_r(v303, add_r(v258, splat(1u32 as u32)), v258);
															(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v303, v345, v280, v286, v297, v298, v299, v300, v301, v302);
															continue 'l41;
														} else {
															(v269, v270) = (v302, v299);
															break 'b46;
														}
													} else {
														(v269, v270) = (v266, v263);
														break 'b46;
													}
												} else {
													(v269, v270) = (v266, v263);
													break 'b46;
												}
											}
											if v128 {
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v269)[last(&v127)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
												(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v127)] as u32));
												(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
												v356 = v254.wrapping_add(336u64);
												v357 = cat_w(v156, R([vdupq_n_u32(0); 1]));
												v358 = (((v356 as u64)) as *const u64).read_unaligned();
												(((v356 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v358 as u64), v357))[last(&v127)] as u64));
												v361 = v254.wrapping_add(328u64);
												v362 = cat_w(v154, R([vdupq_n_u32(0); 1]));
												v363 = (((v361 as u64)) as *const u64).read_unaligned();
												(((v361 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v363 as u64), v362))[last(&v127)] as u64));
												return ;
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

