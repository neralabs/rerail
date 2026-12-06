//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn i654083a05fb70492(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v119: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v121: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v238: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v240: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v195: R<2>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v320: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v286: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v332: bool;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v298: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v758: u64;
	let mut v762: R<4>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v769: R<2>;
	let mut v770: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v334: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v564: R<4>;
	let mut v775: R<4>;
	let mut v776: R<4>;
	let mut v778: R<2>;
	let mut v779: R<4>;
	let mut v781: R<4>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v800: R<4>;
	let mut v790: R<2>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v771: R<2>;
	let mut v772: R<4>;
	let mut v377: bool;
	let mut v588: bool;
	let mut v565: R<4>;
	let mut v571: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v801: bool;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v379: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v803: R<4>;
	let mut v857: R<4>;
	let mut v858: R<4>;
	let mut v860: R<2>;
	let mut v861: R<4>;
	let mut v863: R<4>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<4>;
	let mut v875: R<4>;
	let mut v876: R<4>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v609: R<4>;
	let mut v611: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v627: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v650: R<4>;
	let mut v651: R<4>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v815: R<4>;
	let mut v819: R<4>;
	let mut v820: R<4>;
	let mut v822: R<4>;
	let mut v824: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<4>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v840: R<4>;
	let mut v845: R<4>;
	let mut v846: R<4>;
	let mut v848: R<4>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v804: R<2>;
	let mut v805: R<4>;
	let mut v806: R<2>;
	let mut v877: bool;
	let mut v411: R<4>;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v640: R<2>;
	let mut v657: R<2>;
	let mut v659: R<4>;
	let mut v660: R<4>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<4>;
	let mut v674: R<4>;
	let mut v675: R<4>;
	let mut v853: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: bool;
	let mut v879: R<4>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v676: bool;
	let mut v889: R<4>;
	let mut v890: R<4>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v880: R<4>;
	let mut v881: R<2>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v539: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v678: R<4>;
	let mut v896: bool;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v697: R<4>;
	let mut v698: R<4>;
	let mut v701: R<4>;
	let mut v703: R<4>;
	let mut v704: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v715: R<4>;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<4>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v735: R<4>;
	let mut v740: R<4>;
	let mut v741: R<4>;
	let mut v743: R<4>;
	let mut v744: R<2>;
	let mut v745: bool;
	let mut v679: R<4>;
	let mut v680: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: bool;
	let mut v492: bool;
	let mut v748: R<2>;
	let mut v937: R<2>;
	let mut v941: R<4>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v898: R<2>;
	let mut v900: R<4>;
	let mut v901: R<4>;
	let mut v903: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<4>;
	let mut v910: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v919: R<4>;
	let mut v924: R<4>;
	let mut v925: R<4>;
	let mut v927: R<4>;
	let mut v928: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v953: R<2>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v506: R<4>;
	let mut v507: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v529: R<4>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v536: R<2>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 2]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(a2, splat(0u32 as u32));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v45), 1);
		v49 = add_r(a2, splat(4u32 as u32));
		v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(8u32 as u32));
		v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(12u32 as u32));
		v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(16u32 as u32));
		v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(24u32 as u32));
		v68 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(32u32 as u32));
		v72 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(40u32 as u32));
		v76 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = ceq_r(v48, splat(1u32 as u32));
		v78 = ceq_r(v48, splat(3u32 as u32));
		v80 = orr_r(v77, v78);
		v81 = and_r(v7, v80);
		v82 = any(&v81);
		if v82 {
			v85 = ceq_r(v52, splat(0u32 as u32));
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v86);
			v88 = any(&v87);
			if v88 {
				v98 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v99 = cat_w(v52, R([vdupq_n_u32(0); 2]));
				v101 = lo::<2, 4>(bsl_w(v87, { let w0 = l64(v98); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v102 = add64(v98, splat64(63u64 as u64));
				v104 = add64(bsl_w(v87, { let w0 = l64(v102); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v107 = lt64(v104, cat_w(v56, R([vdupq_n_u32(0); 2])));
				v108 = bic_r(v87, v107);
				v110 = bsl_r(v108, v56, (lo::<2, 4>(v104)));
				(v113, v114, v115, v116, v117, v118) = (v87, v101, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v113);
						if v119 {
							v126 = clt_r(v114, v110);
							v127 = and_r(v113, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i8979000dbe28a445(cx, fp.wrapping_add(20480), v127, splat64(a0 as u64), a3, v114);
									v132 = v131;
									v134 = sub64(v132, v68);
									v135 = v78;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v114, R([vdupq_n_u32(0); 2]));
										v143 = mul64(v140, cat_w((lo::<2, 4>(v72)), R([vdupq_n_u32(0); 2])));
										v144 = cat_w(v114, R([vdupq_n_u32(0); 2]));
										v150 = shl64(mul64(v144, sar64(v72, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v154 = bsl_w(v136, add64(v150, shr64(v143, (16u64 as u32) % 64)), v115);
										v156 = sub64(v134, v154);
										v159 = bsl_w(v136, sub64(v156, v76), v134);
										(v162, v163) = (v159, v154);
										break 'b25;
									} else {
										(v162, v163) = (v134, v115);
										break 'b25;
									}
								}
								v165 = mul64(cat_w(v114, R([vdupq_n_u32(0); 2])), v99);
								v167 = ge64(v165, add64(v98, splat64(64u64 as u64)));
								v171 = orr_r(v167, ge64(v98, add64(v165, v99)));
								v172 = and_r(v127, v171);
								v173 = bsl_w(v172, splat64(0u64 as u64), v116);
								v174 = bic_r(v127, v172);
								v176 = ge64(v165, v98);
								v177 = and_r(v174, v176);
								v178 = bic_r(v174, v176);
								v183 = bsl_w(v177, shlv64(v162, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v165, v98))), R([vdupq_n_u32(0); 2]))), splat(63))), v117);
								v188 = bsl_w(v178, shrv64(v162, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v98, v165))), R([vdupq_n_u32(0); 2]))), splat(63))), v183);
								v189 = bsl_w(v174, v188, v173);
								v191 = bsl_w(v127, orr_r(v118, v189), v118);
								v192 = bic_r(v127, v86);
								v193 = any(&v192);
								if v193 {
									v195 = add_r(v114, splat(1u32 as u32));
									(v113, v114, v115, v116, v117, v118) = (v192, v195, v163, v189, v188, v191);
									continue 'l6;
								} else {
									v121 = v191;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v87, v121, splat64(0u64 as u64));
					v123 = orr_r(v86, v87);
					(v91, v92, v93) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v91, v92, v93) = (v86, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v94 = bic_r(v7, v91);
		v95 = any(&v94);
		if v95 {
			'b18: {
				v199 = ceq_r(v48, splat(2u32 as u32));
				v200 = and_r(v94, v199);
				v201 = any(&v200);
				if v201 {
					v207 = ceq_r(a4, splat(0u32 as u32));
					v208 = bic_r(v200, v207);
					v209 = bsl_r(v208, v60, v52);
					v211 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v212 = cat_w(v209, R([vdupq_n_u32(0); 2]));
					v214 = lo::<2, 4>(bsl_w(v200, { let w0 = l64(v211); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v215 = add64(v211, splat64(63u64 as u64));
					v217 = add64(bsl_w(v200, { let w0 = l64(v215); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v220 = lt64(v217, cat_w(v64, R([vdupq_n_u32(0); 2])));
					v221 = bic_r(v200, v220);
					v223 = bsl_r(v221, v64, (lo::<2, 4>(v217)));
					(v232, v233, v234, v235, v236, v237) = (v200, v214, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v92);
					'l17: loop {
						'b28: {
							v238 = any(&v232);
							if v238 {
								v246 = clt_r(v233, v223);
								v247 = and_r(v232, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = i018b744b8d8b1861(cx, fp.wrapping_add(20480), v247, splat64(a0 as u64), a3, v233);
										v252 = and_r(v247, v207);
										v253 = bic_r(v247, v207);
										v254 = any(&v252);
										if v254 {
											v257 = i69e875e057379dba(cx, fp.wrapping_add(20480), v252, a0, a3, v251);
											v258 = v257;
											v261 = bsl_w(v252, sub64(v258, v68), v234);
											v264 = v261;
											break 'b38;
										} else {
											v264 = v234;
											break 'b38;
										}
									}
									v266 = bsl_w(v253, cat_w(v251, R([vdupq_n_u32(0); 2])), v264);
									v268 = mul64(cat_w(v233, R([vdupq_n_u32(0); 2])), v212);
									v270 = ge64(v268, add64(v211, splat64(64u64 as u64)));
									v274 = orr_r(v270, ge64(v211, add64(v268, v212)));
									v275 = and_r(v247, v274);
									v276 = bsl_w(v275, splat64(0u64 as u64), v235);
									v277 = bic_r(v247, v275);
									v279 = ge64(v268, v211);
									v280 = and_r(v277, v279);
									v281 = bic_r(v277, v279);
									v286 = bsl_w(v280, shlv64(v266, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v268, v211))), R([vdupq_n_u32(0); 2]))), splat(63))), v236);
									v291 = bsl_w(v281, shrv64(v266, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v211, v268))), R([vdupq_n_u32(0); 2]))), splat(63))), v286);
									v292 = bsl_w(v277, v291, v276);
									v294 = bsl_w(v247, orr_r(v237, v292), v237);
									v295 = bic_r(v247, v91);
									v296 = any(&v295);
									if v296 {
										v298 = add_r(v233, splat(1u32 as u32));
										(v232, v233, v234, v235, v236, v237) = (v295, v298, v266, v292, v291, v294);
										continue 'l17;
									} else {
										v240 = v294;
										break 'b28;
									}
								} else {
									v240 = v237;
									break 'b28;
								}
							} else {
								v240 = v237;
								break 'b28;
							}
						}
						v241 = bic_r(v200, v91);
						v242 = bsl_w(v241, v240, v93);
						v243 = orr_r(v91, v241);
						(v226, v227, v228) = (v243, v240, v242);
						break 'b18;
					}
				} else {
					(v226, v227, v228) = (v91, v92, v93);
					break 'b18;
				}
			}
			v229 = bic_r(v94, v226);
			v230 = any(&v229);
			if v230 {
				'b37: {
					v302 = ceq_r(v48, splat(4u32 as u32));
					v303 = and_r(v229, v302);
					v304 = any(&v303);
					if v304 {
						'b40: {
							v308 = ceq_r(a4, splat(0u32 as u32));
							v309 = and_r(v303, v308);
							v310 = any(&v309);
							if v310 {
								v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v329, v330, v331) = (v309, v64, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v332 = any(&v329);
										if v332 {
											v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
											v339 = and_r(v329, v338);
											v340 = any(&v339);
											if v340 {
												v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
												v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
												v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
												v351 = add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32));
												v354 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v339, v351), 1);
												v356 = ge64(v320, v354);
												v357 = and_r(v339, v356);
												v358 = bic_r(v339, v356);
												v359 = bsl_r(v357, v344, v331);
												v360 = bsl_r(v358, v344, v330);
												v361 = bic_r(v339, v226);
												(v329, v330, v331) = (v361, v360, v359);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v334 = bic_r(v309, v226);
									(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v334, v331, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v227);
									'l59: loop {
										'b76: {
											v377 = any(&v364);
											if v377 {
												v384 = clt_r(v365, v64);
												v385 = and_r(v364, v384);
												v386 = any(&v385);
												if v386 {
													'b96: {
														v390 = lda_u32(add64(a3, splat64(24u64 as u64)), v385);
														v392 = lda_u32(add64(a3, splat64(28u64 as u64)), v385);
														v394 = add_r(v390, mul_r(v365, v392));
														v395 = add_r(v394, splat(48u32 as u32));
														v398 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v385, v395), 1);
														v399 = add64(v320, splat64(64u64 as u64));
														v401 = ge64(v398, v399);
														v402 = and_r(v385, v401);
														v403 = orr_r(v366, v402);
														v404 = bic_r(v385, v403);
														v405 = bic_r(v404, v226);
														v406 = any(&v405);
														if v406 {
															v411 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v394), 1);
															v412 = add_r(v394, splat(8u32 as u32));
															v415 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v412), 1);
															v416 = v415;
															v417 = v411;
															v418 = sub64(v416, v417);
															v419 = { let w0 = l64(v418); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v421 = bsl_r(v405, (lo::<2, 4>(v419)), v367);
															v423 = bsl_r(v405, sub_r(splat(64u32 as u32), v421), v368);
															v424 = mul_r(v365, splat(128u32 as u32));
															v425 = sub_r(v56, v424);
															v427 = clt_r(splat(128u32 as u32), v425);
															v428 = and_r(v405, v427);
															v429 = bic_r(v405, v427);
															v431 = bsl_r(v429, v425, bsl_r(v428, splat(128u32 as u32), v369));
															v432 = bsl_r(v405, v431, v370);
															v434 = ceq_r(v423, splat(0u32 as u32));
															v435 = and_r(v405, v434);
															v436 = bic_r(v405, v403);
															v437 = bic_r(v436, v435);
															v438 = bic_r(v437, v226);
															v439 = any(&v438);
															if v439 {
																'b108: {
																	v454 = ge64(v398, v320);
																	v455 = and_r(v438, v454);
																	v456 = bic_r(v438, v454);
																	v457 = bsl_r(v455, splat(0u32 as u32), v371);
																	v458 = any(&v456);
																	if v458 {
																		v461 = sub64(v320, v398);
																		v462 = cat_w(v423, R([vdupq_n_u32(0); 2]));
																		v465 = bsl_r(v456, (lo::<2, 4>(bsl_w(v456, { let w0 = l64(v461); let w1 = l64(v462); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v457);
																		v468 = v465;
																		break 'b108;
																	} else {
																		v468 = v457;
																		break 'b108;
																	}
																}
																v469 = add64(v320, splat64(63u64 as u64));
																v470 = sub64(v469, v398);
																v471 = cat_w(v423, R([vdupq_n_u32(0); 2]));
																v474 = add_r((lo::<2, 4>(bsl_w(v438, { let w0 = l64(v470); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v476 = clt_r(v432, v474);
																v477 = and_r(v438, v476);
																v478 = bic_r(v438, v476);
																v480 = bsl_r(v478, v474, bsl_r(v477, v432, v372));
																v481 = bsl_r(v438, v480, v373);
																v483 = lt64(v469, v398);
																v484 = and_r(v438, v483);
																v485 = bsl_r(v484, splat(0u32 as u32), v481);
																(v487, v488, v489, v490, v491) = (v438, v468, v374, v375, v376);
																'l114: loop {
																	v492 = any(&v487);
																	if v492 {
																		v495 = clt_r(v488, v485);
																		v496 = and_r(v487, v495);
																		v497 = any(&v496);
																		if v497 {
																			v501 = i8979000dbe28a445(cx, fp.wrapping_add(20480), v496, splat64(a0 as u64), a3, add_r(v424, v488));
																			v503 = sub64(v501, v417);
																			v506 = add64(v398, mul64(cat_w(v488, R([vdupq_n_u32(0); 2])), v471));
																			v507 = ge64(v506, v399);
																			v511 = orr_r(v507, ge64(v320, add64(v506, v471)));
																			v512 = and_r(v496, v511);
																			v513 = bsl_w(v512, splat64(0u64 as u64), v489);
																			v514 = bic_r(v496, v512);
																			v516 = ge64(v506, v320);
																			v517 = and_r(v514, v516);
																			v518 = bic_r(v514, v516);
																			v523 = bsl_w(v517, shlv64(v503, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v506, v320))), R([vdupq_n_u32(0); 2]))), splat(63))), v490);
																			v528 = bsl_w(v518, shrv64(v503, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v320, v506))), R([vdupq_n_u32(0); 2]))), splat(63))), v523);
																			v529 = bsl_w(v514, v528, v513);
																			v531 = bsl_w(v496, orr_r(v491, v529), v491);
																			v532 = bic_r(v496, v226);
																			v533 = any(&v532);
																			if v533 {
																				v536 = add_r(v488, splat(1u32 as u32));
																				(v487, v488, v489, v490, v491) = (v532, v536, v529, v528, v531);
																				continue 'l114;
																			} else {
																				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v529, v528, v531);
																				break 'b96;
																			}
																		} else {
																			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																			break 'b96;
																		}
																	} else {
																		(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																		break 'b96;
																	}
																}
															} else {
																(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v371, v372, v373, v374, v375, v376);
																break 'b96;
															}
														} else {
															(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v367, v368, v369, v370, v371, v372, v373, v374, v375, v376);
															break 'b96;
														}
													}
													if v406 {
														v539 = add_r(v365, splat(1u32 as u32));
														(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v405, v539, v403, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451);
														continue 'l59;
													} else {
														v379 = v451;
														break 'b76;
													}
												} else {
													v379 = v376;
													break 'b76;
												}
											} else {
												v379 = v376;
												break 'b76;
											}
										}
										v380 = bsl_w(v334, v379, v228);
										v381 = orr_r(v226, v334);
										(v323, v324, v325) = (v381, v379, v380);
										break 'b40;
									}
								}
							} else {
								(v323, v324, v325) = (v226, v227, v228);
								break 'b40;
							}
						}
						v326 = bic_r(v303, v323);
						v327 = any(&v326);
						if v327 {
							'b61: {
								v543 = cgt_r(v52, splat(0u32 as u32));
								v544 = and_r(v326, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v550 = cat_w(v52, R([vdupq_n_u32(0); 2]));
									v552 = lo::<2, 4>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v64, R([vdupq_n_u32(0); 2])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v64, (lo::<2, 4>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v324);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 2])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v603 = add_r(v599, mul_r(v584, v601));
												v606 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v603), 1);
												v607 = v606;
												v609 = sub64(v607, v68);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v597, v549))), R([vdupq_n_u32(0); 2]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v549, v597))), R([vdupq_n_u32(0); 2]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v323);
												v637 = any(&v636);
												if v637 {
													v640 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v636, v640, v633, v632, v635);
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
									v564 = v324;
									break 'b61;
								}
							}
							v565 = cat_w(v64, R([vdupq_n_u32(0); 2]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v52, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v326, v576);
							v578 = bsl_w(v577, v564, v325);
							v579 = orr_r(v323, v577);
							v580 = bic_r(v326, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v644 = lt64(v571, v573);
									v645 = and_r(v580, v644);
									v646 = bic_r(v580, v644);
									v647 = any(&v645);
									if v647 {
										v650 = sub64(v573, v571);
										v651 = cat_w(v60, R([vdupq_n_u32(0); 2]));
										v653 = lo::<2, 4>(bsl_w(v645, { let w0 = l64(v650); let w1 = l64(v651); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v656 = v653;
										break 'b89;
									} else {
										v656 = splat(v16 as u32);
										break 'b89;
									}
								}
								v657 = bsl_r(v646, splat(0u32 as u32), v656);
								v659 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v660 = cat_w(v60, R([vdupq_n_u32(0); 2]));
								v663 = add_r((lo::<2, 4>(bsl_w(v580, { let w0 = l64(v659); let w1 = l64(v660); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v665 = clt_r(v64, v663);
								v666 = bic_r(v580, v665);
								v667 = bsl_r(v666, v663, v64);
								(v669, v670, v671, v672, v673, v674, v675) = (v580, v657, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v676 = any(&v669);
										if v676 {
											v683 = clt_r(v670, v667);
											v684 = and_r(v669, v683);
											v685 = any(&v684);
											if v685 {
												v689 = lda_u32(add64(a3, splat64(24u64 as u64)), v684);
												v691 = lda_u32(add64(a3, splat64(28u64 as u64)), v684);
												v693 = add_r(v689, mul_r(v670, v691));
												v694 = add_r(v693, splat(8u32 as u32));
												v697 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v694), 1);
												v698 = v697;
												v701 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v693), 1);
												v703 = sub64(v698, v701);
												v704 = { let w0 = l64(v703); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v706 = bsl_r(v684, (lo::<2, 4>(v704)), v671);
												v708 = bsl_r(v684, sub_r(splat(64u32 as u32), v706), v672);
												v709 = add_r(v693, splat(48u32 as u32));
												v712 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v709), 1);
												v713 = shl64(v712, (7u64 as u32) % 64);
												v715 = orr_r(v713, cat_w(v708, R([vdupq_n_u32(0); 2])));
												v718 = add64(v571, mul64(cat_w(v670, R([vdupq_n_u32(0); 2])), v660));
												v719 = ge64(v718, v574);
												v723 = orr_r(v719, ge64(v573, add64(v718, v660)));
												v724 = and_r(v684, v723);
												v725 = bsl_w(v724, splat64(0u64 as u64), v673);
												v726 = bic_r(v684, v724);
												v728 = ge64(v718, v573);
												v729 = and_r(v726, v728);
												v730 = bic_r(v726, v728);
												v735 = bsl_w(v729, shlv64(v715, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v718, v573))), R([vdupq_n_u32(0); 2]))), splat(63))), v674);
												v740 = bsl_w(v730, shrv64(v715, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v573, v718))), R([vdupq_n_u32(0); 2]))), splat(63))), v735);
												v741 = bsl_w(v726, v740, v725);
												v743 = bsl_w(v684, orr_r(v675, v741), v675);
												v744 = bic_r(v684, v579);
												v745 = any(&v744);
												if v745 {
													v748 = add_r(v670, splat(1u32 as u32));
													(v669, v670, v671, v672, v673, v674, v675) = (v744, v748, v706, v708, v741, v740, v743);
													continue 'l97;
												} else {
													v678 = v743;
													break 'b111;
												}
											} else {
												v678 = v675;
												break 'b111;
											}
										} else {
											v678 = v675;
											break 'b111;
										}
									}
									v679 = bsl_w(v580, v678, v578);
									v680 = orr_r(v579, v580);
									(v313, v314, v315) = (v680, v678, v679);
									break 'b37;
								}
							} else {
								(v313, v314, v315) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v313, v314, v315) = (v323, v324, v325);
							break 'b37;
						}
					} else {
						(v313, v314, v315) = (v226, v227, v228);
						break 'b37;
					}
				}
				v316 = bic_r(v229, v313);
				v317 = any(&v316);
				if v317 {
					'b58: {
						v752 = ceq_r(v48, splat(5u32 as u32));
						v753 = and_r(v316, v752);
						v754 = any(&v753);
						if v754 {
							'b63: {
								v758 = v40.wrapping_add(((v42 as u64)));
								v762 = add64(splat64(v758 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v44 as u32)), R([vdupq_n_u32(0); 2])));
								v764 = ceq_r(a4, splat(1u32 as u32));
								v765 = and_r(v753, v764);
								v766 = any(&v765);
								if v766 {
									v775 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v776 = cat_w(v52, R([vdupq_n_u32(0); 2]));
									v778 = lo::<2, 4>(bsl_w(v765, { let w0 = l64(v775); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v779 = add64(v775, splat64(63u64 as u64));
									v781 = add64(bsl_w(v765, { let w0 = l64(v779); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v784 = lt64(v781, cat_w(v64, R([vdupq_n_u32(0); 2])));
									v785 = bic_r(v765, v784);
									v787 = bsl_r(v785, v64, (lo::<2, 4>(v781)));
									(v796, v797, v798, v799, v800) = (v765, v778, splat64(v25 as u64), splat64(v25 as u64), v314);
									'l62: loop {
										'b83: {
											v801 = any(&v796);
											if v801 {
												v809 = clt_r(v797, v787);
												v810 = and_r(v796, v809);
												v811 = any(&v810);
												if v811 {
													v815 = mul64(cat_w(v797, R([vdupq_n_u32(0); 2])), v776);
													v819 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v797), R([vdupq_n_u32(0); 2]))), v810);
													v820 = v819;
													v822 = sub64(v820, v68);
													v824 = ge64(v815, add64(v775, splat64(64u64 as u64)));
													v828 = orr_r(v824, ge64(v775, add64(v815, v776)));
													v829 = and_r(v810, v828);
													v830 = bsl_w(v829, splat64(0u64 as u64), v798);
													v831 = bic_r(v810, v829);
													v833 = ge64(v815, v775);
													v834 = and_r(v831, v833);
													v835 = bic_r(v831, v833);
													v840 = bsl_w(v834, shlv64(v822, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v815, v775))), R([vdupq_n_u32(0); 2]))), splat(63))), v799);
													v845 = bsl_w(v835, shrv64(v822, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v775, v815))), R([vdupq_n_u32(0); 2]))), splat(63))), v840);
													v846 = bsl_w(v831, v845, v830);
													v848 = bsl_w(v810, orr_r(v800, v846), v800);
													v849 = bic_r(v810, v313);
													v850 = any(&v849);
													if v850 {
														v853 = add_r(v797, splat(1u32 as u32));
														(v796, v797, v798, v799, v800) = (v849, v853, v846, v845, v848);
														continue 'l62;
													} else {
														v803 = v848;
														break 'b83;
													}
												} else {
													v803 = v800;
													break 'b83;
												}
											} else {
												v803 = v800;
												break 'b83;
											}
										}
										v804 = bic_r(v765, v313);
										v805 = bsl_w(v804, v803, v315);
										v806 = orr_r(v313, v804);
										(v790, v791, v792) = (v806, v803, v805);
										break 'b63;
									}
								} else {
									(v790, v791, v792) = (v313, v314, v315);
									break 'b63;
								}
							}
							v793 = bic_r(v753, v790);
							v794 = any(&v793);
							if v794 {
								v857 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v858 = cat_w(v60, R([vdupq_n_u32(0); 2]));
								v860 = lo::<2, 4>(bsl_w(v793, { let w0 = l64(v857); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v861 = add64(v857, splat64(63u64 as u64));
								v863 = add64(bsl_w(v793, { let w0 = l64(v861); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v866 = lt64(v863, cat_w(v56, R([vdupq_n_u32(0); 2])));
								v867 = bic_r(v793, v866);
								v869 = bsl_r(v867, v56, (lo::<2, 4>(v863)));
								(v872, v873, v874, v875, v876) = (v793, v860, splat64(v25 as u64), splat64(v25 as u64), v791);
								'l84: loop {
									'b100: {
										v877 = any(&v872);
										if v877 {
											v884 = clt_r(v873, v869);
											v885 = and_r(v872, v884);
											v886 = any(&v885);
											if v886 {
												v889 = i8979000dbe28a445(cx, fp.wrapping_add(20480), v885, splat64(a0 as u64), a3, v873);
												v890 = v889;
												(v893, v894, v895) = (v885, splat(0u32 as u32), v64);
												'l107: loop {
													'b119: {
														v896 = any(&v893);
														if v896 {
															v931 = clt_r(v894, v895);
															v932 = and_r(v893, v931);
															v933 = any(&v932);
															if v933 {
																v937 = R(core::array::from_fn(|r| vshlq_u32(add_r(v894, v895).0[r], vdupq_n_s32(-1))));
																v941 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v937), R([vdupq_n_u32(0); 2]))), v932);
																v944 = lt64s(v941, v890);
																v945 = and_r(v932, v944);
																v946 = bic_r(v932, v944);
																v948 = bsl_r(v945, add_r(v937, splat(1u32 as u32)), v894);
																v949 = bsl_r(v946, v937, v895);
																v950 = bic_r(v932, v790);
																(v893, v894, v895) = (v950, v948, v949);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v898 = bic_r(v885, v790);
													v900 = mul64(cat_w(v873, R([vdupq_n_u32(0); 2])), v858);
													v901 = cat_w(v894, R([vdupq_n_u32(0); 2]));
													v903 = ge64(v900, add64(v857, splat64(64u64 as u64)));
													v907 = orr_r(v903, ge64(v857, add64(v900, v858)));
													v908 = and_r(v898, v907);
													v909 = bsl_w(v908, splat64(0u64 as u64), v874);
													v910 = bic_r(v898, v908);
													v912 = ge64(v900, v857);
													v913 = and_r(v910, v912);
													v914 = bic_r(v910, v912);
													v919 = bsl_w(v913, shlv64(v901, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v900, v857))), R([vdupq_n_u32(0); 2]))), splat(63))), v875);
													v924 = bsl_w(v914, shrv64(v901, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v857, v900))), R([vdupq_n_u32(0); 2]))), splat(63))), v919);
													v925 = bsl_w(v910, v924, v909);
													v927 = bsl_w(v898, orr_r(v876, v925), v876);
													v928 = any(&v898);
													if v928 {
														v953 = add_r(v873, splat(1u32 as u32));
														(v872, v873, v874, v875, v876) = (v898, v953, v925, v924, v927);
														continue 'l84;
													} else {
														v879 = v927;
														break 'b100;
													}
												}
											} else {
												v879 = v876;
												break 'b100;
											}
										} else {
											v879 = v876;
											break 'b100;
										}
									}
									v880 = bsl_w(v793, v879, v792);
									v881 = orr_r(v790, v793);
									(v769, v770) = (v881, v880);
									break 'b58;
								}
							} else {
								(v769, v770) = (v790, v792);
								break 'b58;
							}
						} else {
							(v769, v770) = (v313, v315);
							break 'b58;
						}
					}
					v771 = bic_r(v316, v769);
					v772 = bsl_w(v771, splat64(0u64 as u64), v770);
					v204 = v772;
					break 'b13;
				} else {
					v204 = v315;
					break 'b13;
				}
			} else {
				v204 = v228;
				break 'b13;
			}
		} else {
			v204 = v93;
			break 'b13;
		}
	}
	return v204;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe fn i656e13ca6bd7acaa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v132: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v150: R<2>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (fp as u64).wrapping_add(37376);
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
									v115 = (words2(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i8eb590ee05e8e428(cx, fp.wrapping_add(20480), v65, v51, v123, v126, a3, v76, v77);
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
												(((v81 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v65)] as u32));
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
													v147 = i32f15ab541d84931(cx, fp.wrapping_add(20480), v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words2(v152)[first(&v65) & 7] as u32);
											i562e371dbf4a059a(cx, fp.wrapping_add(20480), v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							i562e371dbf4a059a(cx, fp.wrapping_add(20480), v65, v76, a3, 0u32);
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
			i616cddc5963ecefb(cx, fp.wrapping_add(20480), v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `runs_first`, called.
pub(super) unsafe fn i65eba0a65f62ee34(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = id41940e6fce4e560(cx, fp.wrapping_add(0), v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `wv_mode`, called.
pub(super) unsafe fn i661249cd710cc9af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32_o(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i1e3529500b5102b2(cx, fp.wrapping_add(3584), v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i1e3529500b5102b2(cx, fp.wrapping_add(3584), v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 2]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i1e3529500b5102b2(cx, fp.wrapping_add(3584), v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 2]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `xctx`, called.
pub(super) unsafe fn i662183628e1d9889(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u64;
	v2 = k;
	v22 = (((a0 as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a1.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1 as u64)) as *const u32).read_unaligned();
	v33 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v34 = v28.wrapping_sub(1u32);
	v35 = v33.wrapping_add(112u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a2.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v46 = (fp as u64).wrapping_add(18688);
	v47 = v46.wrapping_add(40u64);
	v48 = a1.wrapping_add(232u64);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 240);
	v50 = (fp as u64).wrapping_add(27648);
	v51 = v50.wrapping_add(40u64);
	core::ptr::copy((v47 as u64) as *const u8, (v51 as u64) as *mut u8, 240);
	(((v50.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v50.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v50.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v50.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v50.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v34);
	(((v50.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v30);
	(((v50.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v31);
	(((v50.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v45);
	return ;
}

/// `own_len`, called.
pub(super) unsafe fn i663d06515628ba21(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `clif_f16_first_child`, called.
#[inline]
pub(super) unsafe fn i66452b59a788aedc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i0d4248881e35a6d8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `rl_cell`, called.
pub(super) unsafe fn i671ed41809c31820(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: u64;
	let mut v100: u64;
	let mut v48: R<4>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v101: u64;
	let mut v67: R<4>;
	let mut v102: u64;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i54fbaba08d7d30aa(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i87be165507663301(cx, fp.wrapping_add(18944), v23, a0, a3, a4);
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			i04505a753b97a641(cx, fp.wrapping_add(18944), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i895ddc96e08d92c1(cx, fp.wrapping_add(18944), v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((fp as u64).wrapping_add(7168), 4);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v100 = v47.wrapping_shl(5u64 as u32);
						v48 = add64(v45, splat64(v100 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i87be165507663301(cx, fp.wrapping_add(18944), v36, a0, a3, a4);
						v51 = fla((fp as u64).wrapping_add(15616), 80);
						i04505a753b97a641(cx, fp.wrapping_add(18944), v36, a0, v50);
						v53 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i895ddc96e08d92c1(cx, fp.wrapping_add(18944), v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let v: R<4> = v56; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v36, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v36, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v65 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v36);
			v66 = fla((fp as u64).wrapping_add(7168), 4);
			v101 = (fp as u64).wrapping_add(7168);
			v67 = fla((fp as u64).wrapping_add(8192), 4);
			v102 = (fp as u64).wrapping_add(8192);
			v68 = iaad4384ab64de765(cx, fp.wrapping_add(9216), v36, a0, v65, v101, v102);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r))));
				v88 = i7dd4bd30f1f24977(cx, fp.wrapping_add(9216), v74, a0, v87);
				v89 = fla((fp as u64).wrapping_add(8320), 4);
				v90 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r))));
				v94 = lda_u32_o(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 2])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `phase_dscan`, called.
pub(super) unsafe fn i674184fd5c830efb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v52: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v68: u32;
	'b4: {
		v2 = k;
		v11 = 0u64;
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v21 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v24 = v21.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v24)) {
			(v27, v28, v29) = (0u32, splat64(v11 as u64), splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v30 = add_r(splat(v27 as u32), a2);
					v32 = clt_r(v30, splat(v24 as u32));
					v33 = and_r(v2, v32);
					v34 = bic_r(v2, v32);
					v36 = add_r(splat(v19 as u32), mul_r(splat(8u32 as u32), v30));
					v38 = add64(splat64(v17 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
					v39 = ld_u64(base_on(&v33, 0u64.wrapping_add((v17 as u64))), ix_on(v33, v36), 1);
					v41 = bsl_w(v34, splat64(0u64 as u64), bsl_w(v33, v39, v28));
					v42 = fla((fp as u64).wrapping_add(7936), 4);
					i728d3281c9b126e4(cx, fp.wrapping_add(9216), v2, v41, a2, a3, a4);
					v44 = fla((fp as u64).wrapping_add(12288), 4);
					cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v2, 16);
					v47 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v49 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v50 = any(&v33);
					if v50 {
						{ let i = words2(v36); stj_u64(v33, add64(v29, v47), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v65 = add64(v29, v49);
				v66 = any(&v2);
				if v66 {
					v68 = v27.wrapping_add(a3);
					if v66 {
						if ((v68 < v24)) {
							(v27, v28, v29) = (v68, v41, v65);
							continue 'l3;
						} else {
							v52 = v65;
							break 'b4;
						}
					} else {
						v52 = v65;
						break 'b4;
					}
				} else {
					v52 = v65;
					break 'b4;
				}
			}
		} else {
			v52 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v54 = cne_r(a2, splat(0u32 as u32));
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		(((v17.wrapping_add(((v19.wrapping_add(8u32.wrapping_mul(v24)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		(((v16.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `merge_places_inner`, called.
pub(super) unsafe fn i6748b462ca970d9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v170: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v210: u64;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(126464), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i8cf16ad617cd3884(cx, fp.wrapping_add(126464), v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i17089158143bacd6(cx, fp.wrapping_add(126464), v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26624);
					i4eeece30cb59cf33(cx, fp.wrapping_add(126464), v105, v56, v70, v73, false);
					v111 = (fp as u64).wrapping_add(145920);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ifa2d98e645295ed8(cx, fp.wrapping_add(126464), v105, v56, v120);
					v122 = (fp as u64).wrapping_add(35328);
					i38ca121796d51ba9(cx, fp.wrapping_add(126464), v105, v121, v117);
					v124 = (fp as u64).wrapping_add(129536);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v128 = (((v122.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = ifa2d98e645295ed8(cx, fp.wrapping_add(126464), v105, v56, v129);
					v131 = (fp as u64).wrapping_add(37632);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ifa2d98e645295ed8(cx, fp.wrapping_add(126464), v105, v56, v133);
					v135 = (fp as u64).wrapping_add(126464);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(40960);
					i1923748f0f2a6b7c(cx, fp.wrapping_add(126464), v105, v134, v108, v139);
					v142 = (fp as u64).wrapping_add(152064);
					core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v140 as u64) as *const u8, (v131 as u64) as *mut u8, 104);
					v146 = (((v140.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v148 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v128.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((v150 != 0u32)) {
						v156 = v148;
						break 'b12;
					} else {
						v156 = v146;
						break 'b12;
					}
				}
				'b15: {
					v157 = id28f9a98de5562eb(cx, fp.wrapping_add(126464), v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v159 = (((v135 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v164 = clt_r(v96, splat(v157.wrapping_mul(v161) as u32));
					v165 = and_r(v105, v164);
					v166 = any(&v165);
					if v166 {
						v168 = (fp as u64).wrapping_add(44544);
						i4ef486ffe7fa5027(cx, fp.wrapping_add(126464), v165, v108, v130);
						v170 = (fp as u64).wrapping_add(163328);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 472);
						i06417259d7366381(cx, fp.wrapping_add(126464), v165, v108, v130, v168, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v176 = (((v135 as u64)) as *const u64).read_unaligned();
					v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = clt_r(v96, splat(v178 as u32));
					v181 = and_r(v105, v180);
					v182 = any(&v181);
					if v182 {
						i1fee3c9c0f068357(cx, fp.wrapping_add(126464), v181, v108, v118, v130, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v187 = (fp as u64).wrapping_add(59648);
					i6c0b6f07020ae547(cx, fp.wrapping_add(126464), v105, v108);
					v189 = (fp as u64).wrapping_add(141824);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 216);
					v191 = (((v187 as u64)) as *const u32).read_unaligned();
					v192 = (fp as u64).wrapping_add(66560);
					i6c0b6f07020ae547(cx, fp.wrapping_add(126464), v105, v108);
					core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 216);
					v196 = (((v192.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = v191.wrapping_add(v196);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v199 = (((v135 as u64)) as *const u64).read_unaligned();
					v201 = (((v199.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v204 = clt_r(v96, splat(v197.wrapping_mul(v201) as u32));
					v205 = and_r(v105, v204);
					v206 = any(&v205);
					if v206 {
						v208 = (fp as u64).wrapping_add(73472);
						i4ef486ffe7fa5027(cx, fp.wrapping_add(126464), v205, v108, v130);
						v210 = (fp as u64).wrapping_add(163328);
						core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
						i0d628dae963a99b7(cx, fp.wrapping_add(126464), v205, v130, v131, v208, v156, v96);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v215 = (fp as u64).wrapping_add(88576);
				i6c0b6f07020ae547(cx, fp.wrapping_add(126464), v105, v108);
				core::ptr::copy((v189 as u64) as *const u8, (v215 as u64) as *mut u8, 216);
				v218 = (((v215 as u64)) as *const u32).read_unaligned();
				v219 = (fp as u64).wrapping_add(95488);
				i4ef486ffe7fa5027(cx, fp.wrapping_add(126464), v105, v108, v130);
				v221 = (fp as u64).wrapping_add(163328);
				core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 472);
				v224 = (((v219.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v228 = clt_r(v96, splat(v218.wrapping_mul(v224.wrapping_add(1u32)) as u32));
				v229 = and_r(v105, v228);
				v230 = any(&v229);
				if v230 {
					v232 = (fp as u64).wrapping_add(110592);
					i4ef486ffe7fa5027(cx, fp.wrapping_add(126464), v229, v108, v130);
					core::ptr::copy((v221 as u64) as *const u8, (v232 as u64) as *mut u8, 472);
					i061e55ac3bd6972a(cx, fp.wrapping_add(126464), v229, v130, v131, v232, v156, v96);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn i674d34b3e125c3bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v39: bool;
	let mut v42: u32;
	let mut v45: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = ifa2d98e645295ed8(cx, fp.wrapping_add(8704), v4, a0, v14);
		v17 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v25 {
			v28 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 1u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v25;
			break 'b6;
		}
	}
	'b9: {
		v34 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v35 = (v34 == 4u32);
		if v35 {
			v39 = v32;
			break 'b9;
		} else {
			v39 = v35;
			break 'b9;
		}
	}
	'b12: {
		if v39 {
			v42 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v45 = v42;
			break 'b12;
		} else {
			v45 = 0u32;
			break 'b12;
		}
	}
	return v45;
}

/// `wave_retract_header_items`'s chunk of every lane.
pub(super) unsafe fn i67ed86775f245f6f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i7c57f20754d49641(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn i68053d0f4ac0b981(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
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
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i776360d3227b3087(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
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
			v34 = i7f04faaa6b89cb16(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `change_rows_clear_items_inner`, called.
pub(super) unsafe fn i680d99c4d4e5c60d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i042fe8638590c02e(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
pub(super) unsafe fn i681a060a44252cd9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `kill_place_pass`, called.
pub(super) unsafe fn i68452b936ce77268(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i113f5c2f86328d62(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `delta_batch_in`'s chunk of every lane.
pub(super) unsafe fn i686d6454edb8a710(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ifc32ee236b835be2(cx, fp.wrapping_add(1536), v1, v2, v3, v4, v40);
	return;
}

/// `wv_doc`, called.
pub(super) unsafe fn i6891ff37c9f96696(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(17408), v0, a0, (lo::<2, 4>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(17408), v0, a0, (lo::<2, 4>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(17408), v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, add64(v22, v28), |j| (((fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, add64(v36, v42), |j| (((fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, v56, |j| (((fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	ia4653c635c996dd6(cx, fp.wrapping_add(30208), v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((fp as u64).wrapping_add(24576), 168);
	cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((fp as u64).wrapping_add(6400), 168);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((fp as u64).wrapping_add(11776), 168);
	cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `span_set`, called.
pub(super) unsafe fn i689da8ffb077c70d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v0)] as u32));
	return ;
}

/// `unheld_one`, called.
pub(super) unsafe fn i68f910573a508dcd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: R<4>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v129: R<4>;
	let mut v130: i32;
	let mut v115: R<2>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i7e8aacf91d625791(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 2]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i97cd309cdef6c779(cx, fp.wrapping_add(18944), v26, a0, a1, a2);
				v30 = fla((fp as u64).wrapping_add(15616), 80);
				ie62daab242077964(cx, fp.wrapping_add(18944), v26, a0, v29);
				v32 = fla((fp as u64).wrapping_add(27648), 80);
				cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i895ddc96e08d92c1(cx, fp.wrapping_add(18944), v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = ia0a62a252647e4bb(cx, fp.wrapping_add(9216), v60, a3, v65, splat(0u32 as u32));
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = i97cd309cdef6c779(cx, fp.wrapping_add(18944), v55, a0, a1, a2);
											ie62daab242077964(cx, fp.wrapping_add(18944), v55, a0, v115);
											cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i895ddc96e08d92c1(cx, fp.wrapping_add(18944), v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											i97f45c934066092d(cx, fp.wrapping_add(9216), v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v125 = mul_r(splat(4u32 as u32), a7);
							v129 = add64(splat64(a6 as u64), add64(splat64(v124 as u64), cat_w(v125, R([vdupq_n_u32(0); 2]))));
							v130 = (v122 as i32);
							stg_u32_o((0u64.wrapping_add((v124 as u64)).wrapping_add((a6 as u64))) as *mut u8, v125, 1, v55, splat(v130 as u32));
							iabc340f5e1ba86fc(cx, fp.wrapping_add(10752), v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `merge_enc_inner`, called.
pub(super) unsafe fn i690d9fa880523dce(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(56320), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i8cf16ad617cd3884(cx, fp.wrapping_add(56320), v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i17089158143bacd6(cx, fp.wrapping_add(56320), v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (fp as u64).wrapping_add(19968);
				v102 = (fp as u64).wrapping_add(26624);
				i4eeece30cb59cf33(cx, fp.wrapping_add(56320), v98, v49, v63, v66, false);
				v104 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifa2d98e645295ed8(cx, fp.wrapping_add(56320), v98, v49, v111);
				v113 = (fp as u64).wrapping_add(35328);
				i38ca121796d51ba9(cx, fp.wrapping_add(56320), v98, v112, v108);
				v115 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ifa2d98e645295ed8(cx, fp.wrapping_add(56320), v98, v49, v118);
				v120 = (fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ifa2d98e645295ed8(cx, fp.wrapping_add(56320), v98, v49, v122);
				v124 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (fp as u64).wrapping_add(40960);
				i1923748f0f2a6b7c(cx, fp.wrapping_add(56320), v98, v123, v101, v128);
				v131 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (fp as u64).wrapping_add(44288);
				if5f74d0b513a4889(cx, fp.wrapping_add(56320), v98, v101, v109, v119, v120);
				v136 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i2e131fdf566d9dfe(cx, fp.wrapping_add(56320), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_head_col`, called.
pub(super) unsafe fn i6917fd233c8c79ef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v51: u64;
	let mut v57: R<4>;
	let mut v87: R<4>;
	let mut v59: u32;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v79: u64;
	let mut v80: i64;
	let mut v85: R<4>;
	'b3: {
		v1 = k;
		v23 = a6.wrapping_add(324u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v31 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = i287f0fce2603e62d(cx, fp.wrapping_add(28672), v1, a1, v31);
		if ((v32 != 0u32)) {
			v35 = (fp as u64).wrapping_add(36608);
			core::ptr::copy((a0 as u64) as *const u8, (v35 as u64) as *mut u8, 176);
			v37 = v35.wrapping_add(200u64);
			core::ptr::copy((a5 as u64) as *const u8, (v37 as u64) as *mut u8, 48);
			v39 = (fp as u64).wrapping_add(44544);
			v40 = v39.wrapping_add(0u64);
			v41 = v35.wrapping_add(0u64);
			core::ptr::copy((v41 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
			v43 = v39.wrapping_add(200u64);
			core::ptr::copy((v37 as u64) as *const u8, (v43 as u64) as *mut u8, 48);
			(((v39.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
			(((v39.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
			(((v39.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a6);
			v51 = (fp as u64).wrapping_add(9216);
			core::ptr::copy((v39 as u64) as *const u8, (v51 as u64) as *mut u8, 248);
			v57 = ib3e014360eea24ed(cx, fp.wrapping_add(28672), v1, v51, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v87 = v57;
			break 'b3;
		} else {
			v59 = (((v23 as u64)) as *const u32).read_unaligned();
			v66 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v67 = fla((fp as u64).wrapping_add(17408), 168);
			v68 = fla((fp as u64).wrapping_add(22784), 168);
			i23b7ee839db15c10(cx, fp.wrapping_add(28672), v1, a0, a2, v66, a3);
			v70 = fla((fp as u64).wrapping_add(40448), 168);
			cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(40448), &v1, 168);
			cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22784), &v1, 168);
			v79 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v66).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v80 = (v79 as i64);
			v85 = i57ce284a68755a9a(cx, fp.wrapping_add(28672), v1, a1, v67, v80, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v87 = v85;
			break 'b3;
		}
	}
	return v87;
}

