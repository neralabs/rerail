//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn i46ec62a04d30a857(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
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
									v125 = i6a6dd5b5b547730b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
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
										v245 = i5679c323daf41630(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v241, a0, a3, v227);
										v246 = and_r(v241, v201);
										v247 = bic_r(v241, v201);
										v248 = any(&v246);
										if v248 {
											v251 = i6a6dd5b5b547730b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, a0, a3, v245);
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
																			v497 = i6a6dd5b5b547730b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v492, a0, a3, add_r(v420, v484));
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
												v891 = i6a6dd5b5b547730b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v887, a0, a3, v875);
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

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn i46ff64fc914de73b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i44fec3dbcf7f9029(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `house_hash_items_n`, called.
pub(super) unsafe fn i4708ef3adaf0928f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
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
		v9 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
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

/// `wv_known_mask`, called.
pub(super) unsafe fn i475298e41aafff84(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(splat(v13 as u32), v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v13))) as u32)), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, splat(1u32.wrapping_shl(v13 as u32) as u32)), v17);
					if v30 {
						v54 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15, v16, v17) = (v29, v54, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i4761d948c4143cfc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i71488c286de1c216(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i4f4a14a08a26f34a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `wv_port`, called.
pub(super) unsafe fn i47b6f9e6ebdf8b92(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v15 = i27241b9243ea8e06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
		v24 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i68d2e203a460801b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `k0_pass_clear_items`'s chunk of every lane.
pub(super) unsafe fn i47bae0e462cc3ed4(cx: Cx) {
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
	ib56fa2eb406f5ae0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_count_inner`, called.
pub(super) unsafe fn i47c592d2b0501757(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 2]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (cx.fp as u64).wrapping_add(19968);
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				v128 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v128);
				iff973bbf1f9a4cb4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe fn i47ebc31b9097e34d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = i206530c751c9bc29(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i6984f712afafa05a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `clif_f17_end_stated`, called.
#[inline]
pub(super) unsafe fn i486f702d88812ebe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = iaa2054770d0d4436(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i47ebc31b9097e34d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `sk_remove`, called.
pub(super) unsafe fn i487c08fdb198f19e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v50: R<2>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v233: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v138: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v154: u64;
	let mut v156: i64;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v173: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: i64;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v223: u32;
	let mut v192: bool;
	let mut v226: u64;
	let mut v227: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<2, 4>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				ie3929b471466f316(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					ibaba9790513dbf5e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = i28b95d0ae37e1def(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v138 = v129.wrapping_add(1u32);
											if v89 {
												if ((v138 < 256u32)) {
													v129 = v138;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v89 {
								v159 = a0.wrapping_add(16u64);
								v160 = (((v159 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v160)) {
									(v146, v147, v148, v149, v150) = (v88, 0u32, splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									'l36: loop {
										'b39: {
											v151 = a0.wrapping_add(1360u64);
											v154 = v151.wrapping_add((((v147 as u64)).wrapping_mul(16u64)));
											v156 = (((base_on(&v146, (v154.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v156 <= (0i64 as i64))) {
												(v166, v167, v168) = (v148, v149, v150);
												break 'b39;
											} else {
												v173 = any(&v146);
												if v173 {
													v176 = (((v154.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
													v178 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v146, 0u64, 0u32, ((v176 as u64)));
													v179 = bsl_w(v146, splat64(v178 as u64), v148);
													v181 = v179;
													v184 = bsl_r(v146, (lo::<2, 4>(shr64(v181, (56u64 as u32) % 64))), v149);
													v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
													(v189, v190, v191) = (v146, v186, splat(0u32 as u32));
													'l44: loop {
														'b53: {
															v192 = any(&v189);
															if v192 {
																v208 = eq64(and_r(v190, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
																v209 = and_r(v189, v208);
																v210 = any(&v209);
																if v210 {
																	v214 = bsl_w(v209, shl64(v190, (1u64 as u32) % 64), v190);
																	v216 = bsl_r(v209, add_r(v191, splat(1u32 as u32)), v191);
																	(v189, v190, v191) = (v209, v214, v216);
																	continue 'l44;
																} else {
																	break 'b53;
																}
															} else {
																break 'b53;
															}
														}
														v195 = bsl_r(v146, add_r(v191, splat(1u32 as u32)), v150);
														v196 = a0.wrapping_add(80u64);
														v198 = add64(splat64(v196 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
														v199 = ld_u8((0u64.wrapping_add((v196 as u64))) as *const u8, ix_on(v146, v184), 1);
														v202 = cgt_r(v195, v199);
														v203 = and_r(v146, v202);
														v204 = any(&v203);
														if v204 {
															{ let i = words2(v184); stj_u8(v203, and_r(v195, splat(0xff)), |j| ((0u64.wrapping_add((v196 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v166, v167, v168) = (v179, v184, v195);
															break 'b39;
														} else {
															(v166, v167, v168) = (v179, v184, v195);
															break 'b39;
														}
													}
												} else {
													(v166, v167, v168) = (v148, v149, v150);
													break 'b39;
												}
											}
										}
										v169 = bic_r(v146, v87);
										v170 = any(&v169);
										if v170 {
											v223 = v147.wrapping_add(1u32);
											if v170 {
												v226 = (v223 as u64);
												v227 = (((v159 as u64)) as *const u64).read_unaligned();
												if ((v226 < v227)) {
													(v146, v147, v148, v149, v150) = (v169, v223, v166, v167, v168);
													continue 'l36;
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
					} else {
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words2(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = i4da410534612b8c7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words2(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `enc_resid`, called.
pub(super) unsafe fn i4899ec5747c1e171(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((cx.fp as u64).wrapping_add(6144), 16);
	v13 = add64(v12, splat64(0u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v10, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = add64(v12, splat64(8u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v11, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v20 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v22 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v23 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i22be0ea47e9b7493(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v25 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v31 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v32 = add64(v20, v28);
	{ let i = words2(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	{ let i = words2(iota(0)); stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, v47, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v52 = fla((cx.fp as u64).wrapping_add(3584), 16);
	i6f6cc3cc63319a25(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, v50, v31);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v55 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `work_of`, called.
pub(super) unsafe fn i48db5d7714964cb4(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(3072), 64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v26 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v29, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v47, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v53, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v61, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v64, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	return ;
}

/// `rel_create`, called.
pub(super) unsafe fn i4902a23d12d5ec96(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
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
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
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
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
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

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i491c2b5cef4a15bd(cx: Cx) {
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
	i59ff898f4d0cec65(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_put`, called.
pub(super) unsafe fn i493875c09848d51e(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v112: R<2>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(32u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 32);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 32);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v57 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 32);
				v58 = add64(a0, splat64(64u64 as u64));
				v60 = add64(v58, splat64(v29.wrapping_mul(8u64) as u64));
				v61 = lda_u64(v60, v36);
				v62 = lda_u32(v31, v36);
				i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v61, v62, splat(0u32 as u32), a2);
				v64 = lda_u64(v60, v36);
				v65 = lda_u32(v31, v36);
				i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v64, v65, splat(1u32 as u32), a3);
				v68 = cgt_r(v57, splat(2u32 as u32));
				v69 = and_r(v36, v68);
				v70 = any(&v69);
				if v70 {
					v78 = lda_u64(v60, v69);
					v79 = lda_u32(v31, v69);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v69, v78, v79, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v84 = cgt_r(v57, splat(3u32 as u32));
				v85 = and_r(v36, v84);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v60, v85);
					v89 = lda_u32(v31, v85);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v88, v89, splat(3u32 as u32), splat64(a5 as u64));
					v91 = lda_u64(v60, v85);
					v92 = lda_u32(v31, v85);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v91, v92, splat(4u32 as u32), a6);
					v94 = lda_u64(v60, v85);
					v95 = lda_u32(v31, v85);
					i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v94, v95, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v99 = lda_u64(v60, v36);
			v100 = lda_u32(v31, v36);
			v102 = lda_u32(add64(a0, splat64(132u64 as u64)), v36);
			v104 = lda_u64(add64(v99, splat64(600u64 as u64)), v36);
			sta_u32(add64(v99, add64(v104, cat_w(mul_r(splat(4u32 as u32), v100), R([vdupq_n_u32(0); 2])))), v36, v102);
			i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v99, v100, v102);
			v112 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v112, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v73 = add64(a0, splat64(v30 as u64));
	v74 = lda_u32(v73, v1);
	sta_u32(v73, v1, add_r(v74, splat(1u32 as u32)));
	return ;
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i494dbf15fc98c5aa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i76b7d594be1e1358(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7277ad11ecad6da1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `cache_find`, called.
pub(super) unsafe fn i49895d86fc26dd43(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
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
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = id0fef61f8b974165(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i6e5fb13b66fc8a82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i499a1d1447ef29ab(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i6a385537b31c0147(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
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
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `extra_col`, called.
pub(super) unsafe fn i49cf3ea861372c33(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: u8;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v55: u32;
	let mut v58: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20, v21) = (v1, 0u32, splat(v5 as u32), a1, splat(v5 as u32), v6);
			'l3: loop {
				v23 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
				v26 = (((base_on(&v16, (a0.wrapping_add(((v23 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v27 = bsl_r(v16, splat(v26 as u32), v18);
				v28 = ceq_r(v27, splat(32u32 as u32));
				v29 = v28;
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, sub_r(v19, splat(1u32 as u32)), v19);
				v35 = bsl_r(v30, ceq_r(v19, splat(0u32 as u32)), v28);
				v36 = and_r(v16, v35);
				v40 = (((base_on(&v36, (a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v42 = bsl_r(v36, splat(((v40 as u32)) as u32), v20);
				v43 = orr_r(v21, v36);
				v44 = bic_r(v16, v43);
				v45 = any(&v44);
				if v45 {
					v55 = v17.wrapping_add(1u32);
					if v45 {
						v58 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v55 < v58)) {
							(v16, v17, v18, v19, v20, v21) = (v44, v55, v27, v32, v42, v43);
							continue 'l3;
						} else {
							(v47, v48, v49) = (v43, v32, v42);
							break 'b4;
						}
					} else {
						(v47, v48, v49) = (v43, v32, v42);
						break 'b4;
					}
				} else {
					(v47, v48, v49) = (v43, v32, v42);
					break 'b4;
				}
			}
		} else {
			(v47, v48, v49) = (v6, a1, splat(v5 as u32));
			break 'b4;
		}
	}
	v50 = bic_r(v1, v47);
	return bsl_r(v50, v48, v49);
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `seq_val`, called.
pub(super) unsafe fn i49d29d09765bedd6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: i64;
	let mut v14: i64;
	let mut v15: i64;
	let mut v18: i64;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = ib771ba09190c7826(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i5e46e47685ff1e4c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = ie425826b66c95d99(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `wave_filter_scan`'s chunk of every lane.
pub(super) unsafe fn i49d3336260ab2697(cx: Cx) {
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
	i9cbb7f59b5be0095(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_map_entry`, called.
pub(super) unsafe fn i49dbfcc0f9de5bb0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v31: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i4a3c20478ad36ed3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 2]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = iafe7772d06d208b9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn i49f235436e51a34f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = ibc425b5a4559a6af(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

