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
pub(super) unsafe fn i1a65f313930580a5(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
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
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v115: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v232: bool;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v234: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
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
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v189: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v316: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v280: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v328: bool;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v292: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v754: R<2>;
	let mut v756: R<1>;
	let mut v758: R<2>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v764: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v330: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v560: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v792: R<1>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v773: R<1>;
	let mut v774: R<2>;
	let mut v373: bool;
	let mut v584: bool;
	let mut v561: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v803: bool;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v375: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v805: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v862: R<1>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v593: R<2>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v817: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v826: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<2>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v842: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v806: R<1>;
	let mut v807: R<2>;
	let mut v808: R<1>;
	let mut v879: bool;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v636: R<1>;
	let mut v653: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v855: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v881: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v672: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v882: R<2>;
	let mut v883: R<1>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v535: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v674: R<2>;
	let mut v898: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v685: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v731: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v488: bool;
	let mut v744: R<1>;
	let mut v939: R<1>;
	let mut v943: R<2>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v900: R<1>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v905: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<2>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v921: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v955: R<1>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v39 = add_r(a2, splat(0u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v39), 1);
		v43 = add_r(a2, splat(4u32 as u32));
		v46 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v43), 1);
		v47 = add_r(a2, splat(8u32 as u32));
		v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v47), 1);
		v51 = add_r(a2, splat(12u32 as u32));
		v54 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v51), 1);
		v55 = add_r(a2, splat(16u32 as u32));
		v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v55), 1);
		v59 = add_r(a2, splat(24u32 as u32));
		v62 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v59), 1);
		v63 = add_r(a2, splat(32u32 as u32));
		v66 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v63), 1);
		v67 = add_r(a2, splat(40u32 as u32));
		v70 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v67), 1);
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
									v125 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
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
									v189 = add_r(v108, splat(1u32 as u32));
									(v107, v108, v109, v110, v111, v112) = (v186, v189, v157, v183, v182, v185);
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
				v193 = ceq_r(v42, splat(2u32 as u32));
				v194 = and_r(v88, v193);
				v195 = any(&v194);
				if v195 {
					v201 = ceq_r(a4, splat(0u32 as u32));
					v202 = bic_r(v194, v201);
					v203 = bsl_r(v202, v54, v46);
					v205 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v206 = cat_w(v203, R([vdupq_n_u32(0); 1]));
					v208 = lo::<1, 2>(bsl_w(v194, { let w0 = l64(v205); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v209 = add64(v205, splat64(63u64 as u64));
					v211 = add64(bsl_w(v194, { let w0 = l64(v209); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v214 = lt64(v211, cat_w(v58, R([vdupq_n_u32(0); 1])));
					v215 = bic_r(v194, v214);
					v217 = bsl_r(v215, v58, (lo::<1, 2>(v211)));
					(v226, v227, v228, v229, v230, v231) = (v194, v208, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v86);
					'l17: loop {
						'b28: {
							v232 = any(&v226);
							if v232 {
								v240 = clt_r(v227, v217);
								v241 = and_r(v226, v240);
								v242 = any(&v241);
								if v242 {
									'b38: {
										v245 = i62dc97197abe09c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v241, a0, a3, v227);
										v246 = and_r(v241, v201);
										v247 = bic_r(v241, v201);
										v248 = any(&v246);
										if v248 {
											v251 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, a0, a3, v245);
											v252 = v251;
											v255 = bsl_w(v246, sub64(v252, v62), v228);
											v258 = v255;
											break 'b38;
										} else {
											v258 = v228;
											break 'b38;
										}
									}
									v260 = bsl_w(v247, cat_w(v245, R([vdupq_n_u32(0); 1])), v258);
									v262 = mul64(cat_w(v227, R([vdupq_n_u32(0); 1])), v206);
									v264 = ge64(v262, add64(v205, splat64(64u64 as u64)));
									v268 = orr_r(v264, ge64(v205, add64(v262, v206)));
									v269 = and_r(v241, v268);
									v270 = bsl_w(v269, splat64(0u64 as u64), v229);
									v271 = bic_r(v241, v269);
									v273 = ge64(v262, v205);
									v274 = and_r(v271, v273);
									v275 = bic_r(v271, v273);
									v280 = bsl_w(v274, shlv64(v260, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v262, v205))), R([vdupq_n_u32(0); 1]))), splat(63))), v230);
									v285 = bsl_w(v275, shrv64(v260, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v205, v262))), R([vdupq_n_u32(0); 1]))), splat(63))), v280);
									v286 = bsl_w(v271, v285, v270);
									v288 = bsl_w(v241, orr_r(v231, v286), v231);
									v289 = bic_r(v241, v85);
									v290 = any(&v289);
									if v290 {
										v292 = add_r(v227, splat(1u32 as u32));
										(v226, v227, v228, v229, v230, v231) = (v289, v292, v260, v286, v285, v288);
										continue 'l17;
									} else {
										v234 = v288;
										break 'b28;
									}
								} else {
									v234 = v231;
									break 'b28;
								}
							} else {
								v234 = v231;
								break 'b28;
							}
						}
						v235 = bic_r(v194, v85);
						v236 = bsl_w(v235, v234, v87);
						v237 = orr_r(v85, v235);
						(v220, v221, v222) = (v237, v234, v236);
						break 'b18;
					}
				} else {
					(v220, v221, v222) = (v85, v86, v87);
					break 'b18;
				}
			}
			v223 = bic_r(v88, v220);
			v224 = any(&v223);
			if v224 {
				'b37: {
					v296 = ceq_r(v42, splat(4u32 as u32));
					v297 = and_r(v223, v296);
					v298 = any(&v297);
					if v298 {
						'b40: {
							v302 = lda_u64(add64(a0, splat64(240u64 as u64)), v297);
							v304 = ceq_r(a4, splat(0u32 as u32));
							v305 = and_r(v297, v304);
							v306 = any(&v305);
							if v306 {
								v316 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v325, v326, v327) = (v305, v58, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v328 = any(&v325);
										if v328 {
											v334 = cgt_r(sub_r(v326, v327), splat(1u32 as u32));
											v335 = and_r(v325, v334);
											v336 = any(&v335);
											if v336 {
												v340 = R(core::array::from_fn(|r| vshlq_u32(add_r(v327, v326).0[r], vdupq_n_s32(-1))));
												v342 = lda_u32(add64(a3, splat64(24u64 as u64)), v335);
												v344 = lda_u32(add64(a3, splat64(28u64 as u64)), v335);
												v350 = lda_u64(add64(v302, cat_w(add_r(add_r(v342, mul_r(v340, v344)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v335);
												v352 = ge64(v316, v350);
												v353 = and_r(v335, v352);
												v354 = bic_r(v335, v352);
												v355 = bsl_r(v353, v340, v327);
												v356 = bsl_r(v354, v340, v326);
												v357 = bic_r(v335, v220);
												(v325, v326, v327) = (v357, v356, v355);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v330 = bic_r(v305, v220);
									(v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372) = (v330, v327, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v221);
									'l59: loop {
										'b76: {
											v373 = any(&v360);
											if v373 {
												v380 = clt_r(v361, v58);
												v381 = and_r(v360, v380);
												v382 = any(&v381);
												if v382 {
													'b96: {
														v386 = lda_u32(add64(a3, splat64(24u64 as u64)), v381);
														v388 = lda_u32(add64(a3, splat64(28u64 as u64)), v381);
														v390 = add_r(v386, mul_r(v361, v388));
														v394 = lda_u64(add64(v302, cat_w(add_r(v390, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v381);
														v395 = add64(v316, splat64(64u64 as u64));
														v397 = ge64(v394, v395);
														v398 = and_r(v381, v397);
														v399 = orr_r(v362, v398);
														v400 = bic_r(v381, v399);
														v401 = bic_r(v400, v220);
														v402 = any(&v401);
														if v402 {
															v407 = lda_u64(add64(v302, cat_w(v390, R([vdupq_n_u32(0); 1]))), v401);
															v411 = lda_u64(add64(v302, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v401);
															v412 = v411;
															v413 = v407;
															v414 = sub64(v412, v413);
															v415 = { let w0 = l64(v414); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v417 = bsl_r(v401, (lo::<1, 2>(v415)), v363);
															v419 = bsl_r(v401, sub_r(splat(64u32 as u32), v417), v364);
															v420 = mul_r(v361, splat(128u32 as u32));
															v421 = sub_r(v50, v420);
															v423 = clt_r(splat(128u32 as u32), v421);
															v424 = and_r(v401, v423);
															v425 = bic_r(v401, v423);
															v427 = bsl_r(v425, v421, bsl_r(v424, splat(128u32 as u32), v365));
															v428 = bsl_r(v401, v427, v366);
															v430 = ceq_r(v419, splat(0u32 as u32));
															v431 = and_r(v401, v430);
															v432 = bic_r(v401, v399);
															v433 = bic_r(v432, v431);
															v434 = bic_r(v433, v220);
															v435 = any(&v434);
															if v435 {
																'b108: {
																	v450 = ge64(v394, v316);
																	v451 = and_r(v434, v450);
																	v452 = bic_r(v434, v450);
																	v453 = bsl_r(v451, splat(0u32 as u32), v367);
																	v454 = any(&v452);
																	if v454 {
																		v457 = sub64(v316, v394);
																		v458 = cat_w(v419, R([vdupq_n_u32(0); 1]));
																		v461 = bsl_r(v452, (lo::<1, 2>(bsl_w(v452, { let w0 = l64(v457); let w1 = l64(v458); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v453);
																		v464 = v461;
																		break 'b108;
																	} else {
																		v464 = v453;
																		break 'b108;
																	}
																}
																v465 = add64(v316, splat64(63u64 as u64));
																v466 = sub64(v465, v394);
																v467 = cat_w(v419, R([vdupq_n_u32(0); 1]));
																v470 = add_r((lo::<1, 2>(bsl_w(v434, { let w0 = l64(v466); let w1 = l64(v467); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v472 = clt_r(v428, v470);
																v473 = and_r(v434, v472);
																v474 = bic_r(v434, v472);
																v476 = bsl_r(v474, v470, bsl_r(v473, v428, v368));
																v477 = bsl_r(v434, v476, v369);
																v479 = lt64(v465, v394);
																v480 = and_r(v434, v479);
																v481 = bsl_r(v480, splat(0u32 as u32), v477);
																(v483, v484, v485, v486, v487) = (v434, v464, v370, v371, v372);
																'l114: loop {
																	v488 = any(&v483);
																	if v488 {
																		v491 = clt_r(v484, v481);
																		v492 = and_r(v483, v491);
																		v493 = any(&v492);
																		if v493 {
																			v497 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v492, a0, a3, add_r(v420, v484));
																			v499 = sub64(v497, v413);
																			v502 = add64(v394, mul64(cat_w(v484, R([vdupq_n_u32(0); 1])), v467));
																			v503 = ge64(v502, v395);
																			v507 = orr_r(v503, ge64(v316, add64(v502, v467)));
																			v508 = and_r(v492, v507);
																			v509 = bsl_w(v508, splat64(0u64 as u64), v485);
																			v510 = bic_r(v492, v508);
																			v512 = ge64(v502, v316);
																			v513 = and_r(v510, v512);
																			v514 = bic_r(v510, v512);
																			v519 = bsl_w(v513, shlv64(v499, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v502, v316))), R([vdupq_n_u32(0); 1]))), splat(63))), v486);
																			v524 = bsl_w(v514, shrv64(v499, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v316, v502))), R([vdupq_n_u32(0); 1]))), splat(63))), v519);
																			v525 = bsl_w(v510, v524, v509);
																			v527 = bsl_w(v492, orr_r(v487, v525), v487);
																			v528 = bic_r(v492, v220);
																			v529 = any(&v528);
																			if v529 {
																				v532 = add_r(v484, splat(1u32 as u32));
																				(v483, v484, v485, v486, v487) = (v528, v532, v525, v524, v527);
																				continue 'l114;
																			} else {
																				(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v525, v524, v527);
																				break 'b96;
																			}
																		} else {
																			(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v485, v486, v487);
																			break 'b96;
																		}
																	} else {
																		(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v485, v486, v487);
																		break 'b96;
																	}
																}
															} else {
																(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v367, v368, v369, v370, v371, v372);
																break 'b96;
															}
														} else {
															(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v363, v364, v365, v366, v367, v368, v369, v370, v371, v372);
															break 'b96;
														}
													}
													if v402 {
														v535 = add_r(v361, splat(1u32 as u32));
														(v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372) = (v401, v535, v399, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447);
														continue 'l59;
													} else {
														v375 = v447;
														break 'b76;
													}
												} else {
													v375 = v372;
													break 'b76;
												}
											} else {
												v375 = v372;
												break 'b76;
											}
										}
										v376 = bsl_w(v330, v375, v222);
										v377 = orr_r(v220, v330);
										(v319, v320, v321) = (v377, v375, v376);
										break 'b40;
									}
								}
							} else {
								(v319, v320, v321) = (v220, v221, v222);
								break 'b40;
							}
						}
						v322 = bic_r(v297, v319);
						v323 = any(&v322);
						if v323 {
							'b61: {
								v539 = cgt_r(v46, splat(0u32 as u32));
								v540 = and_r(v322, v539);
								v541 = any(&v540);
								if v541 {
									v545 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v546 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v548 = lo::<1, 2>(bsl_w(v540, { let w0 = l64(v545); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v549 = add64(v545, splat64(63u64 as u64));
									v551 = add64(bsl_w(v540, { let w0 = l64(v549); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v554 = lt64(v551, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v555 = bic_r(v540, v554);
									v557 = bsl_r(v555, v58, (lo::<1, 2>(v551)));
									(v579, v580, v581, v582, v583) = (v540, v548, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l60: loop {
										v584 = any(&v579);
										if v584 {
											v587 = clt_r(v580, v557);
											v588 = and_r(v579, v587);
											v589 = any(&v588);
											if v589 {
												v593 = mul64(cat_w(v580, R([vdupq_n_u32(0); 1])), v546);
												v595 = lda_u32(add64(a3, splat64(24u64 as u64)), v588);
												v597 = lda_u32(add64(a3, splat64(28u64 as u64)), v588);
												v602 = lda_u64(add64(v302, cat_w(add_r(v595, mul_r(v580, v597)), R([vdupq_n_u32(0); 1]))), v588);
												v603 = v602;
												v605 = sub64(v603, v62);
												v607 = ge64(v593, add64(v545, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v545, add64(v593, v546)));
												v612 = and_r(v588, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v581);
												v614 = bic_r(v588, v612);
												v616 = ge64(v593, v545);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v593, v545))), R([vdupq_n_u32(0); 1]))), splat(63))), v582);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v545, v593))), R([vdupq_n_u32(0); 1]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v588, orr_r(v583, v629), v583);
												v632 = bic_r(v588, v319);
												v633 = any(&v632);
												if v633 {
													v636 = add_r(v580, splat(1u32 as u32));
													(v579, v580, v581, v582, v583) = (v632, v636, v629, v628, v631);
													continue 'l60;
												} else {
													v560 = v631;
													break 'b61;
												}
											} else {
												v560 = v583;
												break 'b61;
											}
										} else {
											v560 = v583;
											break 'b61;
										}
									}
								} else {
									v560 = v320;
									break 'b61;
								}
							}
							v561 = cat_w(v58, R([vdupq_n_u32(0); 1]));
							v567 = mul64(add64(shr64(add64(mul64(v561, cat_w(v46, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v569 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v570 = add64(v569, splat64(64u64 as u64));
							v572 = ge64(v567, v570);
							v573 = and_r(v322, v572);
							v574 = bsl_w(v573, v560, v321);
							v575 = orr_r(v319, v573);
							v576 = bic_r(v322, v575);
							v577 = any(&v576);
							if v577 {
								'b89: {
									v640 = lt64(v567, v569);
									v641 = and_r(v576, v640);
									v642 = bic_r(v576, v640);
									v643 = any(&v641);
									if v643 {
										v646 = sub64(v569, v567);
										v647 = cat_w(v54, R([vdupq_n_u32(0); 1]));
										v649 = lo::<1, 2>(bsl_w(v641, { let w0 = l64(v646); let w1 = l64(v647); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v652 = v649;
										break 'b89;
									} else {
										v652 = splat(v16 as u32);
										break 'b89;
									}
								}
								v653 = bsl_r(v642, splat(0u32 as u32), v652);
								v655 = sub64(add64(v569, splat64(63u64 as u64)), v567);
								v656 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v659 = add_r((lo::<1, 2>(bsl_w(v576, { let w0 = l64(v655); let w1 = l64(v656); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v661 = clt_r(v58, v659);
								v662 = bic_r(v576, v661);
								v663 = bsl_r(v662, v659, v58);
								(v665, v666, v667, v668, v669, v670, v671) = (v576, v653, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v560);
								'l97: loop {
									'b111: {
										v672 = any(&v665);
										if v672 {
											v679 = clt_r(v666, v663);
											v680 = and_r(v665, v679);
											v681 = any(&v680);
											if v681 {
												v685 = lda_u32(add64(a3, splat64(24u64 as u64)), v680);
												v687 = lda_u32(add64(a3, splat64(28u64 as u64)), v680);
												v689 = add_r(v685, mul_r(v666, v687));
												v693 = lda_u64(add64(v302, cat_w(add_r(v689, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v680);
												v694 = v693;
												v697 = lda_u64(add64(v302, cat_w(v689, R([vdupq_n_u32(0); 1]))), v680);
												v699 = sub64(v694, v697);
												v700 = { let w0 = l64(v699); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v702 = bsl_r(v680, (lo::<1, 2>(v700)), v667);
												v704 = bsl_r(v680, sub_r(splat(64u32 as u32), v702), v668);
												v708 = lda_u64(add64(v302, cat_w(add_r(v689, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v680);
												v709 = shl64(v708, (7u64 as u32) % 64);
												v711 = orr_r(v709, cat_w(v704, R([vdupq_n_u32(0); 1])));
												v714 = add64(v567, mul64(cat_w(v666, R([vdupq_n_u32(0); 1])), v656));
												v715 = ge64(v714, v570);
												v719 = orr_r(v715, ge64(v569, add64(v714, v656)));
												v720 = and_r(v680, v719);
												v721 = bsl_w(v720, splat64(0u64 as u64), v669);
												v722 = bic_r(v680, v720);
												v724 = ge64(v714, v569);
												v725 = and_r(v722, v724);
												v726 = bic_r(v722, v724);
												v731 = bsl_w(v725, shlv64(v711, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v714, v569))), R([vdupq_n_u32(0); 1]))), splat(63))), v670);
												v736 = bsl_w(v726, shrv64(v711, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v569, v714))), R([vdupq_n_u32(0); 1]))), splat(63))), v731);
												v737 = bsl_w(v722, v736, v721);
												v739 = bsl_w(v680, orr_r(v671, v737), v671);
												v740 = bic_r(v680, v575);
												v741 = any(&v740);
												if v741 {
													v744 = add_r(v666, splat(1u32 as u32));
													(v665, v666, v667, v668, v669, v670, v671) = (v740, v744, v702, v704, v737, v736, v739);
													continue 'l97;
												} else {
													v674 = v739;
													break 'b111;
												}
											} else {
												v674 = v671;
												break 'b111;
											}
										} else {
											v674 = v671;
											break 'b111;
										}
									}
									v675 = bsl_w(v576, v674, v574);
									v676 = orr_r(v575, v576);
									(v309, v310, v311) = (v676, v674, v675);
									break 'b37;
								}
							} else {
								(v309, v310, v311) = (v575, v560, v574);
								break 'b37;
							}
						} else {
							(v309, v310, v311) = (v319, v320, v321);
							break 'b37;
						}
					} else {
						(v309, v310, v311) = (v220, v221, v222);
						break 'b37;
					}
				}
				v312 = bic_r(v223, v309);
				v313 = any(&v312);
				if v313 {
					'b58: {
						v748 = ceq_r(v42, splat(5u32 as u32));
						v749 = and_r(v312, v748);
						v750 = any(&v749);
						if v750 {
							'b63: {
								v754 = lda_u64(add64(a0, splat64(240u64 as u64)), v749);
								v756 = lda_u32(add64(a0, splat64(296u64 as u64)), v749);
								v758 = add64(v754, cat_w(v756, R([vdupq_n_u32(0); 1])));
								v759 = mul_r(splat(8u32 as u32), a5);
								v761 = lda_u32(add64(a0, splat64(304u64 as u64)), v749);
								v764 = add64(v758, cat_w(mul_r(v759, v761), R([vdupq_n_u32(0); 1])));
								v766 = ceq_r(a4, splat(1u32 as u32));
								v767 = and_r(v749, v766);
								v768 = any(&v767);
								if v768 {
									v777 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v778 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v780 = lo::<1, 2>(bsl_w(v767, { let w0 = l64(v777); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v781 = add64(v777, splat64(63u64 as u64));
									v783 = add64(bsl_w(v767, { let w0 = l64(v781); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v786 = lt64(v783, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v787 = bic_r(v767, v786);
									v789 = bsl_r(v787, v58, (lo::<1, 2>(v783)));
									(v798, v799, v800, v801, v802) = (v767, v780, splat64(v25 as u64), splat64(v25 as u64), v310);
									'l62: loop {
										'b83: {
											v803 = any(&v798);
											if v803 {
												v811 = clt_r(v799, v789);
												v812 = and_r(v798, v811);
												v813 = any(&v812);
												if v813 {
													v817 = mul64(cat_w(v799, R([vdupq_n_u32(0); 1])), v778);
													v821 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v799), R([vdupq_n_u32(0); 1]))), v812);
													v822 = v821;
													v824 = sub64(v822, v62);
													v826 = ge64(v817, add64(v777, splat64(64u64 as u64)));
													v830 = orr_r(v826, ge64(v777, add64(v817, v778)));
													v831 = and_r(v812, v830);
													v832 = bsl_w(v831, splat64(0u64 as u64), v800);
													v833 = bic_r(v812, v831);
													v835 = ge64(v817, v777);
													v836 = and_r(v833, v835);
													v837 = bic_r(v833, v835);
													v842 = bsl_w(v836, shlv64(v824, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v817, v777))), R([vdupq_n_u32(0); 1]))), splat(63))), v801);
													v847 = bsl_w(v837, shrv64(v824, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v777, v817))), R([vdupq_n_u32(0); 1]))), splat(63))), v842);
													v848 = bsl_w(v833, v847, v832);
													v850 = bsl_w(v812, orr_r(v802, v848), v802);
													v851 = bic_r(v812, v309);
													v852 = any(&v851);
													if v852 {
														v855 = add_r(v799, splat(1u32 as u32));
														(v798, v799, v800, v801, v802) = (v851, v855, v848, v847, v850);
														continue 'l62;
													} else {
														v805 = v850;
														break 'b83;
													}
												} else {
													v805 = v802;
													break 'b83;
												}
											} else {
												v805 = v802;
												break 'b83;
											}
										}
										v806 = bic_r(v767, v309);
										v807 = bsl_w(v806, v805, v311);
										v808 = orr_r(v309, v806);
										(v792, v793, v794) = (v808, v805, v807);
										break 'b63;
									}
								} else {
									(v792, v793, v794) = (v309, v310, v311);
									break 'b63;
								}
							}
							v795 = bic_r(v749, v792);
							v796 = any(&v795);
							if v796 {
								v859 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v860 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v862 = lo::<1, 2>(bsl_w(v795, { let w0 = l64(v859); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v863 = add64(v859, splat64(63u64 as u64));
								v865 = add64(bsl_w(v795, { let w0 = l64(v863); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v868 = lt64(v865, cat_w(v50, R([vdupq_n_u32(0); 1])));
								v869 = bic_r(v795, v868);
								v871 = bsl_r(v869, v50, (lo::<1, 2>(v865)));
								(v874, v875, v876, v877, v878) = (v795, v862, splat64(v25 as u64), splat64(v25 as u64), v793);
								'l84: loop {
									'b100: {
										v879 = any(&v874);
										if v879 {
											v886 = clt_r(v875, v871);
											v887 = and_r(v874, v886);
											v888 = any(&v887);
											if v888 {
												v891 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v887, a0, a3, v875);
												v892 = v891;
												(v895, v896, v897) = (v887, splat(0u32 as u32), v58);
												'l107: loop {
													'b119: {
														v898 = any(&v895);
														if v898 {
															v933 = clt_r(v896, v897);
															v934 = and_r(v895, v933);
															v935 = any(&v934);
															if v935 {
																v939 = R(core::array::from_fn(|r| vshlq_u32(add_r(v896, v897).0[r], vdupq_n_s32(-1))));
																v943 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v939), R([vdupq_n_u32(0); 1]))), v934);
																v946 = lt64s(v943, v892);
																v947 = and_r(v934, v946);
																v948 = bic_r(v934, v946);
																v950 = bsl_r(v947, add_r(v939, splat(1u32 as u32)), v896);
																v951 = bsl_r(v948, v939, v897);
																v952 = bic_r(v934, v792);
																(v895, v896, v897) = (v952, v950, v951);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v900 = bic_r(v887, v792);
													v902 = mul64(cat_w(v875, R([vdupq_n_u32(0); 1])), v860);
													v903 = cat_w(v896, R([vdupq_n_u32(0); 1]));
													v905 = ge64(v902, add64(v859, splat64(64u64 as u64)));
													v909 = orr_r(v905, ge64(v859, add64(v902, v860)));
													v910 = and_r(v900, v909);
													v911 = bsl_w(v910, splat64(0u64 as u64), v876);
													v912 = bic_r(v900, v910);
													v914 = ge64(v902, v859);
													v915 = and_r(v912, v914);
													v916 = bic_r(v912, v914);
													v921 = bsl_w(v915, shlv64(v903, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v902, v859))), R([vdupq_n_u32(0); 1]))), splat(63))), v877);
													v926 = bsl_w(v916, shrv64(v903, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v859, v902))), R([vdupq_n_u32(0); 1]))), splat(63))), v921);
													v927 = bsl_w(v912, v926, v911);
													v929 = bsl_w(v900, orr_r(v878, v927), v878);
													v930 = any(&v900);
													if v930 {
														v955 = add_r(v875, splat(1u32 as u32));
														(v874, v875, v876, v877, v878) = (v900, v955, v927, v926, v929);
														continue 'l84;
													} else {
														v881 = v929;
														break 'b100;
													}
												}
											} else {
												v881 = v878;
												break 'b100;
											}
										} else {
											v881 = v878;
											break 'b100;
										}
									}
									v882 = bsl_w(v795, v881, v794);
									v883 = orr_r(v792, v795);
									(v771, v772) = (v883, v882);
									break 'b58;
								}
							} else {
								(v771, v772) = (v792, v794);
								break 'b58;
							}
						} else {
							(v771, v772) = (v309, v311);
							break 'b58;
						}
					}
					v773 = bic_r(v312, v771);
					v774 = bsl_w(v773, splat64(0u64 as u64), v772);
					v198 = v774;
					break 'b13;
				} else {
					v198 = v311;
					break 'b13;
				}
			} else {
				v198 = v222;
				break 'b13;
			}
		} else {
			v198 = v87;
			break 'b13;
		}
	}
	return v198;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a726d17f6f2b207(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i90bf819ab7ad78fc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a82c9fa95a80a29(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b02cb50dd964c84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		i60e8f92fcc1f51a9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v19 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25088);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32000);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i7c85f44953c445eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b19997e72b2ef51(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: i64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i0f8cbd94f768ddcd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, splat64(v28 as u64));
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b3b3c90fdff975c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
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
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words1(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words1(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words1(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words1(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i6c0b778c984c9a95(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i618fc63274832862(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b404774baf38377(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = ifffcbbd14f4a4df9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b8f712327689c20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v109 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i7ed4fbee080c084e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v63, v66, false);
			v111 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v96, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v96, 208);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35328), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v119, v115);
			v122 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(40960), 104);
			ifdb118156619a81e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v130, v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i64344f19c7993200(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v108, v116, v126, v127);
			v143 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v96, 352);
			i7064ee26fff67833(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbda38c3d4e59f0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bcf20893266ad53(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a1, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v1);
		v35 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v42 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v35, v33), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v43 = i8c228d1d95493c53(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v42, v24);
		v44 = add64(a0, splat64(184u64 as u64));
		v45 = lda_u64(v44, v1);
		v46 = lda_u64(v27, v1);
		v50 = lda_u32(add64(v46, cat_w(add_r(v43, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v51 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v45, v50);
		v52 = lda_u64(v27, v1);
		v54 = cat_w(add_r(v43, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v56 = lda_u32(add64(v52, v54), v1);
		v60 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v61 = and_r(v1, v60);
		v62 = bic_r(v1, v60);
		v63 = any(&v61);
		if v63 {
			v65 = lda_u64(v44, v61);
			v67 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v61, v65, add64(a0, splat64(208u64 as u64)), v51);
			v70 = v67;
			break 'b3;
		} else {
			v70 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v71 = bsl_r(v62, splat(4294967295u32 as u32), v70);
		v73 = cne_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v1, v73);
		v75 = any(&v74);
		if v75 {
			v77 = add64(a0, splat64(208u64 as u64));
			v78 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v77), &v74, 48);
			v80 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v81 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v82 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v87 = lda_u32(add64(v80, mul64(cat_w(add_r(v82, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
			v88 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v87);
			v89 = lda_u64(v29, v74);
			v90 = lda_u64(v29, v74);
			v91 = lda_u32(v32, v74);
			v92 = add_r(splat(4u32 as u32), v24);
			v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v74);
			v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v91), v92))), R([vdupq_n_u32(0); 1]))), v74);
			v102 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v74, v88, v101, v26);
			(v105, v106) = (v74, v102);
			break 'b6;
		} else {
			(v105, v106) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v107 = bic_r(v1, v105);
		v108 = any(&v107);
		if v108 {
			'b12: {
				v110 = lda_u64(v29, v107);
				v111 = lda_u64(v29, v107);
				v112 = lda_u32(v32, v107);
				v114 = lda_u32(add64(v111, splat64(324u64 as u64)), v107);
				v121 = lda_u32(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v114, v112), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
				v122 = v121;
				v123 = lda_u64(v27, v107);
				v125 = lda_u32(add64(v123, v54), v107);
				v128 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v125.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v129 = v128;
				v130 = and_r(v107, v129);
				v131 = any(&v130);
				if v131 {
					v136 = lda_u64(v27, v130);
					v138 = lda_u32(add64(v136, v54), v130);
					v142 = bsl_r(v130, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v128);
					v145 = v142;
					break 'b12;
				} else {
					v145 = v128;
					break 'b12;
				}
			}
			'b15: {
				v146 = v145;
				v147 = and_r(v107, v146);
				v149 = bsl_r(v147, sub_r(R([vdupq_n_u32(0); 1]), v122), v122);
				v150 = lda_u64(v29, v107);
				v151 = lda_u64(v29, v107);
				v152 = lda_u32(v32, v107);
				v153 = add_r(splat(4u32 as u32), v24);
				v155 = lda_u32(add64(v151, splat64(324u64 as u64)), v107);
				v162 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v155, v152), v153))), R([vdupq_n_u32(0); 1]))), v107);
				v163 = lda_u64(v44, v107);
				v164 = add64(a0, splat64(208u64 as u64));
				v165 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v163, v164, v51);
				v167 = cne_r(and_r(v162, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v170 = and_r(v167, cne_r(v165, splat(4294967295u32 as u32)));
				v171 = and_r(v107, v170);
				v172 = any(&v171);
				if v172 {
					v174 = i87144b1011f0b606(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v171, a0, v164, v165, v162, v26);
					v175 = bsl_w(v171, v174, v106);
					v176 = orr_r(v105, v171);
					(v179, v180) = (v176, v175);
					break 'b15;
				} else {
					(v179, v180) = (v105, v106);
					break 'b15;
				}
			}
			v181 = bic_r(v107, v179);
			v182 = any(&v181);
			if v182 {
				v184 = lda_u64(v27, v181);
				v186 = lda_u32(add64(v184, v54), v181);
				v189 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v51, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v149);
				v190 = lda_u64(v44, v181);
				v191 = i7015aee4656ff854(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v190, v51, v189, v162, v26);
				v192 = bsl_w(v181, v191, v180);
				v134 = v192;
				break 'b11;
			} else {
				v134 = v180;
				break 'b11;
			}
		} else {
			v134 = v106;
			break 'b11;
		}
	}
	return v134;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bdddb32a3fcd9f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v16: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v49: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v60: bool;
	let mut v63: bool;
	let mut v58: i32;
	let mut v51: i32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: u32;
	let mut v75: i32;
	'b3: {
		v0 = k;
		v16 = 8u32.wrapping_mul(a2);
		v22 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29 == 4294967295u32)) {
			v45 = 4294967295u32;
			break 'b3;
		} else {
			if ((v29.checked_div(8u32).unwrap_or(0) != a3)) {
				v45 = 4294967295u32;
				break 'b3;
			} else {
				'b14: {
					if ((a4 == 4u32)) {
						'b12: {
							v47 = (v35 == 5u32);
							if v47 {
								v57 = v47;
								break 'b12;
							} else {
								v55 = (v35 == 6u32);
								v57 = v55;
								break 'b12;
							}
						}
						v58 = (v57 as i32);
						v51 = v58;
						break 'b14;
					} else {
						'b13: {
							v49 = (a4 == 3u32);
							if v49 {
								v60 = (v35 == 0u32);
								v63 = v60;
								break 'b13;
							} else {
								v63 = v49;
								break 'b13;
							}
						}
						'b19: {
							if v63 {
								v70 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v71 = (v70 == 0u32);
								v74 = v71;
								break 'b19;
							} else {
								v74 = v63;
								break 'b19;
							}
						}
						v75 = (v74 as i32);
						v51 = v75;
						break 'b14;
					}
				}
				if ((v51 != 0)) {
					v77 = v29.checked_rem(8u32).unwrap_or(0);
					v45 = v77;
					break 'b3;
				} else {
					v45 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v45;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bf2e92045ed7334(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i65b1b5fb56c21e39(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i3b13a440ccf36fb0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c386b1d07bcb946(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v11);
			'l3: loop {
				'b7: {
					v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v20, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v20, v68, v55, v19);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v20, 4294967295u32, v55, v19);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v48, v45);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v11, 0u32, v10);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4ceb06f329acec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i9f1fa544a995a941(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c52d49a9f186216(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v13: i64;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: i64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v87: i64;
	let mut v88: R<2>;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v142: R<2>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v157: R<2>;
	let mut v162: R<2>;
	let mut v231: R<1>;
	v3 = k;
	v7 = 0u32;
	v13 = 0i64;
	v26 = add64(a0, splat64(332u64 as u64));
	v27 = lda_u32(v26, v3);
	v28 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v29 = lda_u32(v26, v3);
	v31 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v29); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
	v32 = lda_u32(v26, v3);
	v34 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
	v35 = fla((cx.fp as u64).wrapping_add(12288), 32);
	v36 = add64(a0, splat64(240u64 as u64));
	v37 = fla((cx.fp as u64).wrapping_add(13312), 32);
	ia87caa339fd1ec17(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v36, v34, v31);
	v39 = fla((cx.fp as u64).wrapping_add(26624), 32);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v43 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v44 = mul_r(v28, splat(128u32 as u32));
	v45 = add_r(v44, splat(128u32 as u32));
	v47 = clt_r(v43, v45);
	v48 = bic_r(v3, v47);
	v49 = bsl_r(v48, v45, v43);
	v51 = cge_r(v44, v49);
	v52 = and_r(v3, v51);
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b5: {
			v56 = ib6368c7f20050320(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v53, a0, v35, 0u32);
			v58 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v53, a0, v35, sub_r(v43, splat(1u32 as u32)));
			v59 = i6571349c27848500(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v53, v56, v58, v43);
			v60 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v62 = cgt_r(v44, splat(0u32 as u32));
			v63 = and_r(v53, v62);
			v64 = bic_r(v53, v62);
			v65 = any(&v63);
			if v65 {
				v69 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, a0, v35, sub_r(v44, splat(1u32 as u32)));
				v72 = v69;
				break 'b5;
			} else {
				v72 = splat64(v13 as u64);
				break 'b5;
			}
		}
		v73 = bsl_w(v64, splat64((0i64 as i64) as u64), v72);
		v74 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v75 = (!0u64);
		v76 = (cx.fp as u64).wrapping_add(22016);
		v77 = v76.wrapping_add(0u64);
		(((v77 as u64)) as *mut u64).write_unaligned(v75);
		v79 = v76.wrapping_add(8u64);
		(((v79 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v81 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v76 as u64) as *const u8, (v81 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v81 as u64); 8], &v53, 16);
		v85 = (((v81.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v87 = (((v81.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v88 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v77 as u64)) as *mut u64).write_unaligned(0u64);
		(((v79 as u64)) as *mut i64).write_unaligned(v60);
		v91 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v76 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v91 as u64); 8], &v53, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v53, v44, splat64((9223372036854775807i64 as i64) as u64), splat64(v13 as u64), splat64(v60 as u64), splat64(v13 as u64), v73, splat(v7 as u32), splat(0u32 as u32), splat64(v85 as u64), splat64(v87 as u64), splat64(v95 as u64), splat64(v97 as u64));
		'l6: loop {
			'b11: {
				v112 = any(&v99);
				if v112 {
					v169 = clt_r(v100, v49);
					v170 = and_r(v99, v169);
					v171 = any(&v170);
					if v171 {
						v174 = ice35a7d3013e36c5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v170, a0, v35, v100);
						v176 = lt64s(v174, v101);
						v177 = and_r(v170, v176);
						v178 = bic_r(v170, v176);
						v180 = bsl_w(v178, v101, bsl_w(v177, v174, v102));
						v181 = bsl_w(v170, v180, v101);
						v183 = lt64s(v103, v174);
						v184 = and_r(v170, v183);
						v185 = bic_r(v170, v183);
						v187 = bsl_w(v185, v103, bsl_w(v184, v174, v104));
						v188 = bsl_w(v170, v187, v103);
						v189 = ceq_r(v100, splat(0u32 as u32));
						v192 = orr_r(v189, ne64(v174, v105));
						v193 = and_r(v170, v192);
						v194 = bic_r(v170, v192);
						v196 = bsl_r(v194, splat(0u32 as u32), bsl_r(v193, splat(1u32 as u32), v106));
						v198 = bsl_r(v170, add_r(v107, v196), v107);
						v199 = bsl_w(v170, v174, v105);
						v200 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v201 = fla((cx.fp as u64).wrapping_add(19456), 16);
						i08737166477e628a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v170, v174, v56, v100, v59);
						v203 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v170, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v170, 16);
						v206 = fla((cx.fp as u64).wrapping_add(19968), 16);
						iba3d60b0924ffdbe(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v170, v74, v200);
						v208 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v170, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v170, 16);
						v212 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v214 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v215 = bsl_w(v170, v212, v108);
						v216 = bsl_w(v170, v214, v109);
						v217 = fla((cx.fp as u64).wrapping_add(20480), 16);
						i667ee7253273075a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v170, v88, v200);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v170, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v170, 16);
						v222 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v224 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v225 = bsl_w(v170, v222, v110);
						v226 = bsl_w(v170, v224, v111);
						v227 = bic_r(v170, v52);
						v228 = any(&v227);
						if v228 {
							v231 = add_r(v100, splat(1u32 as u32));
							(v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v227, v231, v181, v180, v188, v187, v199, v196, v198, v215, v216, v225, v226);
							continue 'l6;
						} else {
							(v114, v115, v116, v117, v118, v119, v120) = (v181, v188, v215, v216, v225, v226, v198);
							break 'b11;
						}
					} else {
						(v114, v115, v116, v117, v118, v119, v120) = (v101, v103, v108, v109, v110, v111, v107);
						break 'b11;
					}
				} else {
					(v114, v115, v116, v117, v118, v119, v120) = (v101, v103, v108, v109, v110, v111, v107);
					break 'b11;
				}
			}
			v121 = fla((cx.fp as u64).wrapping_add(21504), 104);
			cpy(at((cx.fp as u64).wrapping_add(21504), iota(0), 104), l64(v36), &v53, 104);
			v123 = fla((cx.fp as u64).wrapping_add(21548), 104);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(21548)) as *const u8, iota(0), 104);
			v126 = add_r(mul_r(splat(2u32 as u32), v34), v31);
			v127 = fla((cx.fp as u64).wrapping_add(21596), 104);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(21596)) as *const u8, iota(0), 104);
			v132 = add_r(v124, mul_r(add_r(mul_r(v126, v128), v28), splat(64u32 as u32)));
			v133 = lda_u64(v36, v53);
			sta_u64(add64(v133, cat_w(v132, R([vdupq_n_u32(0); 1]))), v53, v114);
			v137 = lda_u64(v36, v53);
			sta_u64(add64(v137, cat_w(add_r(v132, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v115);
			v142 = lda_u64(v36, v53);
			sta_u64(add64(v142, cat_w(add_r(v132, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v116);
			v147 = lda_u64(v36, v53);
			sta_u64(add64(v147, cat_w(add_r(v132, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v117);
			v152 = lda_u64(v36, v53);
			sta_u64(add64(v152, cat_w(add_r(v132, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v118);
			v157 = lda_u64(v36, v53);
			sta_u64(add64(v157, cat_w(add_r(v132, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v119);
			v162 = lda_u64(v36, v53);
			sta_u32(add64(v162, cat_w(add_r(v132, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v53, v120);
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7214fb1cda0222(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = if51d14082e57a449(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = id80b6058deb5897b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 7] as u32);
											iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7243f7690ec0d3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9e8955a00d9091ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v7, v6);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v40, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = id9e18a0530676d93(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v40, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v40, v39);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v53, v52);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7d28c1e83cf954(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				if v30 {
					if ((0u32 < a3)) {
						(v36, v37, v38, v39, v40) = (v29, 0u32, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
						'l9: loop {
							v41 = add64(v16, splat64(8u64 as u64));
							v43 = (2u32.wrapping_mul(v37) as u64);
							v45 = ld_u16(base_on(&v36, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v43 as u64))), ix_on(v36, a1), 1);
							v47 = bsl_r(v36, v45, v38);
							v51 = (((base_on(&v36, (a4.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v53 = cne_r(v47, splat(v51 as u32));
							v54 = and_r(v36, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v39);
							v56 = orr_r(v40, v54);
							v57 = bic_r(v36, v56);
							v58 = any(&v57);
							if v58 {
								v70 = v37.wrapping_add(1u32);
								if v58 {
									if ((v70 < a3)) {
										(v36, v37, v38, v39, v40) = (v57, v70, v47, v55, v56);
										continue 'l9;
									} else {
										(v60, v61) = (v56, v55);
										break 'b8;
									}
								} else {
									(v60, v61) = (v56, v55);
									break 'b8;
								}
							} else {
								(v60, v61) = (v56, v55);
								break 'b8;
							}
						}
					} else {
						(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v62 = bic_r(v29, v60);
			v63 = bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
			v34 = v63;
			break 'b5;
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ca1b692ca0dd985(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i7ed4fbee080c084e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			i37a5d03e44a12198(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

