//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn if974d3476d58d8e6(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v113: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v115: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v232: bool;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v234: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v177: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v302: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v189: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v258: R<4>;
	let mut v316: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v280: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v328: bool;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v292: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v758: R<4>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v764: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v771: R<2>;
	let mut v772: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v350: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v330: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v545: R<4>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v549: R<4>;
	let mut v551: R<4>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<4>;
	let mut v582: R<4>;
	let mut v583: R<4>;
	let mut v560: R<4>;
	let mut v777: R<4>;
	let mut v778: R<4>;
	let mut v780: R<2>;
	let mut v781: R<4>;
	let mut v783: R<4>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v802: R<4>;
	let mut v792: R<2>;
	let mut v793: R<4>;
	let mut v794: R<4>;
	let mut v773: R<2>;
	let mut v774: R<4>;
	let mut v373: bool;
	let mut v584: bool;
	let mut v561: R<4>;
	let mut v567: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<4>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v803: bool;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v375: R<4>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: bool;
	let mut v805: R<4>;
	let mut v859: R<4>;
	let mut v860: R<4>;
	let mut v862: R<2>;
	let mut v863: R<4>;
	let mut v865: R<4>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v871: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<4>;
	let mut v877: R<4>;
	let mut v878: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v593: R<4>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v605: R<4>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v623: R<4>;
	let mut v628: R<4>;
	let mut v629: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v817: R<4>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v824: R<4>;
	let mut v826: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<4>;
	let mut v833: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v842: R<4>;
	let mut v847: R<4>;
	let mut v848: R<4>;
	let mut v850: R<4>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v806: R<2>;
	let mut v807: R<4>;
	let mut v808: R<2>;
	let mut v879: bool;
	let mut v407: R<4>;
	let mut v411: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v447: R<4>;
	let mut v636: R<2>;
	let mut v653: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v659: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v855: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v881: R<4>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v672: bool;
	let mut v891: R<4>;
	let mut v892: R<4>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v882: R<4>;
	let mut v883: R<2>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v535: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v674: R<4>;
	let mut v898: bool;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v685: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v700: R<4>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v711: R<4>;
	let mut v714: R<4>;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<4>;
	let mut v722: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v731: R<4>;
	let mut v736: R<4>;
	let mut v737: R<4>;
	let mut v739: R<4>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: bool;
	let mut v488: bool;
	let mut v744: R<2>;
	let mut v939: R<2>;
	let mut v943: R<4>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v900: R<2>;
	let mut v902: R<4>;
	let mut v903: R<4>;
	let mut v905: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<4>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v921: R<4>;
	let mut v926: R<4>;
	let mut v927: R<4>;
	let mut v929: R<4>;
	let mut v930: bool;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v955: R<2>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v519: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<2>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 2]);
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
				v92 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v93 = cat_w(v46, R([vdupq_n_u32(0); 2]));
				v95 = lo::<2, 4>(bsl_w(v81, { let w0 = l64(v92); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v96 = add64(v92, splat64(63u64 as u64));
				v98 = add64(bsl_w(v81, { let w0 = l64(v96); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v101 = lt64(v98, cat_w(v50, R([vdupq_n_u32(0); 2])));
				v102 = bic_r(v81, v101);
				v104 = bsl_r(v102, v50, (lo::<2, 4>(v98)));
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
									v125 = i52ee758bb62280e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
									v126 = v125;
									v128 = sub64(v126, v62);
									v129 = v72;
									v130 = and_r(v121, v129);
									v131 = any(&v130);
									if v131 {
										v134 = cat_w(v108, R([vdupq_n_u32(0); 2]));
										v137 = mul64(v134, cat_w((lo::<2, 4>(v66)), R([vdupq_n_u32(0); 2])));
										v138 = cat_w(v108, R([vdupq_n_u32(0); 2]));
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
								v159 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), v93);
								v161 = ge64(v159, add64(v92, splat64(64u64 as u64)));
								v165 = orr_r(v161, ge64(v92, add64(v159, v93)));
								v166 = and_r(v121, v165);
								v167 = bsl_w(v166, splat64(0u64 as u64), v110);
								v168 = bic_r(v121, v166);
								v170 = ge64(v159, v92);
								v171 = and_r(v168, v170);
								v172 = bic_r(v168, v170);
								v177 = bsl_w(v171, shlv64(v156, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v159, v92))), R([vdupq_n_u32(0); 2]))), splat(63))), v111);
								v182 = bsl_w(v172, shrv64(v156, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v92, v159))), R([vdupq_n_u32(0); 2]))), splat(63))), v177);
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
					v205 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v206 = cat_w(v203, R([vdupq_n_u32(0); 2]));
					v208 = lo::<2, 4>(bsl_w(v194, { let w0 = l64(v205); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v209 = add64(v205, splat64(63u64 as u64));
					v211 = add64(bsl_w(v194, { let w0 = l64(v209); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v214 = lt64(v211, cat_w(v58, R([vdupq_n_u32(0); 2])));
					v215 = bic_r(v194, v214);
					v217 = bsl_r(v215, v58, (lo::<2, 4>(v211)));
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
										v245 = i41a4ba74bdb2094a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v241, a0, a3, v227);
										v246 = and_r(v241, v201);
										v247 = bic_r(v241, v201);
										v248 = any(&v246);
										if v248 {
											v251 = i52ee758bb62280e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, a0, a3, v245);
											v252 = v251;
											v255 = bsl_w(v246, sub64(v252, v62), v228);
											v258 = v255;
											break 'b38;
										} else {
											v258 = v228;
											break 'b38;
										}
									}
									v260 = bsl_w(v247, cat_w(v245, R([vdupq_n_u32(0); 2])), v258);
									v262 = mul64(cat_w(v227, R([vdupq_n_u32(0); 2])), v206);
									v264 = ge64(v262, add64(v205, splat64(64u64 as u64)));
									v268 = orr_r(v264, ge64(v205, add64(v262, v206)));
									v269 = and_r(v241, v268);
									v270 = bsl_w(v269, splat64(0u64 as u64), v229);
									v271 = bic_r(v241, v269);
									v273 = ge64(v262, v205);
									v274 = and_r(v271, v273);
									v275 = bic_r(v271, v273);
									v280 = bsl_w(v274, shlv64(v260, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v262, v205))), R([vdupq_n_u32(0); 2]))), splat(63))), v230);
									v285 = bsl_w(v275, shrv64(v260, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v205, v262))), R([vdupq_n_u32(0); 2]))), splat(63))), v280);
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
								v316 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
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
												v350 = lda_u64(add64(v302, cat_w(add_r(add_r(v342, mul_r(v340, v344)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v335);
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
														v394 = lda_u64(add64(v302, cat_w(add_r(v390, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v381);
														v395 = add64(v316, splat64(64u64 as u64));
														v397 = ge64(v394, v395);
														v398 = and_r(v381, v397);
														v399 = orr_r(v362, v398);
														v400 = bic_r(v381, v399);
														v401 = bic_r(v400, v220);
														v402 = any(&v401);
														if v402 {
															v407 = lda_u64(add64(v302, cat_w(v390, R([vdupq_n_u32(0); 2]))), v401);
															v411 = lda_u64(add64(v302, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v401);
															v412 = v411;
															v413 = v407;
															v414 = sub64(v412, v413);
															v415 = { let w0 = l64(v414); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v417 = bsl_r(v401, (lo::<2, 4>(v415)), v363);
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
																		v458 = cat_w(v419, R([vdupq_n_u32(0); 2]));
																		v461 = bsl_r(v452, (lo::<2, 4>(bsl_w(v452, { let w0 = l64(v457); let w1 = l64(v458); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v453);
																		v464 = v461;
																		break 'b108;
																	} else {
																		v464 = v453;
																		break 'b108;
																	}
																}
																v465 = add64(v316, splat64(63u64 as u64));
																v466 = sub64(v465, v394);
																v467 = cat_w(v419, R([vdupq_n_u32(0); 2]));
																v470 = add_r((lo::<2, 4>(bsl_w(v434, { let w0 = l64(v466); let w1 = l64(v467); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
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
																			v497 = i52ee758bb62280e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v492, a0, a3, add_r(v420, v484));
																			v499 = sub64(v497, v413);
																			v502 = add64(v394, mul64(cat_w(v484, R([vdupq_n_u32(0); 2])), v467));
																			v503 = ge64(v502, v395);
																			v507 = orr_r(v503, ge64(v316, add64(v502, v467)));
																			v508 = and_r(v492, v507);
																			v509 = bsl_w(v508, splat64(0u64 as u64), v485);
																			v510 = bic_r(v492, v508);
																			v512 = ge64(v502, v316);
																			v513 = and_r(v510, v512);
																			v514 = bic_r(v510, v512);
																			v519 = bsl_w(v513, shlv64(v499, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v502, v316))), R([vdupq_n_u32(0); 2]))), splat(63))), v486);
																			v524 = bsl_w(v514, shrv64(v499, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v316, v502))), R([vdupq_n_u32(0); 2]))), splat(63))), v519);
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
									v545 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v546 = cat_w(v46, R([vdupq_n_u32(0); 2]));
									v548 = lo::<2, 4>(bsl_w(v540, { let w0 = l64(v545); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v549 = add64(v545, splat64(63u64 as u64));
									v551 = add64(bsl_w(v540, { let w0 = l64(v549); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v554 = lt64(v551, cat_w(v58, R([vdupq_n_u32(0); 2])));
									v555 = bic_r(v540, v554);
									v557 = bsl_r(v555, v58, (lo::<2, 4>(v551)));
									(v579, v580, v581, v582, v583) = (v540, v548, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l60: loop {
										v584 = any(&v579);
										if v584 {
											v587 = clt_r(v580, v557);
											v588 = and_r(v579, v587);
											v589 = any(&v588);
											if v589 {
												v593 = mul64(cat_w(v580, R([vdupq_n_u32(0); 2])), v546);
												v595 = lda_u32(add64(a3, splat64(24u64 as u64)), v588);
												v597 = lda_u32(add64(a3, splat64(28u64 as u64)), v588);
												v602 = lda_u64(add64(v302, cat_w(add_r(v595, mul_r(v580, v597)), R([vdupq_n_u32(0); 2]))), v588);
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
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v593, v545))), R([vdupq_n_u32(0); 2]))), splat(63))), v582);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v545, v593))), R([vdupq_n_u32(0); 2]))), splat(63))), v623);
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
							v561 = cat_w(v58, R([vdupq_n_u32(0); 2]));
							v567 = mul64(add64(shr64(add64(mul64(v561, cat_w(v46, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v569 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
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
										v647 = cat_w(v54, R([vdupq_n_u32(0); 2]));
										v649 = lo::<2, 4>(bsl_w(v641, { let w0 = l64(v646); let w1 = l64(v647); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v652 = v649;
										break 'b89;
									} else {
										v652 = splat(v16 as u32);
										break 'b89;
									}
								}
								v653 = bsl_r(v642, splat(0u32 as u32), v652);
								v655 = sub64(add64(v569, splat64(63u64 as u64)), v567);
								v656 = cat_w(v54, R([vdupq_n_u32(0); 2]));
								v659 = add_r((lo::<2, 4>(bsl_w(v576, { let w0 = l64(v655); let w1 = l64(v656); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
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
												v693 = lda_u64(add64(v302, cat_w(add_r(v689, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v680);
												v694 = v693;
												v697 = lda_u64(add64(v302, cat_w(v689, R([vdupq_n_u32(0); 2]))), v680);
												v699 = sub64(v694, v697);
												v700 = { let w0 = l64(v699); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v702 = bsl_r(v680, (lo::<2, 4>(v700)), v667);
												v704 = bsl_r(v680, sub_r(splat(64u32 as u32), v702), v668);
												v708 = lda_u64(add64(v302, cat_w(add_r(v689, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v680);
												v709 = shl64(v708, (7u64 as u32) % 64);
												v711 = orr_r(v709, cat_w(v704, R([vdupq_n_u32(0); 2])));
												v714 = add64(v567, mul64(cat_w(v666, R([vdupq_n_u32(0); 2])), v656));
												v715 = ge64(v714, v570);
												v719 = orr_r(v715, ge64(v569, add64(v714, v656)));
												v720 = and_r(v680, v719);
												v721 = bsl_w(v720, splat64(0u64 as u64), v669);
												v722 = bic_r(v680, v720);
												v724 = ge64(v714, v569);
												v725 = and_r(v722, v724);
												v726 = bic_r(v722, v724);
												v731 = bsl_w(v725, shlv64(v711, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v714, v569))), R([vdupq_n_u32(0); 2]))), splat(63))), v670);
												v736 = bsl_w(v726, shrv64(v711, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v569, v714))), R([vdupq_n_u32(0); 2]))), splat(63))), v731);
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
								v758 = add64(v754, cat_w(v756, R([vdupq_n_u32(0); 2])));
								v759 = mul_r(splat(8u32 as u32), a5);
								v761 = lda_u32(add64(a0, splat64(304u64 as u64)), v749);
								v764 = add64(v758, cat_w(mul_r(v759, v761), R([vdupq_n_u32(0); 2])));
								v766 = ceq_r(a4, splat(1u32 as u32));
								v767 = and_r(v749, v766);
								v768 = any(&v767);
								if v768 {
									v777 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v778 = cat_w(v46, R([vdupq_n_u32(0); 2]));
									v780 = lo::<2, 4>(bsl_w(v767, { let w0 = l64(v777); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v781 = add64(v777, splat64(63u64 as u64));
									v783 = add64(bsl_w(v767, { let w0 = l64(v781); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v786 = lt64(v783, cat_w(v58, R([vdupq_n_u32(0); 2])));
									v787 = bic_r(v767, v786);
									v789 = bsl_r(v787, v58, (lo::<2, 4>(v783)));
									(v798, v799, v800, v801, v802) = (v767, v780, splat64(v25 as u64), splat64(v25 as u64), v310);
									'l62: loop {
										'b83: {
											v803 = any(&v798);
											if v803 {
												v811 = clt_r(v799, v789);
												v812 = and_r(v798, v811);
												v813 = any(&v812);
												if v813 {
													v817 = mul64(cat_w(v799, R([vdupq_n_u32(0); 2])), v778);
													v821 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v799), R([vdupq_n_u32(0); 2]))), v812);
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
													v842 = bsl_w(v836, shlv64(v824, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v817, v777))), R([vdupq_n_u32(0); 2]))), splat(63))), v801);
													v847 = bsl_w(v837, shrv64(v824, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v777, v817))), R([vdupq_n_u32(0); 2]))), splat(63))), v842);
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
								v859 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v860 = cat_w(v54, R([vdupq_n_u32(0); 2]));
								v862 = lo::<2, 4>(bsl_w(v795, { let w0 = l64(v859); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v863 = add64(v859, splat64(63u64 as u64));
								v865 = add64(bsl_w(v795, { let w0 = l64(v863); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v868 = lt64(v865, cat_w(v50, R([vdupq_n_u32(0); 2])));
								v869 = bic_r(v795, v868);
								v871 = bsl_r(v869, v50, (lo::<2, 4>(v865)));
								(v874, v875, v876, v877, v878) = (v795, v862, splat64(v25 as u64), splat64(v25 as u64), v793);
								'l84: loop {
									'b100: {
										v879 = any(&v874);
										if v879 {
											v886 = clt_r(v875, v871);
											v887 = and_r(v874, v886);
											v888 = any(&v887);
											if v888 {
												v891 = i52ee758bb62280e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v887, a0, a3, v875);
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
																v943 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v939), R([vdupq_n_u32(0); 2]))), v934);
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
													v902 = mul64(cat_w(v875, R([vdupq_n_u32(0); 2])), v860);
													v903 = cat_w(v896, R([vdupq_n_u32(0); 2]));
													v905 = ge64(v902, add64(v859, splat64(64u64 as u64)));
													v909 = orr_r(v905, ge64(v859, add64(v902, v860)));
													v910 = and_r(v900, v909);
													v911 = bsl_w(v910, splat64(0u64 as u64), v876);
													v912 = bic_r(v900, v910);
													v914 = ge64(v902, v859);
													v915 = and_r(v912, v914);
													v916 = bic_r(v912, v914);
													v921 = bsl_w(v915, shlv64(v903, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v902, v859))), R([vdupq_n_u32(0); 2]))), splat(63))), v877);
													v926 = bsl_w(v916, shrv64(v903, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v859, v902))), R([vdupq_n_u32(0); 2]))), splat(63))), v921);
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

/// `state_owner`, called.
pub(super) unsafe fn if985a4598842b976(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 2]);
	(v11, v12, v13, v14, v15, v16, v17, v18) = (v0, a1, splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v11);
			if v19 {
				v25 = cne_r(v12, splat(4294967295u32 as u32));
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = fla((cx.fp as u64).wrapping_add(8960), 80);
					ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v26, a0, v12);
					v32 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v26, 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v26, v35, v13);
					v41 = bsl_r(v26, v37, v14);
					v42 = bsl_r(v26, v39, v15);
					v44 = cge_r(splat(a2 as u32), v40);
					v45 = and_r(v26, v44);
					v47 = clt_r(splat(a2 as u32), v41);
					v48 = and_r(v45, v47);
					v49 = bic_r(v45, v47);
					v51 = bsl_r(v49, splat(4294967295u32 as u32), bsl_r(v48, v12, v16));
					v52 = bsl_r(v45, v51, v17);
					v53 = orr_r(v18, v45);
					v54 = bic_r(v26, v53);
					v55 = bsl_r(v54, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17, v18) = (v54, v55, v40, v41, v42, v51, v52, v53);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v0, v18);
		return bsl_r(v21, splat(4294967295u32 as u32), v17);
	}
}

/// `wave_seed_seed`'s chunk of every lane.
pub(super) unsafe fn if996a766c12d3be0(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ida7f11ca9fcd59fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn if9a2481b73c3d1aa(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib16c0a0128271ea3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i4ca36333a09988c5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i9adaf297f7869e16(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `house_probe_items_inner`, called.
pub(super) unsafe fn if9f6948605b9afae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_cell`, called.
pub(super) unsafe fn ifa366a05c8f38a43(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: i64;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<4>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v253: R<4>;
	let mut v260: R<2>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v249: R<2>;
	let mut v251: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = add64(a1, splat64(16u64 as u64));
			v40 = lda_u64(v39, v38);
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v47 = lda_u32(add64(v40, cat_w(bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v38);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 2])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 2])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = add64(a1, splat64(8u64 as u64));
							v91 = lda_u64(v90, v86);
							v92 = add64(a1, splat64(32u64 as u64));
							v93 = lda_u64(v90, v86);
							v94 = if310f83d29a7f56d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 2])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = add64(a1, splat64(8u64 as u64));
								v113 = lda_u64(v112, v108);
								v114 = add64(a1, splat64(32u64 as u64));
								v115 = lda_u64(v112, v108);
								v116 = ie5b0d1edacba68d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 2])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = i8a9eda39d461de15(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = i8a9eda39d461de15(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i0bd96480cd957b5c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = lda_u64(v39, v208);
												v217 = lda_u32(add64(v212, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v208);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 2])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words2(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = i881b38c30b8f8a04(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, a1, a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = lda_u64(v39, v243);
														v260 = lda_u32(add64(v253, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v243);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 2])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 2])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn ifa3ebb7b6babdbb3(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i0ca6c2f6cd0a00e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan`'s chunk of every lane.
pub(super) unsafe fn ifa965eaf7b8dd557(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	ibbe399a0cf62408a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `enc_of`, called.
pub(super) unsafe fn ifad3c780efe13f73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	'b3: {
		v1 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(12288);
		v18 = (cx.fp as u64).wrapping_add(23552);
		i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v20 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 240);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 240);
		v23 = v17.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v23 as u64) as *mut u8, 104);
		v26 = (((v12.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v16;
			break 'b3;
		} else {
			v31 = v14;
			break 'b3;
		}
	}
	v32 = (cx.fp as u64).wrapping_add(31232);
	v33 = v32.wrapping_add(0u64);
	v34 = v17.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 240);
	v36 = v32.wrapping_add(240u64);
	core::ptr::copy((v23 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
	(((v32.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(v31);
	return ;
}

/// `consolidate_encruns`'s chunk of every lane.
pub(super) unsafe fn ifb0be18aa932e180(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i7680d4ada2530dab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `extra_col`, called.
pub(super) unsafe fn ifb2d70d972008e2c(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v6);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v19, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v19, v35, v18);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v19, v17, v18);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v49, v47);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v6, a1, v5);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `runs_row_digest`, called.
pub(super) unsafe fn ifb373703a5fe9130(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe fn ifb76c0ca8293a693(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `intern_hash_items_inner`, called.
pub(super) unsafe fn ifc035b22f3042954(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i8823a2a8d307961e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe fn ifc2f35ed6fb87714(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn ifc54ebdedc7f2aee(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i268c578ee00e9473(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_first_child`, called.
#[inline]
pub(super) unsafe fn ifc640c69e93ce84d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i6039b9f25f688c80(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `house_header`'s chunk of every lane.
pub(super) unsafe fn ifc7343ba3d933467(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ie08fa7cc3fb5cc33(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_rank_put`, called.
pub(super) unsafe fn ifc8785e48fa36c0b(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn ifd35f4442a7f09c3(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i1c6dc1e71eeb7c4d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn ifd938e66064df2fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6d81a54d447e5a6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64).wrapping_add(14592);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = (cx.fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			i22399b802ce3fb06(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
						continue 'l3;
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

/// `claim`, called.
pub(super) unsafe fn ifdd4f685f4fa5cfb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

