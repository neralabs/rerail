//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
pub(super) unsafe fn i7e42bc994ec2fe6f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v340: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v379: bool;
	let mut v431: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<4>;
	let mut v439: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v469: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v404: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: u64;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v515: R<4>;
	let mut v519: R<4>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v428: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v219: bool;
	let mut v530: bool;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v599: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v675: bool;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v690: R<4>;
	let mut v691: u64;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v699: R<4>;
	let mut v703: R<4>;
	let mut v711: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v657: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v725: bool;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: u64;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v846: bool;
	let mut v747: R<4>;
	let mut v751: R<4>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v762: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v871: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v767: R<2>;
	let mut v768: R<4>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v881: R<2>;
	let mut v787: R<4>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v814: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v905: R<2>;
	let mut v906: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v913: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v836: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = (l64(a0)[first(&v2)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = (l64(a3)[first(&v2)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v2);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v2);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v2, v52);
			v54 = bic_r(v2, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v94 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = i3979aeffc0c3bd15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v11 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v11 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b58: {
									v195 = fla(cx.fp as u64 + 11520, 352);
									v196 = fla(cx.fp as u64 + 22784, 352);
									v197 = (l64(a0)[first(&v150)] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										i7adaf1419b51ada0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla(cx.fp as u64 + 68096, 352);
										cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 68096), &v150, 352);
										break 'b58;
									} else {
										i1b77bcac01af8609(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla(cx.fp as u64 + 68096, 352);
										cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 68096), &v150, 352);
										break 'b58;
									}
								}
								cpyb((cx.fp as u64 + 11520), (cx.fp as u64 + 22784), &v150, 352);
								v212 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v195);
								(v214, v215, v216, v217, v218) = (v150, v212, v149, splat(0u32 as u32), v148);
								'l64: loop {
									'b74: {
										v219 = any(&v214);
										if v219 {
											v228 = cne_r(v215, splat(4294967295u32 as u32));
											v229 = and_r(v214, v228);
											v230 = any(&v229);
											if v230 {
												'b91: {
													v233 = and_r(v229, v154);
													v234 = any(&v233);
													if v234 {
														'b99: {
															v237 = cge_r(v215, v164);
															v238 = v237;
															v239 = bic_r(v233, v238);
															v240 = any(&v239);
															if v240 {
																v250 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v239, a0, v143, v215);
																v252 = bsl_r(v239, ceq_r(v250, R([vdupq_n_u32(0); 2])), v237);
																v255 = v252;
																break 'b99;
															} else {
																v255 = v237;
																break 'b99;
															}
														}
														v256 = bsl_r(v233, v255, v135);
														v243 = v256;
														break 'b91;
													} else {
														v243 = v135;
														break 'b91;
													}
												}
												'b110: {
													v244 = v243;
													v245 = and_r(v229, v244);
													v246 = bic_r(v229, v245);
													v247 = bic_r(v246, v216);
													v248 = any(&v247);
													if v248 {
														v258 = i1681ce9bb473be72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, a0, a1, v50, v94, v215);
														v260 = ceq_r(v258, R([vdupq_n_u32(0); 2]));
														v261 = and_r(v247, v260);
														v262 = orr_r(v245, v261);
														v263 = bic_r(v247, v262);
														v264 = bic_r(v263, v216);
														v265 = any(&v264);
														if v265 {
															'b126: {
																v274 = cne_r(v166, splat(4294967295u32 as u32));
																v275 = v274;
																v276 = and_r(v264, v275);
																v277 = any(&v276);
																if v277 {
																	v280 = lda_u64(v42, v276);
																	v281 = i6c35d0669e25cfeb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v276, a0, v280, v96, v50, v166, v94, v215, v194);
																	v283 = bsl_r(v276, ceq_r(v281, R([vdupq_n_u32(0); 2])), v274);
																	v286 = v283;
																	break 'b126;
																} else {
																	v286 = v274;
																	break 'b126;
																}
															}
															v287 = v286;
															v288 = and_r(v264, v287);
															v289 = orr_r(v262, v288);
															v290 = bic_r(v264, v289);
															v291 = bic_r(v290, v216);
															v292 = any(&v291);
															if v292 {
																v294 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v291, a0, a1, v215, splat((1i64 as i32) as u32), a3, a4, v217);
																v295 = bsl_r(v291, v294, v217);
																if a2 {
																	v298 = bsl_r(v291, v294, v218);
																	v299 = orr_r(v216, v291);
																	(v268, v269, v270) = (v299, v295, v298);
																	break 'b110;
																} else {
																	(v268, v269, v270) = (v216, v295, v218);
																	break 'b110;
																}
															} else {
																(v268, v269, v270) = (v216, v217, v218);
																break 'b110;
															}
														} else {
															(v268, v269, v270) = (v216, v217, v218);
															break 'b110;
														}
													} else {
														(v268, v269, v270) = (v216, v217, v218);
														break 'b110;
													}
												}
												v271 = bic_r(v229, v268);
												v272 = any(&v271);
												if v272 {
													v302 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v271, v195);
													v303 = bsl_r(v271, v302, v215);
													(v214, v215, v216, v217, v218) = (v271, v303, v268, v269, v270);
													continue 'l64;
												} else {
													(v221, v222, v223) = (v268, v269, v270);
													break 'b74;
												}
											} else {
												(v221, v222, v223) = (v216, v217, v218);
												break 'b74;
											}
										} else {
											(v221, v222, v223) = (v216, v217, v218);
											break 'b74;
										}
									}
									v224 = bic_r(v150, v221);
									v225 = any(&v224);
									if v225 {
										'b102: {
											v307 = cne_r(v166, splat(4294967295u32 as u32));
											v308 = and_r(v224, v307);
											v309 = bic_r(v224, v307);
											v310 = any(&v308);
											if v310 {
												v313 = i3979aeffc0c3bd15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v308, a0, a1, v166, a2, a3, a4, v222);
												v316 = v313;
												break 'b102;
											} else {
												v316 = splat(v11 as u32);
												break 'b102;
											}
										}
										v318 = bsl_r(v224, bsl_r(v309, v222, v316), v223);
										v319 = orr_r(v221, v224);
										(v104, v105, v106) = (v319, v318, v222);
										break 'b10;
									} else {
										(v104, v105, v106) = (v221, v223, v222);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v321 = lda_u64(v42, v107);
						v322 = add64(a0, splat64(208u64 as u64));
						v323 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v107, v321, v322, v50);
						v325 = cne_r(v323, splat(4294967295u32 as u32));
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla(cx.fp as u64 + 35328, 48);
							cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v326, 48);
							v332 = fla(cx.fp as u64 + 35336, 48);
							v333 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
							v335 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v323));
							v338 = lda_u32(add64(v333, cat_w(v335, R([vdupq_n_u32(0); 2]))), v326);
							cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v326, 48);
							v340 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v340, cat_w(add_r(v335, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v326);
							v346 = cge_r(v338, v344);
							v347 = and_r(v326, v346);
							v348 = bsl_r(v347, splat(0u32 as u32), v105);
							v349 = orr_r(v104, v347);
							v350 = bic_r(v326, v349);
							v351 = any(&v350);
							if v351 {
								v360 = fla(cx.fp as u64 + 40960, 48);
								cpy(at((cx.fp as u64 + 40960), iota(0), 48), l64(v322), &v350, 48);
								v362 = ld_u64(((cx.fp as u64 + 40960)) as *const u8, iota(0), 48);
								v363 = fla(cx.fp as u64 + 40984, 48);
								v364 = ld_u32(((cx.fp as u64 + 40984)) as *const u8, iota(0), 48);
								v369 = lda_u32(add64(v362, mul64(cat_w(add_r(v364, v323), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v350);
								v370 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v350, a0, v369);
								(v373, v374, v375, v376, v377, v378) = (v350, v338, v349, splat(v27 as u32), v106, v348);
								'l28: loop {
									'b40: {
										v379 = any(&v373);
										if v379 {
											v389 = clt_r(v374, v344);
											v390 = and_r(v373, v389);
											v391 = any(&v390);
											if v391 {
												'b53: {
													v394 = if2d48ed40c442649(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v390, a0, a1, v370, v374);
													v396 = ceq_r(v394, R([vdupq_n_u32(0); 2]));
													v397 = and_r(v390, v396);
													v398 = bic_r(v390, v397);
													v399 = bic_r(v398, v375);
													v400 = any(&v399);
													if v400 {
														v404 = lda_u64(add64(v370, splat64(600u64 as u64)), v399);
														v410 = lda_u32(add64(v370, add64(v404, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 2])))), v399);
														v411 = bsl_r(v399, v410, v376);
														v412 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v399, a0, a1, v374, v411, a3, a4, v377);
														v413 = bsl_r(v399, v412, v377);
														if a2 {
															v423 = bsl_r(v399, v412, v378);
															v424 = orr_r(v375, v399);
															(v416, v417, v418, v419) = (v424, v411, v413, v423);
															break 'b53;
														} else {
															(v416, v417, v418, v419) = (v375, v411, v413, v378);
															break 'b53;
														}
													} else {
														(v416, v417, v418, v419) = (v375, v376, v377, v378);
														break 'b53;
													}
												}
												v420 = bic_r(v390, v416);
												v421 = any(&v420);
												if v421 {
													v428 = bsl_r(v420, add_r(v374, splat(1u32 as u32)), v374);
													(v373, v374, v375, v376, v377, v378) = (v420, v428, v416, v417, v418, v419);
													continue 'l28;
												} else {
													(v381, v382, v383) = (v416, v418, v419);
													break 'b40;
												}
											} else {
												(v381, v382, v383) = (v375, v377, v378);
												break 'b40;
											}
										} else {
											(v381, v382, v383) = (v375, v377, v378);
											break 'b40;
										}
									}
									v384 = bic_r(v350, v381);
									v385 = bsl_r(v384, v382, v383);
									v386 = orr_r(v381, v384);
									(v354, v355, v356) = (v386, v385, v382);
									break 'b25;
								}
							} else {
								(v354, v355, v356) = (v349, v348, v106);
								break 'b25;
							}
						} else {
							(v354, v355, v356) = (v104, v105, v106);
							break 'b25;
						}
					}
					v357 = bic_r(v107, v354);
					v358 = any(&v357);
					if v358 {
						v431 = fla(cx.fp as u64 + 35328, 48);
						cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v357, 48);
						v433 = fla(cx.fp as u64 + 35360, 48);
						v434 = ld_u32(((cx.fp as u64 + 35360)) as *const u8, iota(0), 48);
						v435 = cle_r(v434, splat(1u32 as u32));
						v436 = v435;
						v437 = bic_r(v357, v436);
						v438 = fla(cx.fp as u64 + 35364, 48);
						v439 = ld_u32(((cx.fp as u64 + 35364)) as *const u8, iota(0), 48);
						v443 = ceq_r(orr_r(v435, ceq_r(v439, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v444 = and_r(v357, v443);
						v445 = bsl_r(v444, splat(0u32 as u32), v355);
						v446 = orr_r(v354, v444);
						v447 = bic_r(v357, v446);
						v448 = any(&v447);
						if v448 {
							'b48: {
								v451 = lda_u64(v42, v447);
								v452 = mul_r(splat(8u32 as u32), v50);
								v458 = lda_u32(add64(v451, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v447);
								v459 = lda_u64(v42, v447);
								v465 = lda_u32(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v447);
								v466 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0, v458);
								v467 = lda_u64(v44, v447);
								v469 = lda_u32(add64(v467, v63), v447);
								v473 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v469.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v474 = bic_r(v447, v473);
								v476 = bsl_r(v474, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v477 = i583a4d408ae67429(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0);
								v478 = v476;
								v479 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v478, v477);
								v480 = sub_r(R([vdupq_n_u32(0); 2]), v478);
								v481 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v480, v477);
								v483 = ceq_r(v465, splat(4294967295u32 as u32));
								v484 = and_r(v447, v483);
								v485 = any(&v484);
								if v485 {
									v488 = ceq_r(v458, splat(4294967295u32 as u32));
									v491 = orr_r(v488, ceq_r(v481, R([vdupq_n_u32(0); 2])));
									v492 = and_r(v484, v491);
									v493 = bsl_r(v492, splat(0u32 as u32), v445);
									v494 = orr_r(v446, v492);
									v495 = bic_r(v484, v494);
									v496 = any(&v495);
									if v496 {
										'b61: {
											v505 = fla(cx.fp as u64 + 11776, 352);
											v506 = fla(cx.fp as u64 + 23040, 352);
											v507 = (l64(a0)[first(&v495)] as u64);
											v509 = eq64(a0, splat64(v507 as u64));
											v510 = bic_r(v495, v509);
											v511 = any(&v510);
											if v511 {
												i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, a0, v458);
												v515 = fla(cx.fp as u64 + 52736, 352);
												cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 52736), &v495, 352);
												break 'b61;
											} else {
												i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v507, v458);
												v519 = fla(cx.fp as u64 + 52736, 352);
												cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 52736), &v495, 352);
												break 'b61;
											}
										}
										cpyb((cx.fp as u64 + 11776), (cx.fp as u64 + 23040), &v495, 352);
										v523 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v505);
										(v525, v526, v527, v528, v529) = (v495, v523, v494, v356, v493);
										'l65: loop {
											'b77: {
												v530 = any(&v525);
												if v530 {
													v540 = cne_r(v526, splat(4294967295u32 as u32));
													v541 = and_r(v525, v540);
													v542 = any(&v541);
													if v542 {
														'b94: {
															v545 = i1681ce9bb473be72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v541, a0, a1, v50, v458, v526);
															v546 = ceq_r(v545, R([vdupq_n_u32(0); 2]));
															v547 = v546;
															v548 = bic_r(v541, v547);
															v549 = any(&v548);
															if v549 {
																v552 = ia21f3c7de3466447(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, a1, v50, v526, (-1i64 as i32));
																v554 = bsl_r(v548, ceq_r(v552, R([vdupq_n_u32(0); 2])), v546);
																v557 = v554;
																break 'b94;
															} else {
																v557 = v546;
																break 'b94;
															}
														}
														'b113: {
															v558 = v557;
															v559 = and_r(v541, v558);
															v560 = bic_r(v541, v559);
															v561 = bic_r(v560, v527);
															v562 = any(&v561);
															if v562 {
																v564 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v561, a0, a1, v526, v480, a3, a4, v528);
																v565 = bsl_r(v561, v564, v528);
																if a2 {
																	v574 = bsl_r(v561, v564, v529);
																	v575 = orr_r(v527, v561);
																	(v568, v569, v570) = (v575, v565, v574);
																	break 'b113;
																} else {
																	(v568, v569, v570) = (v527, v565, v529);
																	break 'b113;
																}
															} else {
																(v568, v569, v570) = (v527, v528, v529);
																break 'b113;
															}
														}
														v571 = bic_r(v541, v568);
														v572 = any(&v571);
														if v572 {
															v578 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, v505);
															v579 = bsl_r(v571, v578, v526);
															(v525, v526, v527, v528, v529) = (v571, v579, v568, v569, v570);
															continue 'l65;
														} else {
															(v532, v533, v534) = (v568, v569, v570);
															break 'b77;
														}
													} else {
														(v532, v533, v534) = (v527, v528, v529);
														break 'b77;
													}
												} else {
													(v532, v533, v534) = (v527, v528, v529);
													break 'b77;
												}
											}
											v535 = bic_r(v495, v532);
											v536 = bsl_r(v535, v533, v534);
											v537 = orr_r(v532, v535);
											(v499, v500, v501) = (v537, v533, v536);
											break 'b48;
										}
									} else {
										(v499, v500, v501) = (v494, v356, v493);
										break 'b48;
									}
								} else {
									(v499, v500, v501) = (v446, v356, v445);
									break 'b48;
								}
							}
							v502 = bic_r(v447, v499);
							v503 = any(&v502);
							if v503 {
								'b66: {
									v582 = v479;
									v583 = and_r(v502, v582);
									v584 = bic_r(v502, v582);
									v585 = any(&v583);
									if v585 {
										v588 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, v465);
										v591 = v588;
										break 'b66;
									} else {
										v591 = splat(v11 as u32);
										break 'b66;
									}
								}
								v592 = bsl_r(v584, v466, v591);
								(v594, v595, v596, v597, v598) = (v502, v466, v499, v500, v501);
								'l71: loop {
									'b88: {
										v599 = any(&v594);
										if v599 {
											v608 = clt_r(v595, v592);
											v609 = and_r(v594, v608);
											v610 = any(&v609);
											if v610 {
												'b105: {
													v613 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v609, a0, v465, v595);
													v614 = ceq_r(v613, R([vdupq_n_u32(0); 2]));
													v615 = v614;
													v616 = bic_r(v609, v615);
													v617 = any(&v616);
													if v617 {
														v620 = i1681ce9bb473be72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v616, a0, a1, v50, v465, v595);
														v622 = bsl_r(v616, ceq_r(v620, R([vdupq_n_u32(0); 2])), v614);
														v625 = v622;
														break 'b105;
													} else {
														v625 = v614;
														break 'b105;
													}
												}
												'b123: {
													v626 = v625;
													v627 = bic_r(v609, v626);
													v628 = any(&v627);
													if v628 {
														v630 = ia21f3c7de3466447(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v627, a0, a1, v50, v595, (1i64 as i32));
														v632 = bsl_r(v627, ceq_r(v630, R([vdupq_n_u32(0); 2])), v625);
														v635 = v632;
														break 'b123;
													} else {
														v635 = v625;
														break 'b123;
													}
												}
												'b136: {
													v636 = v635;
													v637 = and_r(v609, v636);
													v638 = bic_r(v609, v637);
													v639 = bic_r(v638, v596);
													v640 = any(&v639);
													if v640 {
														v642 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v639, a0, a1, v595, v478, a3, a4, v597);
														v643 = bsl_r(v639, v642, v597);
														if a2 {
															v652 = bsl_r(v639, v642, v598);
															v653 = orr_r(v596, v639);
															(v646, v647, v648) = (v653, v643, v652);
															break 'b136;
														} else {
															(v646, v647, v648) = (v596, v643, v598);
															break 'b136;
														}
													} else {
														(v646, v647, v648) = (v596, v597, v598);
														break 'b136;
													}
												}
												v649 = bic_r(v609, v646);
												v650 = any(&v649);
												if v650 {
													v657 = bsl_r(v649, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595, v596, v597, v598) = (v649, v657, v646, v647, v648);
													continue 'l71;
												} else {
													(v601, v602, v603) = (v646, v647, v648);
													break 'b88;
												}
											} else {
												(v601, v602, v603) = (v596, v597, v598);
												break 'b88;
											}
										} else {
											(v601, v602, v603) = (v596, v597, v598);
											break 'b88;
										}
									}
									v604 = bic_r(v502, v601);
									v605 = any(&v604);
									if v605 {
										v660 = ceq_r(v458, splat(4294967295u32 as u32));
										v663 = orr_r(v660, ceq_r(v481, R([vdupq_n_u32(0); 2])));
										v664 = and_r(v604, v663);
										v665 = bsl_r(v664, v602, v603);
										v666 = orr_r(v601, v664);
										v667 = bic_r(v604, v666);
										v668 = any(&v667);
										if v668 {
											(v673, v674) = (v667, v465);
											'l116: loop {
												'b131: {
													v675 = any(&v673);
													if v675 {
														v682 = cne_r(v674, splat(4294967295u32 as u32));
														v685 = and_r(v682, cne_r(v674, v458));
														v686 = and_r(v673, v685);
														v687 = any(&v686);
														if v687 {
															'b145: {
																v690 = fla(cx.fp as u64 + 12032, 80);
																v691 = (l64(a0)[first(&v686)] as u64);
																v693 = eq64(a0, splat64(v691 as u64));
																v694 = bic_r(v686, v693);
																v695 = any(&v694);
																if v695 {
																	i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, a0, v674);
																	v699 = fla(cx.fp as u64 + 44032, 80);
																	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 44032), &v686, 80);
																	break 'b145;
																} else {
																	i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, v691, v674);
																	v703 = fla(cx.fp as u64 + 44032, 80);
																	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 44032), &v686, 80);
																	break 'b145;
																}
															}
															v707 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v708 = bsl_r(v686, v707, v674);
															v709 = bic_r(v686, v666);
															(v673, v674) = (v709, v708);
															continue 'l116;
														} else {
															break 'b131;
														}
													} else {
														break 'b131;
													}
												}
												'b147: {
													v678 = ceq_r(v674, v458);
													v679 = and_r(v667, v678);
													v680 = any(&v679);
													if v680 {
														v711 = bsl_r(v679, v465, v674);
														(v720, v721, v722, v723, v724) = (v679, v711, v666, v602, v665);
														'l146: loop {
															'b154: {
																v725 = any(&v720);
																if v725 {
																	v732 = cne_r(v721, v458);
																	v733 = and_r(v720, v732);
																	v734 = any(&v733);
																	if v734 {
																		'b160: {
																			v737 = fla(cx.fp as u64 + 12032, 80);
																			v738 = fla(cx.fp as u64 + 14592, 80);
																			v739 = (l64(a0)[first(&v733)] as u64);
																			v741 = eq64(a0, splat64(v739 as u64));
																			v742 = bic_r(v733, v741);
																			v743 = any(&v742);
																			if v743 {
																				i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, a0, v721);
																				v747 = fla(cx.fp as u64 + 44032, 80);
																				cpyb((cx.fp as u64 + 14592), (cx.fp as u64 + 44032), &v733, 80);
																				break 'b160;
																			} else {
																				i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v739, v721);
																				v751 = fla(cx.fp as u64 + 44032, 80);
																				cpyb((cx.fp as u64 + 14592), (cx.fp as u64 + 44032), &v733, 80);
																				break 'b160;
																			}
																		}
																		cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 14592), &v733, 80);
																		v755 = ibc852f9b5eb8fcc1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v737);
																		(v757, v758, v759, v760, v761) = (v733, splat(0u32 as u32), v722, v723, v724);
																		'l164: loop {
																			'b172: {
																				v762 = any(&v757);
																				if v762 {
																					v773 = clt_r(v758, v755);
																					v774 = and_r(v757, v773);
																					v775 = any(&v774);
																					if v775 {
																						'b178: {
																							v778 = ie9e521f234a9be0b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v774, a0, v737, v758);
																							v779 = ceq_r(v778, splat(4294967295u32 as u32));
																							v781 = orr_r(v779, cge_r(v778, v466));
																							v782 = v781;
																							v783 = bic_r(v774, v782);
																							v784 = any(&v783);
																							if v784 {
																								v787 = fla(cx.fp as u64 + 12084, 80);
																								v788 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																								v789 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v783, a0, v788, v778);
																								v791 = bsl_r(v783, ceq_r(v789, R([vdupq_n_u32(0); 2])), v781);
																								v794 = v791;
																								break 'b178;
																							} else {
																								v794 = v781;
																								break 'b178;
																							}
																						}
																						'b184: {
																							v795 = v794;
																							v796 = bic_r(v774, v795);
																							v797 = any(&v796);
																							if v797 {
																								v799 = i1681ce9bb473be72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, v50, v458, v778);
																								v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 2])), v794);
																								v804 = v801;
																								break 'b184;
																							} else {
																								v804 = v794;
																								break 'b184;
																							}
																						}
																						'b192: {
																							v805 = v804;
																							v806 = bic_r(v774, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = ia21f3c7de3466447(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, a1, v50, v778, (-1i64 as i32));
																								v811 = bsl_r(v806, ceq_r(v809, R([vdupq_n_u32(0); 2])), v804);
																								v814 = v811;
																								break 'b192;
																							} else {
																								v814 = v804;
																								break 'b192;
																							}
																						}
																						'b199: {
																							v815 = v814;
																							v816 = and_r(v774, v815);
																							v817 = bic_r(v774, v816);
																							v818 = bic_r(v817, v759);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, v778, v480, a3, a4, v760);
																								v822 = bsl_r(v818, v821, v760);
																								if a2 {
																									v831 = bsl_r(v818, v821, v761);
																									v832 = orr_r(v759, v818);
																									(v825, v826, v827) = (v832, v822, v831);
																									break 'b199;
																								} else {
																									(v825, v826, v827) = (v759, v822, v761);
																									break 'b199;
																								}
																							} else {
																								(v825, v826, v827) = (v759, v760, v761);
																								break 'b199;
																							}
																						}
																						v828 = bic_r(v774, v825);
																						v829 = any(&v828);
																						if v829 {
																							v836 = bsl_r(v828, add_r(v758, splat(1u32 as u32)), v758);
																							(v757, v758, v759, v760, v761) = (v828, v836, v825, v826, v827);
																							continue 'l164;
																						} else {
																							(v764, v765, v766) = (v825, v826, v827);
																							break 'b172;
																						}
																					} else {
																						(v764, v765, v766) = (v759, v760, v761);
																						break 'b172;
																					}
																				} else {
																					(v764, v765, v766) = (v759, v760, v761);
																					break 'b172;
																				}
																			}
																			v767 = bic_r(v733, v764);
																			v768 = fla(cx.fp as u64 + 12084, 80);
																			v769 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																			v770 = bsl_r(v767, v769, v721);
																			(v720, v721, v722, v723, v724) = (v767, v770, v764, v765, v766);
																			continue 'l146;
																		}
																	} else {
																		break 'b154;
																	}
																} else {
																	break 'b154;
																}
															}
															v727 = bic_r(v679, v722);
															v728 = bsl_r(v727, v723, v724);
															v729 = orr_r(v722, v727);
															(v714, v715, v716) = (v729, v723, v728);
															break 'b147;
														}
													} else {
														(v714, v715, v716) = (v666, v602, v665);
														break 'b147;
													}
												}
												v717 = bic_r(v667, v714);
												v718 = any(&v717);
												if v718 {
													(v841, v842, v843, v844, v845) = (v717, splat(0u32 as u32), v714, v715, v716);
													'l155: loop {
														'b163: {
															v846 = any(&v841);
															if v846 {
																v855 = clt_r(v842, v466);
																v856 = and_r(v841, v855);
																v857 = any(&v856);
																if v857 {
																	'b169: {
																		v860 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v856, a0, v458, v842);
																		v861 = ceq_r(v860, R([vdupq_n_u32(0); 2]));
																		v862 = v861;
																		v863 = bic_r(v856, v862);
																		v864 = any(&v863);
																		if v864 {
																			v867 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v863, a0, v465, v842);
																			v868 = bsl_r(v863, v867, v861);
																			v871 = v868;
																			break 'b169;
																		} else {
																			v871 = v861;
																			break 'b169;
																		}
																	}
																	'b177: {
																		v872 = v871;
																		v873 = bic_r(v856, v872);
																		v874 = any(&v873);
																		if v874 {
																			v876 = i1681ce9bb473be72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v873, a0, a1, v50, v458, v842);
																			v878 = bsl_r(v873, ceq_r(v876, R([vdupq_n_u32(0); 2])), v871);
																			v881 = v878;
																			break 'b177;
																		} else {
																			v881 = v871;
																			break 'b177;
																		}
																	}
																	'b183: {
																		v882 = v881;
																		v883 = bic_r(v856, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = ia21f3c7de3466447(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v883, a0, a1, v50, v842, (-1i64 as i32));
																			v888 = bsl_r(v883, ceq_r(v886, R([vdupq_n_u32(0); 2])), v881);
																			v891 = v888;
																			break 'b183;
																		} else {
																			v891 = v881;
																			break 'b183;
																		}
																	}
																	'b191: {
																		v892 = v891;
																		v893 = and_r(v856, v892);
																		v894 = bic_r(v856, v893);
																		v895 = bic_r(v894, v843);
																		v896 = any(&v895);
																		if v896 {
																			v898 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v895, a0, a1, v842, v480, a3, a4, v844);
																			v899 = bsl_r(v895, v898, v844);
																			if a2 {
																				v908 = bsl_r(v895, v898, v845);
																				v909 = orr_r(v843, v895);
																				(v902, v903, v904) = (v909, v899, v908);
																				break 'b191;
																			} else {
																				(v902, v903, v904) = (v843, v899, v845);
																				break 'b191;
																			}
																		} else {
																			(v902, v903, v904) = (v843, v844, v845);
																			break 'b191;
																		}
																	}
																	v905 = bic_r(v856, v902);
																	v906 = any(&v905);
																	if v906 {
																		v913 = bsl_r(v905, add_r(v842, splat(1u32 as u32)), v842);
																		(v841, v842, v843, v844, v845) = (v905, v913, v902, v903, v904);
																		continue 'l155;
																	} else {
																		(v848, v849, v850) = (v902, v903, v904);
																		break 'b163;
																	}
																} else {
																	(v848, v849, v850) = (v843, v844, v845);
																	break 'b163;
																}
															} else {
																(v848, v849, v850) = (v843, v844, v845);
																break 'b163;
															}
														}
														v851 = bic_r(v717, v848);
														v852 = bsl_r(v851, v849, v850);
														v59 = v852;
														break 'b5;
													}
												} else {
													v59 = v716;
													break 'b5;
												}
											}
										} else {
											v59 = v665;
											break 'b5;
										}
									} else {
										v59 = v603;
										break 'b5;
									}
								}
							} else {
								v59 = v501;
								break 'b5;
							}
						} else {
							v59 = v445;
							break 'b5;
						}
					} else {
						v59 = v355;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i916ddaa9dbe8f007(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `rl_head`, called.
pub(super) unsafe fn i7e4d62c3db61ef72(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `wv_px_first`, called.
pub(super) unsafe fn i7e694d076d2cea0a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v25: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v67: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v79: bool;
	let mut v77: bool;
	let mut v115: u32;
	let mut v80: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v84: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v97: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v109: bool;
	let mut v107: bool;
	let mut v110: bool;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		if ((0u32 <= a3)) {
			(v20, v21, v22, v23, v24, v25) = (v4, 0u32, v12, v12, v17, v13);
			'l3: loop {
				'b9: {
					v27 = (((base_on(&v20, (a0.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
					v32 = (((base_on(&v20, (a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = if any(&v20) { v32 } else { v22 };
					v35 = (((base_on(&v20, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v40 = (((base_on(&v20, (a0.wrapping_add(((v35.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v41 = if any(&v20) { v40 } else { v23 };
					v45 = (((base_on(&v20, (a0.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v46 = any(&v20);
					if v46 {
						'b12: {
							v67 = (1u32 < v45);
							if v67 {
								'b15: {
									v70 = (v21 < a3);
									if v70 {
										v79 = v70;
										break 'b15;
									} else {
										v77 = if any(&v20) { ((1u32 < a4)) } else { v70 };
										v79 = v77;
										break 'b15;
									}
								}
								v80 = if any(&v20) { v79 } else { v67 };
								v73 = v80;
								break 'b12;
							} else {
								v73 = v67;
								break 'b12;
							}
						}
						if v73 {
							(v55, v56, v57, v58) = (v20, 1u32, v24, v25);
							'l20: loop {
								'b25: {
									v59 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, a0, a1, a2, v21, v56);
									if ((v59 == a5)) {
										v84 = if any(&v55) { false } else { v57 };
										v85 = orr_r(v58, v55);
										(v88, v89) = (v85, v84);
										break 'b25;
									} else {
										(v88, v89) = (v58, v57);
										break 'b25;
									}
								}
								v90 = bic_r(v55, v88);
								v91 = any(&v90);
								if v91 {
									v94 = if any(&v90) { v56.wrapping_add(1u32) } else { v56 };
									if v91 {
										'b34: {
											v97 = (v94 < v45);
											if v97 {
												'b35: {
													v100 = (v21 < a3);
													if v100 {
														v109 = v100;
														break 'b35;
													} else {
														v107 = if any(&v90) { ((v94 < a4)) } else { v100 };
														v109 = v107;
														break 'b35;
													}
												}
												v110 = if any(&v90) { v109 } else { v97 };
												v103 = v110;
												break 'b34;
											} else {
												v103 = v97;
												break 'b34;
											}
										}
										if v103 {
											(v55, v56, v57, v58) = (v90, v94, v89, v88);
											continue 'l20;
										} else {
											(v62, v63) = (v88, v89);
											break 'b9;
										}
									} else {
										(v62, v63) = (v88, v89);
										break 'b9;
									}
								} else {
									(v62, v63) = (v88, v89);
									break 'b9;
								}
							}
						} else {
							(v62, v63) = (v25, v24);
							break 'b9;
						}
					} else {
						(v62, v63) = (v25, v24);
						break 'b9;
					}
				}
				v64 = bic_r(v20, v62);
				v65 = any(&v64);
				if v65 {
					v115 = if any(&v64) { v21.wrapping_add(1u32) } else { v21 };
					if v65 {
						if ((v115 <= a3)) {
							(v20, v21, v22, v23, v24, v25) = (v64, v115, v33, v41, v63, v62);
							continue 'l3;
						} else {
							(v48, v49) = (v62, v63);
							break 'b4;
						}
					} else {
						(v48, v49) = (v62, v63);
						break 'b4;
					}
				} else {
					(v48, v49) = (v62, v63);
					break 'b4;
				}
			}
		} else {
			(v48, v49) = (v13, v17);
			break 'b4;
		}
	}
	v50 = bic_r(v4, v48);
	return (if any(&v50) { true } else { v49 });
}

/// `wv_live`, called.
pub(super) unsafe fn i7e6b88906ff912c5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = ia50baa7c7a2938de(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = ia50baa7c7a2938de(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla(cx.fp as u64 + 768, 8);
										{ let i = words2(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i69d5633004154fc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla(cx.fp as u64 + 1024, 24);
											v134 = i0767094c5c7d7c45(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i7c462b4a3d21fb7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i7ea81a4b7349b62d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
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
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v224: R<4>;
	let mut v228: u64;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v312: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v459: u32;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v371: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v379: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v502: R<2>;
	let mut v508: R<2>;
	let mut v514: R<2>;
	let mut v520: R<2>;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v549: R<4>;
	let mut v551: R<4>;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v403: u32;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v381: R<2>;
	let mut v383: u32;
	let mut v385: R<4>;
	let mut v390: R<4>;
	let mut v391: i32;
	let mut v395: R<2>;
	let mut v420: bool;
	let mut v416: R<2>;
	let mut v562: R<2>;
	let mut v564: R<4>;
	let mut v569: R<2>;
	let mut v575: R<2>;
	let mut v592: R<2>;
	let mut v596: R<2>;
	let mut v597: R<4>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v411: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v580: u32;
	let mut v581: u64;
	let mut v582: R<4>;
	let mut v584: R<2>;
	let mut v602: bool;
	let mut v440: u32;
	let mut v441: R<4>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v422: R<2>;
	let mut v425: R<4>;
	let mut v590: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v448: R<2>;
	let mut v614: u32;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v644: R<2>;
	let mut v646: R<4>;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v658: u32;
	let mut v659: u64;
	let mut v660: R<4>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v675: u32;
	let mut v676: u64;
	let mut v677: u32;
	let mut v678: u64;
	let mut v680: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
				v175 = i59f8a4793265644b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = fla(cx.fp as u64 + 25088, 48);
						v214 = splat(if ((v208 == v208)) { u32::MAX } else { 0 });
						v215 = bic_r(v187, v214);
						v217 = splat(if ((v211 == v211)) { u32::MAX } else { 0 });
						v218 = bic_r(v187, v217);
						v219 = orr_r(v215, v218);
						v220 = any(&v219);
						if v220 {
							if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, splat64(v208 as u64), splat64(v211 as u64), 5u32, v173, 2u32);
							v224 = fla(cx.fp as u64 + 35840, 48);
							cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 35840), &v187, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v228 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v228 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 25088), &v187, 48);
						v233 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v235 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v238 = add_r(add_r(splat(v235 as u32), mul_r(splat(128u32 as u32), v233)), splat(8u32 as u32));
						v241 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v238), 1);
						v242 = cne_r(v241, splat(0u32 as u32));
						v243 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
						v245 = cne_r(v243, splat(4294967295u32 as u32));
						v246 = and_r(v187, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i3dc18efeaa62678a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v246, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v171, v173);
							v251 = ceq_r(v249, splat(4294967295u32 as u32));
							v252 = and_r(v246, v251);
							v253 = orr_r(v186, v252);
							v254 = bic_r(v246, v253);
							v255 = any(&v254);
							if v255 {
								'b28: {
									v262 = mul_r(splat(4u32 as u32), v249);
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(2u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v265), 1);
									v269 = cat_w(v268, R([vdupq_n_u32(0); 2]));
									v272 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(1u32 as u32))));
									v275 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v272), 1);
									v278 = add64(v269, sx64(v275));
									v279 = cne_r(v200, splat(268435455u32 as u32));
									v282 = and_r(v279, cne_r(v200, splat(268435454u32 as u32)));
									v283 = and_r(v254, v282);
									v284 = any(&v283);
									if v284 {
										v287 = add_r(splat(5u32 as u32), v175);
										v291 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v283, v287), 4);
										v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v283, v76, v291);
										(v310, v311) = (v283, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v312 = any(&v310);
												if v312 {
													v320 = clt_r(v311, v204);
													v321 = and_r(v310, v320);
													v322 = any(&v321);
													if v322 {
														v325 = (words2(v311)[first(&v321)] as u32);
														v326 = i1c590e45f6fe448d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v325);
														i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v321, v292, v200, v311, v326);
														v328 = bic_r(v321, v253);
														v329 = any(&v328);
														if v329 {
															v333 = bsl_r(v328, add_r(v311, splat(1u32 as u32)), v311);
															(v310, v311) = (v328, v333);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v314 = bic_r(v283, v253);
												v315 = v242;
												v316 = and_r(v314, v315);
												v317 = any(&v316);
												if v317 {
													v336 = i1f8971329a03215c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, splat64(v76 as u64), splat64(v137 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v316, v292, v200, v204, v336);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v341 = eq64(v269, splat64((0i64 as i64) as u64));
											v342 = bic_r(v314, v341);
											v344 = bsl_r(v342, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v346 = lda_u64(add64(v292, splat64(600u64 as u64)), v314);
											v351 = add64(v292, add64(v346, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v352 = v344;
											sta_u32(v351, v314, v352);
											ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v314, v292, v200, v352);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v297 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v262, splat(3u32 as u32))));
								v300 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v254, v297), 1);
								v301 = eq64(v269, v278);
								v304 = orr_r(v301, ceq_r(v300, splat(268435455u32 as u32)));
								v305 = and_r(v254, v304);
								v306 = orr_r(v253, v305);
								v307 = bic_r(v254, v306);
								v308 = any(&v307);
								if v308 {
									'b48: {
										v356 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171);
										v357 = add_r(splat(5u32 as u32), v356);
										v361 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v307, v357), 4);
										v362 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v361);
										v364 = lt64s(splat64((0i64 as i64) as u64), v269);
										v365 = and_r(v307, v364);
										v366 = any(&v365);
										if v366 {
											(v377, v378) = (v365, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v379 = any(&v377);
													if v379 {
														v398 = clt_r(v378, v204);
														v399 = and_r(v377, v398);
														v400 = any(&v399);
														if v400 {
															v403 = (words2(v378)[first(&v399)] as u32);
															v404 = i1c590e45f6fe448d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v403);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v399, v362, v300, v378, v404);
															v406 = bic_r(v399, v306);
															v407 = any(&v406);
															if v407 {
																v411 = bsl_r(v406, add_r(v378, splat(1u32 as u32)), v378);
																(v377, v378) = (v406, v411);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v381 = bic_r(v365, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v381, v362, v300, v204, v269);
												v383 = ((-1i64 as i32) as u32);
												v385 = lda_u64(add64(v362, splat64(600u64 as u64)), v381);
												v390 = add64(v362, add64(v385, cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 2]))));
												v391 = (v383 as i32);
												sta_u32(v390, v381, splat(v391 as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v381, v362, v300, splat(v391 as u32));
												v395 = bsl_r(v381, add_r(v300, splat(1u32 as u32)), v300);
												v371 = v395;
												break 'b48;
											}
										} else {
											v371 = v300;
											break 'b48;
										}
									}
									'b63: {
										v373 = lt64s(splat64((0i64 as i64) as u64), v278);
										v374 = and_r(v307, v373);
										v375 = any(&v374);
										if v375 {
											(v418, v419) = (v374, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v420 = any(&v418);
													if v420 {
														v435 = clt_r(v419, v204);
														v436 = and_r(v418, v435);
														v437 = any(&v436);
														if v437 {
															v440 = (words2(v419)[first(&v436)] as u32);
															v441 = i1c590e45f6fe448d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v440);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v436, v362, v371, v419, v441);
															v443 = bic_r(v436, v306);
															v444 = any(&v443);
															if v444 {
																v448 = bsl_r(v443, add_r(v419, splat(1u32 as u32)), v419);
																(v418, v419) = (v443, v448);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v422 = bic_r(v374, v306);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v362, v371, v204, v278);
												v425 = lda_u64(add64(v362, splat64(600u64 as u64)), v422);
												sta_u32(add64(v362, add64(v425, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 2])))), v422, splat((1i64 as i32) as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v422, v362, v371, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v416 = orr_r(v306, v307);
									v258 = v416;
									break 'b22;
								} else {
									v258 = v306;
									break 'b22;
								}
							} else {
								v258 = v253;
								break 'b22;
							}
						} else {
							v258 = v186;
							break 'b22;
						}
					}
					v259 = bic_r(v187, v258);
					v260 = any(&v259);
					if v260 {
						v452 = ceq_r(v200, splat(268435455u32 as u32));
						v453 = and_r(v259, v452);
						v454 = orr_r(v258, v453);
						v455 = bic_r(v259, v454);
						v456 = any(&v455);
						if v456 {
							'b42: {
								v459 = (((v153 as u64)) as *const u32).read_unaligned();
								v463 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v459 as u32), v104), splat(2u32 as u32))));
								v466 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v455, v463), 1);
								v468 = v466;
								v469 = v242;
								v470 = and_r(v455, v469);
								v471 = fla(cx.fp as u64 + 23584, 48);
								v472 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v474 = and_r(v242, cne_r(v472, splat(0u32 as u32)));
								v475 = v474;
								v476 = and_r(v455, v475);
								v477 = any(&v476);
								if v477 {
									v480 = fla(cx.fp as u64 + 27392, 128);
									v481 = i30026804e9b1d328(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v476, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v480);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v484 = v468;
								v486 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v487 = and_r(v455, v486);
								v488 = any(&v487);
								if v488 {
									'b64: {
										v490 = (((v206 as u64)) as *const u32).read_unaligned();
										v491 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, v76, v490);
										v492 = if3f6007c8f52eaa6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
										v493 = mul_r(splat(8u32 as u32), v200);
										v496 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(0u32 as u32))));
										{ let i = words2(v496); stj_u32(v487, v174, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v502 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(1u32 as u32))));
										{ let i = words2(v502); stj_u32(v487, v492, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v508 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(2u32 as u32))));
										{ let i = words2(v508); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v514 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(3u32 as u32))));
										{ let i = words2(v514); stj_u32(v487, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v520 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(4u32 as u32))));
										v522 = add64(splat64(v491 as u64), cat_w(v520, R([vdupq_n_u32(0); 2])));
										v523 = and_r(v487, v475);
										v524 = bic_r(v487, v475);
										v525 = any(&v523);
										if v525 {
											v532 = mul_r(splat(8u32 as u32), v174);
											v535 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(2u32 as u32))));
											v538 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v535), 1);
											v541 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v532, splat(1u32 as u32))));
											v544 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v523, v541), 1);
											v545 = sub_r(v544, splat(1u32 as u32));
											v546 = fla(cx.fp as u64 + 32768, 176);
											cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v76 as u64); 8], &v523, 176);
											v548 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v523, v546, v538, v492);
											v549 = fla(cx.fp as u64 + 39168, 80);
											i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v523, v546, v548);
											v551 = fla(cx.fp as u64 + 51200, 80);
											cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 51200), &v523, 80);
											v553 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v523, v549, v492, v545);
											v554 = lo::<2, 4>(v553);
											v557 = v554;
											break 'b64;
										} else {
											v557 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words2(v520); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), v557), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(5u32 as u32))));
										v564 = add64(splat64(v491 as u64), cat_w(v562, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v562); stj_u32(v487, bsl_r(v524, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v569 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(6u32 as u32))));
										{ let i = words2(v569); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v575 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v493, splat(7u32 as u32))));
										{ let i = words2(v575); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v525 {
											v580 = (((v209 as u64)) as *const u32).read_unaligned();
											v581 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, v76, v580);
											v582 = fla(cx.fp as u64 + 27392, 128);
											v584 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											idb3e542f05618e4e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v523, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v581 as u64), v175, v582, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v584, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v590 = orr_r(v454, v487);
									v528 = v590;
									break 'b58;
								} else {
									v528 = v454;
									break 'b58;
								}
							}
							v529 = bic_r(v455, v528);
							v530 = any(&v529);
							if v530 {
								v592 = add_r(splat(5u32 as u32), v175);
								v596 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v529, v592), 4);
								v597 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v529, v76, v596);
								(v600, v601) = (v529, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v602 = any(&v600);
										if v602 {
											v609 = clt_r(v601, v204);
											v610 = and_r(v600, v609);
											v611 = any(&v610);
											if v611 {
												v614 = (words2(v601)[first(&v610)] as u32);
												v615 = i1c590e45f6fe448d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v610, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v614);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v610, v597, v200, v601, v615);
												v617 = bic_r(v610, v528);
												v618 = any(&v617);
												if v618 {
													v622 = bsl_r(v617, add_r(v601, splat(1u32 as u32)), v601);
													(v600, v601) = (v617, v622);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v604 = and_r(v529, v469);
										v605 = bic_r(v529, v469);
										v606 = any(&v604);
										if v606 {
											v625 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v604, splat64(v137 as u64), splat64(v146 as u64), splat64(v149 as u64), v104, v171, v173);
											v626 = ie0995eea4534728e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v604, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), splat64(v152 as u64), v104, v199, v625, v171, v173);
											v629 = v626;
											break 'b89;
										} else {
											v629 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v630 = bsl_r(v605, splat(4294967295u32 as u32), v629);
										if v606 {
											v635 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v630), splat(2u32 as u32))));
											v638 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v604, v635), 1);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v604, v597, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v638), R([vdupq_n_u32(0); 2])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v644 = v484;
										v646 = lda_u64(add64(v597, splat64(600u64 as u64)), v529);
										v651 = add64(v597, add64(v646, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v652 = v644;
										sta_u32(v651, v529, v652);
										ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v529, v597, v200, v652);
										v655 = and_r(v529, v475);
										v656 = any(&v655);
										if v656 {
											v658 = (((v209 as u64)) as *const u32).read_unaligned();
											v659 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v655, v76, v658);
											v660 = fla(cx.fp as u64 + 27392, 128);
											v661 = if3f6007c8f52eaa6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v655, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v205, splat64(v149 as u64), v104, v199, v174);
											v662 = cne_r(v661, splat(4294967295u32 as u32));
											v663 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											idb3e542f05618e4e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v655, splat64(v76 as u64), splat64(v146 as u64), v205, splat64(v659 as u64), v175, v660, v204, v662, orr_r(v663, add_r(v200, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v671 = and_r(v474, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v672 = and_r(v529, v671);
									v673 = any(&v672);
									if v673 {
										v675 = (((v209 as u64)) as *const u32).read_unaligned();
										v676 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, v76, v675);
										v677 = (((v206 as u64)) as *const u32).read_unaligned();
										v678 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, v76, v677);
										v680 = (((v678.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, splat64(v676 as u64), splat(v680 as u32), v175, v597, v200);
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
	}
}

/// `enc_open`, called.
pub(super) unsafe fn i7efe95c3947635db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v191: R<4>;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v78: R<2>;
	let mut v90: bool;
	let mut v233: R<2>;
	let mut v245: bool;
	let mut v85: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v240: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v107: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v253: R<2>;
	let mut v265: bool;
	let mut v114: R<2>;
	let mut v121: bool;
	let mut v260: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v275: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v282: R<2>;
	let mut v287: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v152: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v182: R<2>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v304: R<4>;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v311: u8;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v178: R<2>;
	let mut v320: u32;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v332: R<2>;
	let mut v340: R<2>;
	let mut v360: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words2(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words2(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words2(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words2(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words2(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words2(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words2(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8192, 216);
			i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = (cx.fp as u64 + 32768);
			cpy(at((cx.fp as u64 + 8192), iota(0), 216), [(v193 as u64); 8], &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words2(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words2(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words2(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words2(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words2(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words2(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
											v353 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words2(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words2(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

