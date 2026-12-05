//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn i1f94d8b30d58d051(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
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
									v125 = i52bae54d2b80b99f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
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
										v245 = i61342d3aa32434ea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v241, a0, a3, v227);
										v246 = and_r(v241, v201);
										v247 = bic_r(v241, v201);
										v248 = any(&v246);
										if v248 {
											v251 = i52bae54d2b80b99f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, a0, a3, v245);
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
																			v497 = i52bae54d2b80b99f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v492, a0, a3, add_r(v420, v484));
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
												v891 = i52bae54d2b80b99f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v887, a0, a3, v875);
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

/// `k0_pass_count_inner`, called.
pub(super) unsafe fn i1fe85d252b2e0db7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: u32;
	let mut v190: R<2>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words2(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v118 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v119 = i67e38734376a172c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(27136), 136);
				zrob((cx.fp as u64).wrapping_add(27136), &v103, 136);
				zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(27168), 136);
				zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(27200), 136);
				zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v103, 64);
				{ let i = words2(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(27264), 136);
				{ let i = words2(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(27268), 136);
				{ let i = words2(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v134 = i0d38a3b47f254450(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(33792);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v151);
						v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32))));
						v162 = add64(splat64(v137 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						{ let i = words2(v160); stj_u32(v103, v166, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v176 = v152.wrapping_add(1u32);
							if v104 {
								if ((v176 < 8u32)) {
									(v151, v152) = (v156, v176);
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
			v170 = cne_r(v134, splat(4294967295u32 as u32));
			v171 = and_r(v103, v170);
			v172 = any(&v171);
			if v172 {
				v186 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v190 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words2(v190); stj_u32(v171, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_net_of`, called.
pub(super) unsafe fn i1ff822851cd3f490(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: i32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v39: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v66: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v97: bool;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v99: R<2>;
	let mut v133: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v123: u32;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v17 = 0i32;
		v18 = (l64(a0)[first(&v4) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			(v34, v35, v36) = (v4, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v53 = lda_u32(add64(a1, splat64(56u64 as u64)), v34);
						v55 = clt_r(splat(v35 as u32), v53);
						v56 = and_r(v34, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, a1, a2, splat(v35 as u32));
							v62 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, 0u64, 0u32, v36, v60);
							v63 = bsl_w(v56, v62, v36);
							if v57 {
								v66 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v56, v66, v63);
								continue 'l3;
							} else {
								v39 = v63;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v39, 24301u64);
				v41 = lda_u64(a0, v4);
				v43 = lda_u64(add64(v41, splat64(616u64 as u64)), v4);
				v45 = add64(v41, v43);
				v46 = lda_u64(a0, v4);
				v48 = lda_u32(add64(v46, splat64(632u64 as u64)), v4);
				v50 = and_r((lo::<2, 4>(v40)), v48);
				(v69, v70, v71, v72, v73) = (v4, v50, splat(v11 as u32), splat(v17 as u32), v8);
				'l12: loop {
					'b16: {
						v77 = { let a = l64(add64(v45, mul64(cat_w(v70, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v69); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v78 = bsl_r(v69, v77, v71);
						v80 = ceq_r(v78, splat(0u32 as u32));
						v81 = and_r(v69, v80);
						v82 = bsl_r(v81, splat((0i64 as i32) as u32), v72);
						v83 = orr_r(v73, v81);
						v84 = bic_r(v69, v83);
						v85 = any(&v84);
						if v85 {
							(v94, v95, v96) = (v84, 0u32, splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v97 = any(&v94);
									if v97 {
										v105 = lda_u32(add64(a1, splat64(56u64 as u64)), v94);
										v108 = and_r(clt_r(splat(v95 as u32), v105), v96);
										v109 = and_r(v94, v108);
										v110 = any(&v109);
										if v110 {
											v113 = lda_u64(a0, v109);
											v115 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v109, v113, sub_r(v78, splat(1u32 as u32)), splat(v95 as u32));
											v116 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v109, a1, a2, splat(v95 as u32));
											v118 = bsl_r(v109, eq64(v115, v116), v96);
											v119 = bic_r(v109, v83);
											v120 = any(&v119);
											if v120 {
												v123 = v95.wrapping_add(1u32);
												(v94, v95, v96) = (v119, v123, v118);
												continue 'l15;
											} else {
												v99 = v118;
												break 'b23;
											}
										} else {
											v99 = v96;
											break 'b23;
										}
									} else {
										v99 = v96;
										break 'b23;
									}
								}
								v100 = v99;
								v101 = and_r(v84, v100);
								v102 = any(&v101);
								if v102 {
									v126 = lda_u64(a0, v101);
									v127 = ic3c4cb46b5a0693f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v101, v126, v70);
									v128 = bsl_r(v101, v127, v82);
									v129 = orr_r(v83, v101);
									(v89, v90) = (v129, v128);
									break 'b16;
								} else {
									(v89, v90) = (v83, v82);
									break 'b16;
								}
							}
						} else {
							(v89, v90) = (v83, v82);
							break 'b16;
						}
					}
					v91 = bic_r(v69, v89);
					v92 = any(&v91);
					if v92 {
						v133 = and_r(add_r(v70, splat(1u32 as u32)), v48);
						if v92 {
							(v69, v70, v71, v72, v73) = (v91, v133, v78, v90, v89);
							continue 'l12;
						} else {
							v32 = v90;
							break 'b4;
						}
					} else {
						v32 = v90;
						break 'b4;
					}
				}
			}
		} else {
			v30 = i8cf836979f396eee(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i1ffcb449ebb69a85(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `order_rank_items`'s chunk of every lane.
pub(super) unsafe fn i20031f61ed490379(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i4babea368cffdfe1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_write`'s chunk of every lane.
pub(super) unsafe fn i2039b7b2ecb94efb(cx: Cx) {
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
	id0bbb072cb00dfbe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i2049aef151b8683a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v439: u32;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: u64;
	let mut v452: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v361: R<2>;
	let mut v362: u32;
	let mut v355: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v317: u32;
	let mut v320: R<4>;
	let mut v363: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v482: R<2>;
	let mut v488: R<2>;
	let mut v494: R<2>;
	let mut v500: R<2>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v531: R<4>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v387: R<4>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v365: R<2>;
	let mut v367: u32;
	let mut v369: R<4>;
	let mut v374: R<4>;
	let mut v375: i32;
	let mut v379: R<2>;
	let mut v402: bool;
	let mut v398: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v549: R<2>;
	let mut v555: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v577: R<4>;
	let mut v580: R<2>;
	let mut v581: u32;
	let mut v393: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v582: bool;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v570: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v428: u32;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v622: R<2>;
	let mut v624: R<4>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v636: u32;
	let mut v637: u64;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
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
				v174 = i941a209dd616bf32(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = i67eda304513c985d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = ib233f4b411fd8461(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = i752352cafc9a4575(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = and_r(v231, v237);
							v239 = orr_r(v186, v238);
							v240 = bic_r(v231, v239);
							v241 = any(&v240);
							if v241 {
								'b25: {
									v248 = mul_r(splat(4u32 as u32), v235);
									v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
									v254 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v251), 1);
									v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v258), 1);
									v264 = add64(v255, sx64(v261));
									v265 = cne_r(v200, splat(268435455u32 as u32));
									v268 = and_r(v265, cne_r(v200, splat(268435454u32 as u32)));
									v269 = and_r(v240, v268);
									v270 = any(&v269);
									if v270 {
										v273 = add_r(splat(5u32 as u32), v175);
										v277 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v269, v273), 4);
										v278 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, 0u32);
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(splat(v297 as u32), v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = i866adb5346b45fc6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v297);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, splat(v297 as u32), v311);
														v313 = bic_r(v307, v239);
														v314 = any(&v313);
														if v314 {
															v317 = v297.wrapping_add(1u32);
															(v296, v297) = (v313, v317);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v300 = bic_r(v269, v239);
												v301 = v227;
												v302 = and_r(v300, v301);
												v303 = any(&v302);
												if v303 {
													v320 = i4ceb0647b0ac5256(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v320);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v325 = eq64(v255, splat64((0i64 as i64) as u64));
											v326 = bic_r(v300, v325);
											v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v330 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v336 = v328;
											sta_u32(v335, v300, v336);
											i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v336);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
								v286 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v283), 1);
								v287 = eq64(v255, v264);
								v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
								v291 = and_r(v240, v290);
								v292 = orr_r(v239, v291);
								v293 = bic_r(v240, v292);
								v294 = any(&v293);
								if v294 {
									'b45: {
										v340 = i3d5c83a57c753650(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v341 = add_r(splat(5u32 as u32), v340);
										v345 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v341), 4);
										v346 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v345);
										v348 = lt64s(splat64((0i64 as i64) as u64), v255);
										v349 = and_r(v293, v348);
										v350 = any(&v349);
										if v350 {
											(v361, v362) = (v349, 0u32);
											'l44: loop {
												'b58: {
													v363 = any(&v361);
													if v363 {
														v382 = clt_r(splat(v362 as u32), v204);
														v383 = and_r(v361, v382);
														v384 = any(&v383);
														if v384 {
															v387 = i866adb5346b45fc6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v76, v137, v140, v143, v146, v205, v149, v104, v199, v362);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v346, v286, splat(v362 as u32), v387);
															v389 = bic_r(v383, v292);
															v390 = any(&v389);
															if v390 {
																v393 = v362.wrapping_add(1u32);
																(v361, v362) = (v389, v393);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v365 = bic_r(v349, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v365, v346, v286, v204, v255);
												v367 = ((-1i64 as i32) as u32);
												v369 = lda_u64(add64(v346, splat64(600u64 as u64)), v365);
												v374 = add64(v346, add64(v369, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
												v375 = (v367 as i32);
												sta_u32(v374, v365, splat(v375 as u32));
												i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v365, v346, v286, splat(v375 as u32));
												v379 = bsl_r(v365, add_r(v286, splat(1u32 as u32)), v286);
												v355 = v379;
												break 'b45;
											}
										} else {
											v355 = v286;
											break 'b45;
										}
									}
									'b60: {
										v357 = lt64s(splat64((0i64 as i64) as u64), v264);
										v358 = and_r(v293, v357);
										v359 = any(&v358);
										if v359 {
											(v400, v401) = (v358, 0u32);
											'l59: loop {
												'b73: {
													v402 = any(&v400);
													if v402 {
														v417 = clt_r(splat(v401 as u32), v204);
														v418 = and_r(v400, v417);
														v419 = any(&v418);
														if v419 {
															v422 = i866adb5346b45fc6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v76, v137, v140, v143, v146, v205, v149, v104, v199, v401);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v346, v355, splat(v401 as u32), v422);
															v424 = bic_r(v418, v292);
															v425 = any(&v424);
															if v425 {
																v428 = v401.wrapping_add(1u32);
																(v400, v401) = (v424, v428);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v404 = bic_r(v358, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v404, v346, v355, v204, v264);
												v407 = lda_u64(add64(v346, splat64(600u64 as u64)), v404);
												sta_u32(add64(v346, add64(v407, cat_w(mul_r(splat(4u32 as u32), v355), R([vdupq_n_u32(0); 2])))), v404, splat((1i64 as i32) as u32));
												i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v404, v346, v355, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v398 = orr_r(v292, v293);
									v244 = v398;
									break 'b19;
								} else {
									v244 = v292;
									break 'b19;
								}
							} else {
								v244 = v239;
								break 'b19;
							}
						} else {
							v244 = v186;
							break 'b19;
						}
					}
					v245 = bic_r(v187, v244);
					v246 = any(&v245);
					if v246 {
						v432 = ceq_r(v200, splat(268435455u32 as u32));
						v433 = and_r(v245, v432);
						v434 = orr_r(v244, v433);
						v435 = bic_r(v245, v434);
						v436 = any(&v435);
						if v436 {
							'b39: {
								v439 = (((v153 as u64)) as *const u32).read_unaligned();
								v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v439 as u32), v104), splat(2u32 as u32))));
								v446 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v435, v443), 1);
								v448 = v446;
								v449 = v227;
								v450 = and_r(v435, v449);
								v451 = (cx.fp as u64).wrapping_add(23584);
								v452 = (((base_on(&v450, (v451 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = and_r(v227, splat(if ((v452 != 0u32)) { u32::MAX } else { 0 }));
								v455 = v454;
								v456 = and_r(v435, v455);
								v457 = any(&v456);
								if v457 {
									v460 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v461 = i8614e37a7c4fae1a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, v76, v137, v140, v143, v146, v205, v149, v104, v199, v460);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v464 = v448;
								v466 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v467 = and_r(v435, v466);
								v468 = any(&v467);
								if v468 {
									'b61: {
										v470 = (((v206 as u64)) as *const u32).read_unaligned();
										v471 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v470);
										v472 = i756e6dd499bb57db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v473 = mul_r(splat(8u32 as u32), v200);
										v476 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(0u32 as u32))));
										{ let i = words2(v476); stj_u32(v467, v174, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(1u32 as u32))));
										{ let i = words2(v482); stj_u32(v467, v472, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(2u32 as u32))));
										{ let i = words2(v488); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(3u32 as u32))));
										{ let i = words2(v494); stj_u32(v467, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(4u32 as u32))));
										v502 = add64(splat64(v471 as u64), cat_w(v500, R([vdupq_n_u32(0); 2])));
										v503 = and_r(v467, v455);
										v504 = bic_r(v467, v455);
										v505 = any(&v503);
										if v505 {
											v512 = mul_r(splat(8u32 as u32), v174);
											v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
											v518 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v515), 1);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v521), 1);
											v525 = sub_r(v524, splat(1u32 as u32));
											v526 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v503, 176);
											v528 = icdf33c397135a440(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v518, v472);
											v529 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i56afcee7f8e640bd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v528);
											v531 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v503, 80);
											v533 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v529, v472, v525);
											v534 = lo::<2, 4>(v533);
											v537 = v534;
											break 'b61;
										} else {
											v537 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v500); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), v537), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(5u32 as u32))));
										v544 = add64(splat64(v471 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v542); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(6u32 as u32))));
										{ let i = words2(v549); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(7u32 as u32))));
										{ let i = words2(v555); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v505 {
											v560 = (((v209 as u64)) as *const u32).read_unaligned();
											v561 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v560);
											v562 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v564 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i01c0d96b0d1cdef3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v146, v205, v561, v175, v562, v204, false, orr_r(v564, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v570 = orr_r(v434, v467);
									v508 = v570;
									break 'b55;
								} else {
									v508 = v434;
									break 'b55;
								}
							}
							v509 = bic_r(v435, v508);
							v510 = any(&v509);
							if v510 {
								v572 = add_r(splat(5u32 as u32), v175);
								v576 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v509, v572), 4);
								v577 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v576);
								(v580, v581) = (v509, 0u32);
								'l70: loop {
									'b81: {
										v582 = any(&v580);
										if v582 {
											v589 = clt_r(splat(v581 as u32), v204);
											v590 = and_r(v580, v589);
											v591 = any(&v590);
											if v591 {
												v594 = i866adb5346b45fc6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v104, v199, v581);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v577, v200, splat(v581 as u32), v594);
												v596 = bic_r(v590, v508);
												v597 = any(&v596);
												if v597 {
													v600 = v581.wrapping_add(1u32);
													(v580, v581) = (v596, v600);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v584 = and_r(v509, v449);
										v585 = bic_r(v509, v449);
										v586 = any(&v584);
										if v586 {
											v603 = i00df6bb6faeba488(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v137, v146, v149, v104, v171, v173);
											v604 = i48e90ed3d02a7b2a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v603, v171, v173);
											v607 = v604;
											break 'b86;
										} else {
											v607 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v608 = bsl_r(v585, splat(4294967295u32 as u32), v607);
										if v586 {
											v613 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v608), splat(2u32 as u32))));
											v616 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v584, v613), 1);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v577, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v616), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v622 = v464;
										v624 = lda_u64(add64(v577, splat64(600u64 as u64)), v509);
										v629 = add64(v577, add64(v624, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v630 = v622;
										sta_u32(v629, v509, v630);
										i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v509, v577, v200, v630);
										v633 = and_r(v509, v455);
										v634 = any(&v633);
										if v634 {
											v636 = (((v209 as u64)) as *const u32).read_unaligned();
											v637 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v636);
											v638 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v639 = i756e6dd499bb57db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v640 = cne_r(v639, splat(4294967295u32 as u32));
											v641 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i1a659118a402a277(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v146, v205, v637, v175, v638, v204, v640, orr_r(v641, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v649 = and_r(v454, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v650 = and_r(v509, v649);
									v651 = any(&v650);
									if v651 {
										v653 = (((v209 as u64)) as *const u32).read_unaligned();
										v654 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v653);
										v655 = (((v206 as u64)) as *const u32).read_unaligned();
										v656 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v655);
										v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i308ce5df755b6d04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v654 as u64), splat(v658 as u32), v175, v577, v200);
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

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn i204fe13cb17fb079(cx: Cx) {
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
	ida0f5387069adb85(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn i206530c751c9bc29(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<4>;
	let mut v34: R<2>;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
	v20 = lo::<2, 4>(shr64(mul64(v11, cat_w(v16, R([vdupq_n_u32(0); 2]))), (35u64 as u32) % 64));
	v25 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
	v29 = shl64(cat_w(add_r(v25, mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, v34)), R([vdupq_n_u32(0); 2])));
}

/// `i128_min`, called.
pub(super) unsafe fn i209a5ef63f1fec6b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a1, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a1, v15);
	v17 = lda_u64(a0, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v4, v23);
	v31 = lda_u64(v6, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `consolidate_pscan_inner`, called.
pub(super) unsafe fn i20a4af09b8508e55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v57);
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
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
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
			v120 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v121 = fla((cx.fp as u64).wrapping_add(27648), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i7329f8ee1269d304(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v142, v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			icc266b2b4afb89ce(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v126, v138, a30, a31, a27, v76);
			i616928557b40ebd4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v126, v139, a30, a31, a28);
			return ;
		}
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn i20aa49713f43ae19(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i25201d648b84d360(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = (!a3);
							if v59 {
								v62 = lt64s(splat64(a4 as u64), v53);
								v63 = eq64(splat64(a4 as u64), v53);
								v67 = bsl_r(v43, orr_r(v62, and_r(v63, lt64s(splat64(a5 as u64), v58))), v35);
								v69 = bsl_r(v43, ceq_r(v67, R([vdupq_n_u32(0); 2])), splat(if v59 { u32::MAX } else { 0 }));
								(v72, v73) = (v69, v67);
								break 'b11;
							} else {
								(v72, v73) = (splat(if v59 { u32::MAX } else { 0 }), v35);
								break 'b11;
							}
						}
						'b16: {
							v74 = v72;
							v75 = and_r(v43, v74);
							v76 = bic_r(v43, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v79 = ceq_r(v36, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v76, v80);
									v82 = any(&v81);
									if v82 {
										v89 = lt64s(v53, v37);
										v90 = eq64(v53, v37);
										v94 = bsl_r(v81, orr_r(v89, and_r(v90, lt64s(v58, v38))), v79);
										v97 = v94;
										break 'b17;
									} else {
										v97 = v79;
										break 'b17;
									}
								}
								v98 = v97;
								v99 = and_r(v76, v98);
								v100 = bsl_r(v99, v32, v36);
								v101 = bsl_w(v99, v53, v37);
								v102 = bsl_w(v99, v58, v38);
								(v85, v86, v87) = (v100, v101, v102);
								break 'b16;
							} else {
								(v85, v86, v87) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v104 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v104, v53, v58, v73, v85, v86, v87);
							continue 'l4;
						} else {
							v29 = v85;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

