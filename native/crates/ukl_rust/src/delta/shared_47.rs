//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn i791446dfa0626fa2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v123: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v125: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v243: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v154: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v245: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v187: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v200: R<2>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v326: R<4>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v291: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v338: bool;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v304: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v752: u64;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v763: R<2>;
	let mut v764: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v340: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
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
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v772: R<2>;
	let mut v773: R<4>;
	let mut v775: R<4>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<4>;
	let mut v793: R<4>;
	let mut v794: R<4>;
	let mut v784: R<2>;
	let mut v785: R<4>;
	let mut v786: R<4>;
	let mut v765: R<2>;
	let mut v766: R<4>;
	let mut v379: bool;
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
	let mut v795: bool;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v381: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v797: R<4>;
	let mut v852: R<4>;
	let mut v853: R<4>;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v858: R<4>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<4>;
	let mut v870: R<4>;
	let mut v871: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v597: R<4>;
	let mut v599: R<2>;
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
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v809: R<4>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v816: R<4>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<4>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v834: R<4>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v842: R<4>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v798: R<2>;
	let mut v799: R<4>;
	let mut v800: R<2>;
	let mut v872: bool;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v637: R<2>;
	let mut v654: R<2>;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: R<4>;
	let mut v848: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v874: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v673: bool;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v875: R<4>;
	let mut v876: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v539: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: bool;
	let mut v675: R<4>;
	let mut v891: bool;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v694: R<4>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<4>;
	let mut v706: R<4>;
	let mut v708: R<4>;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v728: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v490: bool;
	let mut v742: R<2>;
	let mut v932: R<2>;
	let mut v936: R<4>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v893: R<2>;
	let mut v895: R<4>;
	let mut v896: R<4>;
	let mut v898: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<4>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v914: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v922: R<4>;
	let mut v923: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v949: R<2>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v521: R<4>;
	let mut v526: R<4>;
	let mut v527: R<4>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v535: R<2>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 2]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v48 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v49 = add_r(a2, splat(0u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(4u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(8u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(12u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(16u32 as u32));
		v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(24u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(32u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = add_r(a2, splat(40u32 as u32));
		v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v77), 1);
		v81 = ceq_r(v52, splat(1u32 as u32));
		v82 = ceq_r(v52, splat(3u32 as u32));
		v84 = orr_r(v81, v82);
		v85 = and_r(v7, v84);
		v86 = any(&v85);
		if v86 {
			v89 = ceq_r(v56, splat(0u32 as u32));
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v90);
			v92 = any(&v91);
			if v92 {
				v102 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v103 = cat_w(v56, R([vdupq_n_u32(0); 2]));
				v105 = lo::<2, 4>(bsl_w(v91, { let w0 = l64(v102); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v106 = add64(v102, splat64(63u64 as u64));
				v108 = add64(bsl_w(v91, { let w0 = l64(v106); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v111 = lt64(v108, cat_w(v60, R([vdupq_n_u32(0); 2])));
				v112 = bic_r(v91, v111);
				v114 = bsl_r(v112, v60, (lo::<2, 4>(v108)));
				(v117, v118, v119, v120, v121, v122) = (v91, v105, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v123 = any(&v117);
						if v123 {
							v130 = clt_r(v118, v114);
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								'b25: {
									v135 = i4e43f5b40773d601(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, a0, a3, v118);
									v136 = v135;
									v138 = sub64(v136, v72);
									v139 = v82;
									v140 = and_r(v131, v139);
									v141 = any(&v140);
									if v141 {
										v144 = cat_w(v118, R([vdupq_n_u32(0); 2]));
										v147 = mul64(v144, cat_w((lo::<2, 4>(v76)), R([vdupq_n_u32(0); 2])));
										v148 = cat_w(v118, R([vdupq_n_u32(0); 2]));
										v154 = shl64(mul64(v148, sar64(v76, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v158 = bsl_w(v140, add64(v154, shr64(v147, (16u64 as u32) % 64)), v119);
										v160 = sub64(v138, v158);
										v163 = bsl_w(v140, sub64(v160, v80), v138);
										(v166, v167) = (v163, v158);
										break 'b25;
									} else {
										(v166, v167) = (v138, v119);
										break 'b25;
									}
								}
								v169 = mul64(cat_w(v118, R([vdupq_n_u32(0); 2])), v103);
								v171 = ge64(v169, add64(v102, splat64(64u64 as u64)));
								v175 = orr_r(v171, ge64(v102, add64(v169, v103)));
								v176 = and_r(v131, v175);
								v177 = bsl_w(v176, splat64(0u64 as u64), v120);
								v178 = bic_r(v131, v176);
								v180 = ge64(v169, v102);
								v181 = and_r(v178, v180);
								v182 = bic_r(v178, v180);
								v187 = bsl_w(v181, shlv64(v166, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v169, v102))), R([vdupq_n_u32(0); 2]))), splat(63))), v121);
								v192 = bsl_w(v182, shrv64(v166, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v102, v169))), R([vdupq_n_u32(0); 2]))), splat(63))), v187);
								v193 = bsl_w(v178, v192, v177);
								v195 = bsl_w(v131, orr_r(v122, v193), v122);
								v196 = bic_r(v131, v90);
								v197 = any(&v196);
								if v197 {
									v200 = bsl_r(v196, add_r(v118, splat(1u32 as u32)), v118);
									(v117, v118, v119, v120, v121, v122) = (v196, v200, v167, v193, v192, v195);
									continue 'l6;
								} else {
									v125 = v195;
									break 'b16;
								}
							} else {
								v125 = v122;
								break 'b16;
							}
						} else {
							v125 = v122;
							break 'b16;
						}
					}
					v126 = bsl_w(v91, v125, splat64(0u64 as u64));
					v127 = orr_r(v90, v91);
					(v95, v96, v97) = (v127, v125, v126);
					break 'b5;
				}
			} else {
				(v95, v96, v97) = (v90, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v95, v96, v97) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v98 = bic_r(v7, v95);
		v99 = any(&v98);
		if v99 {
			'b18: {
				v204 = ceq_r(v52, splat(2u32 as u32));
				v205 = and_r(v98, v204);
				v206 = any(&v205);
				if v206 {
					v212 = ceq_r(a4, splat(0u32 as u32));
					v213 = bic_r(v205, v212);
					v214 = bsl_r(v213, v64, v56);
					v216 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v217 = cat_w(v214, R([vdupq_n_u32(0); 2]));
					v219 = lo::<2, 4>(bsl_w(v205, { let w0 = l64(v216); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v220 = add64(v216, splat64(63u64 as u64));
					v222 = add64(bsl_w(v205, { let w0 = l64(v220); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v225 = lt64(v222, cat_w(v68, R([vdupq_n_u32(0); 2])));
					v226 = bic_r(v205, v225);
					v228 = bsl_r(v226, v68, (lo::<2, 4>(v222)));
					(v237, v238, v239, v240, v241, v242) = (v205, v219, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v96);
					'l17: loop {
						'b28: {
							v243 = any(&v237);
							if v243 {
								v251 = clt_r(v238, v228);
								v252 = and_r(v237, v251);
								v253 = any(&v252);
								if v253 {
									'b38: {
										v256 = ice5815692f35f725(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v238);
										v257 = and_r(v252, v212);
										v258 = bic_r(v252, v212);
										v259 = any(&v257);
										if v259 {
											v262 = i4e43f5b40773d601(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, a0, a3, v256);
											v263 = v262;
											v266 = bsl_w(v257, sub64(v263, v72), v239);
											v269 = v266;
											break 'b38;
										} else {
											v269 = v239;
											break 'b38;
										}
									}
									v271 = bsl_w(v258, cat_w(v256, R([vdupq_n_u32(0); 2])), v269);
									v273 = mul64(cat_w(v238, R([vdupq_n_u32(0); 2])), v217);
									v275 = ge64(v273, add64(v216, splat64(64u64 as u64)));
									v279 = orr_r(v275, ge64(v216, add64(v273, v217)));
									v280 = and_r(v252, v279);
									v281 = bsl_w(v280, splat64(0u64 as u64), v240);
									v282 = bic_r(v252, v280);
									v284 = ge64(v273, v216);
									v285 = and_r(v282, v284);
									v286 = bic_r(v282, v284);
									v291 = bsl_w(v285, shlv64(v271, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v273, v216))), R([vdupq_n_u32(0); 2]))), splat(63))), v241);
									v296 = bsl_w(v286, shrv64(v271, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v216, v273))), R([vdupq_n_u32(0); 2]))), splat(63))), v291);
									v297 = bsl_w(v282, v296, v281);
									v299 = bsl_w(v252, orr_r(v242, v297), v242);
									v300 = bic_r(v252, v95);
									v301 = any(&v300);
									if v301 {
										v304 = bsl_r(v300, add_r(v238, splat(1u32 as u32)), v238);
										(v237, v238, v239, v240, v241, v242) = (v300, v304, v271, v297, v296, v299);
										continue 'l17;
									} else {
										v245 = v299;
										break 'b28;
									}
								} else {
									v245 = v242;
									break 'b28;
								}
							} else {
								v245 = v242;
								break 'b28;
							}
						}
						v246 = bic_r(v205, v95);
						v247 = bsl_w(v246, v245, v97);
						v248 = orr_r(v95, v246);
						(v231, v232, v233) = (v248, v245, v247);
						break 'b18;
					}
				} else {
					(v231, v232, v233) = (v95, v96, v97);
					break 'b18;
				}
			}
			v234 = bic_r(v98, v231);
			v235 = any(&v234);
			if v235 {
				'b37: {
					v308 = ceq_r(v52, splat(4u32 as u32));
					v309 = and_r(v234, v308);
					v310 = any(&v309);
					if v310 {
						'b40: {
							v314 = ceq_r(a4, splat(0u32 as u32));
							v315 = and_r(v309, v314);
							v316 = any(&v315);
							if v316 {
								v326 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v335, v336, v337) = (v315, v68, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v338 = any(&v335);
										if v338 {
											v344 = cgt_r(sub_r(v336, v337), splat(1u32 as u32));
											v345 = and_r(v335, v344);
											v346 = any(&v345);
											if v346 {
												v350 = R(core::array::from_fn(|r| vshlq_u32(add_r(v337, v336).0[r], vdupq_n_s32(-1))));
												v353 = add_r(add_r(splat(v42 as u32), mul_r(v350, splat(v44 as u32))), splat(48u32 as u32));
												v356 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v345, v353), 1);
												v358 = ge64(v326, v356);
												v359 = and_r(v345, v358);
												v360 = bic_r(v345, v358);
												v361 = bsl_r(v359, v350, v337);
												v362 = bsl_r(v360, v350, v336);
												v363 = bic_r(v345, v231);
												(v335, v336, v337) = (v363, v362, v361);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v340 = bic_r(v315, v231);
									(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v340, v337, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v232);
									'l59: loop {
										'b76: {
											v379 = any(&v366);
											if v379 {
												v386 = clt_r(v367, v68);
												v387 = and_r(v366, v386);
												v388 = any(&v387);
												if v388 {
													'b96: {
														v392 = add_r(splat(v42 as u32), mul_r(v367, splat(v44 as u32)));
														v393 = add_r(v392, splat(48u32 as u32));
														v396 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v387, v393), 1);
														v397 = add64(v326, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v387, v399);
														v401 = orr_r(v368, v400);
														v402 = bic_r(v387, v401);
														v403 = bic_r(v402, v231);
														v404 = any(&v403);
														if v404 {
															v409 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v392), 1);
															v410 = add_r(v392, splat(8u32 as u32));
															v413 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v410), 1);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<2, 4>(v417)), v369);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v370);
															v422 = mul_r(v367, splat(128u32 as u32));
															v423 = sub_r(v60, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v371));
															v430 = bsl_r(v403, v429, v372);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v231);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v326);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v373);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v326, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 2]));
																		v463 = bsl_r(v454, (lo::<2, 4>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v326, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 2]));
																v472 = add_r((lo::<2, 4>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v374));
																v479 = bsl_r(v436, v478, v375);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v376, v377, v378);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = i4e43f5b40773d601(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 2])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v326, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v326);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v504, v326))), R([vdupq_n_u32(0); 2]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v326, v504))), R([vdupq_n_u32(0); 2]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v231);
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
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v373, v374, v375, v376, v377, v378);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v367, splat(1u32 as u32)), v367);
														(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v381 = v449;
														break 'b76;
													}
												} else {
													v381 = v378;
													break 'b76;
												}
											} else {
												v381 = v378;
												break 'b76;
											}
										}
										v382 = bsl_w(v340, v381, v233);
										v383 = orr_r(v231, v340);
										(v329, v330, v331) = (v383, v381, v382);
										break 'b40;
									}
								}
							} else {
								(v329, v330, v331) = (v231, v232, v233);
								break 'b40;
							}
						}
						v332 = bic_r(v309, v329);
						v333 = any(&v332);
						if v333 {
							'b61: {
								v543 = cgt_r(v56, splat(0u32 as u32));
								v544 = and_r(v332, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v550 = cat_w(v56, R([vdupq_n_u32(0); 2]));
									v552 = lo::<2, 4>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v68, R([vdupq_n_u32(0); 2])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v68, (lo::<2, 4>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v330);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 2])), v550);
												v599 = add_r(splat(v42 as u32), mul_r(v584, splat(v44 as u32)));
												v602 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v599), 1);
												v603 = v602;
												v605 = sub64(v603, v72);
												v607 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v549, add64(v597, v550)));
												v612 = and_r(v592, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v585);
												v614 = bic_r(v592, v612);
												v616 = ge64(v597, v549);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v597, v549))), R([vdupq_n_u32(0); 2]))), splat(63))), v586);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v549, v597))), R([vdupq_n_u32(0); 2]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v592, orr_r(v587, v629), v587);
												v632 = bic_r(v592, v329);
												v633 = any(&v632);
												if v633 {
													v637 = bsl_r(v632, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v632, v637, v629, v628, v631);
													continue 'l60;
												} else {
													v564 = v631;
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
									v564 = v330;
									break 'b61;
								}
							}
							v565 = cat_w(v68, R([vdupq_n_u32(0); 2]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v56, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v332, v576);
							v578 = bsl_w(v577, v564, v331);
							v579 = orr_r(v329, v577);
							v580 = bic_r(v332, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v641 = lt64(v571, v573);
									v642 = and_r(v580, v641);
									v643 = bic_r(v580, v641);
									v644 = any(&v642);
									if v644 {
										v647 = sub64(v573, v571);
										v648 = cat_w(v64, R([vdupq_n_u32(0); 2]));
										v650 = lo::<2, 4>(bsl_w(v642, { let w0 = l64(v647); let w1 = l64(v648); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v653 = v650;
										break 'b89;
									} else {
										v653 = splat(v16 as u32);
										break 'b89;
									}
								}
								v654 = bsl_r(v643, splat(0u32 as u32), v653);
								v656 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v657 = cat_w(v64, R([vdupq_n_u32(0); 2]));
								v660 = add_r((lo::<2, 4>(bsl_w(v580, { let w0 = l64(v656); let w1 = l64(v657); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v662 = clt_r(v68, v660);
								v663 = bic_r(v580, v662);
								v664 = bsl_r(v663, v660, v68);
								(v666, v667, v668, v669, v670, v671, v672) = (v580, v654, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v673 = any(&v666);
										if v673 {
											v680 = clt_r(v667, v664);
											v681 = and_r(v666, v680);
											v682 = any(&v681);
											if v682 {
												v686 = add_r(splat(v42 as u32), mul_r(v667, splat(v44 as u32)));
												v687 = add_r(v686, splat(8u32 as u32));
												v690 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v687), 1);
												v691 = v690;
												v694 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v686), 1);
												v696 = sub64(v691, v694);
												v697 = { let w0 = l64(v696); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v699 = bsl_r(v681, (lo::<2, 4>(v697)), v668);
												v701 = bsl_r(v681, sub_r(splat(64u32 as u32), v699), v669);
												v702 = add_r(v686, splat(48u32 as u32));
												v705 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v702), 1);
												v706 = shl64(v705, (7u64 as u32) % 64);
												v708 = orr_r(v706, cat_w(v701, R([vdupq_n_u32(0); 2])));
												v711 = add64(v571, mul64(cat_w(v667, R([vdupq_n_u32(0); 2])), v657));
												v712 = ge64(v711, v574);
												v716 = orr_r(v712, ge64(v573, add64(v711, v657)));
												v717 = and_r(v681, v716);
												v718 = bsl_w(v717, splat64(0u64 as u64), v670);
												v719 = bic_r(v681, v717);
												v721 = ge64(v711, v573);
												v722 = and_r(v719, v721);
												v723 = bic_r(v719, v721);
												v728 = bsl_w(v722, shlv64(v708, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v711, v573))), R([vdupq_n_u32(0); 2]))), splat(63))), v671);
												v733 = bsl_w(v723, shrv64(v708, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v573, v711))), R([vdupq_n_u32(0); 2]))), splat(63))), v728);
												v734 = bsl_w(v719, v733, v718);
												v736 = bsl_w(v681, orr_r(v672, v734), v672);
												v737 = bic_r(v681, v579);
												v738 = any(&v737);
												if v738 {
													v742 = bsl_r(v737, add_r(v667, splat(1u32 as u32)), v667);
													(v666, v667, v668, v669, v670, v671, v672) = (v737, v742, v699, v701, v734, v733, v736);
													continue 'l97;
												} else {
													v675 = v736;
													break 'b111;
												}
											} else {
												v675 = v672;
												break 'b111;
											}
										} else {
											v675 = v672;
											break 'b111;
										}
									}
									v676 = bsl_w(v580, v675, v578);
									v677 = orr_r(v579, v580);
									(v319, v320, v321) = (v677, v675, v676);
									break 'b37;
								}
							} else {
								(v319, v320, v321) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v319, v320, v321) = (v329, v330, v331);
							break 'b37;
						}
					} else {
						(v319, v320, v321) = (v231, v232, v233);
						break 'b37;
					}
				}
				v322 = bic_r(v234, v319);
				v323 = any(&v322);
				if v323 {
					'b58: {
						v746 = ceq_r(v52, splat(5u32 as u32));
						v747 = and_r(v322, v746);
						v748 = any(&v747);
						if v748 {
							'b63: {
								v752 = v40.wrapping_add(((v46 as u64)));
								v756 = add64(splat64(v752 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v48 as u32)), R([vdupq_n_u32(0); 2])));
								v758 = ceq_r(a4, splat(1u32 as u32));
								v759 = and_r(v747, v758);
								v760 = any(&v759);
								if v760 {
									v769 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v770 = cat_w(v56, R([vdupq_n_u32(0); 2]));
									v772 = lo::<2, 4>(bsl_w(v759, { let w0 = l64(v769); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v773 = add64(v769, splat64(63u64 as u64));
									v775 = add64(bsl_w(v759, { let w0 = l64(v773); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v778 = lt64(v775, cat_w(v68, R([vdupq_n_u32(0); 2])));
									v779 = bic_r(v759, v778);
									v781 = bsl_r(v779, v68, (lo::<2, 4>(v775)));
									(v790, v791, v792, v793, v794) = (v759, v772, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l62: loop {
										'b83: {
											v795 = any(&v790);
											if v795 {
												v803 = clt_r(v791, v781);
												v804 = and_r(v790, v803);
												v805 = any(&v804);
												if v805 {
													v809 = mul64(cat_w(v791, R([vdupq_n_u32(0); 2])), v770);
													v813 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v791), R([vdupq_n_u32(0); 2]))), v804);
													v814 = v813;
													v816 = sub64(v814, v72);
													v818 = ge64(v809, add64(v769, splat64(64u64 as u64)));
													v822 = orr_r(v818, ge64(v769, add64(v809, v770)));
													v823 = and_r(v804, v822);
													v824 = bsl_w(v823, splat64(0u64 as u64), v792);
													v825 = bic_r(v804, v823);
													v827 = ge64(v809, v769);
													v828 = and_r(v825, v827);
													v829 = bic_r(v825, v827);
													v834 = bsl_w(v828, shlv64(v816, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v809, v769))), R([vdupq_n_u32(0); 2]))), splat(63))), v793);
													v839 = bsl_w(v829, shrv64(v816, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v769, v809))), R([vdupq_n_u32(0); 2]))), splat(63))), v834);
													v840 = bsl_w(v825, v839, v824);
													v842 = bsl_w(v804, orr_r(v794, v840), v794);
													v843 = bic_r(v804, v319);
													v844 = any(&v843);
													if v844 {
														v848 = bsl_r(v843, add_r(v791, splat(1u32 as u32)), v791);
														(v790, v791, v792, v793, v794) = (v843, v848, v840, v839, v842);
														continue 'l62;
													} else {
														v797 = v842;
														break 'b83;
													}
												} else {
													v797 = v794;
													break 'b83;
												}
											} else {
												v797 = v794;
												break 'b83;
											}
										}
										v798 = bic_r(v759, v319);
										v799 = bsl_w(v798, v797, v321);
										v800 = orr_r(v319, v798);
										(v784, v785, v786) = (v800, v797, v799);
										break 'b63;
									}
								} else {
									(v784, v785, v786) = (v319, v320, v321);
									break 'b63;
								}
							}
							v787 = bic_r(v747, v784);
							v788 = any(&v787);
							if v788 {
								v852 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v853 = cat_w(v64, R([vdupq_n_u32(0); 2]));
								v855 = lo::<2, 4>(bsl_w(v787, { let w0 = l64(v852); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v856 = add64(v852, splat64(63u64 as u64));
								v858 = add64(bsl_w(v787, { let w0 = l64(v856); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v861 = lt64(v858, cat_w(v60, R([vdupq_n_u32(0); 2])));
								v862 = bic_r(v787, v861);
								v864 = bsl_r(v862, v60, (lo::<2, 4>(v858)));
								(v867, v868, v869, v870, v871) = (v787, v855, splat64(v25 as u64), splat64(v25 as u64), v785);
								'l84: loop {
									'b100: {
										v872 = any(&v867);
										if v872 {
											v879 = clt_r(v868, v864);
											v880 = and_r(v867, v879);
											v881 = any(&v880);
											if v881 {
												v884 = i4e43f5b40773d601(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v880, a0, a3, v868);
												v885 = v884;
												(v888, v889, v890) = (v880, splat(0u32 as u32), v68);
												'l107: loop {
													'b119: {
														v891 = any(&v888);
														if v891 {
															v926 = clt_r(v889, v890);
															v927 = and_r(v888, v926);
															v928 = any(&v927);
															if v928 {
																v932 = R(core::array::from_fn(|r| vshlq_u32(add_r(v889, v890).0[r], vdupq_n_s32(-1))));
																v936 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v932), R([vdupq_n_u32(0); 2]))), v927);
																v939 = lt64s(v936, v885);
																v940 = and_r(v927, v939);
																v941 = bic_r(v927, v939);
																v943 = bsl_r(v940, add_r(v932, splat(1u32 as u32)), v889);
																v944 = bsl_r(v941, v932, v890);
																v945 = bic_r(v927, v784);
																(v888, v889, v890) = (v945, v943, v944);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v893 = bic_r(v880, v784);
													v895 = mul64(cat_w(v868, R([vdupq_n_u32(0); 2])), v853);
													v896 = cat_w(v889, R([vdupq_n_u32(0); 2]));
													v898 = ge64(v895, add64(v852, splat64(64u64 as u64)));
													v902 = orr_r(v898, ge64(v852, add64(v895, v853)));
													v903 = and_r(v893, v902);
													v904 = bsl_w(v903, splat64(0u64 as u64), v869);
													v905 = bic_r(v893, v903);
													v907 = ge64(v895, v852);
													v908 = and_r(v905, v907);
													v909 = bic_r(v905, v907);
													v914 = bsl_w(v908, shlv64(v896, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v895, v852))), R([vdupq_n_u32(0); 2]))), splat(63))), v870);
													v919 = bsl_w(v909, shrv64(v896, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v852, v895))), R([vdupq_n_u32(0); 2]))), splat(63))), v914);
													v920 = bsl_w(v905, v919, v904);
													v922 = bsl_w(v893, orr_r(v871, v920), v871);
													v923 = any(&v893);
													if v923 {
														v949 = bsl_r(v893, add_r(v868, splat(1u32 as u32)), v868);
														(v867, v868, v869, v870, v871) = (v893, v949, v920, v919, v922);
														continue 'l84;
													} else {
														v874 = v922;
														break 'b100;
													}
												}
											} else {
												v874 = v871;
												break 'b100;
											}
										} else {
											v874 = v871;
											break 'b100;
										}
									}
									v875 = bsl_w(v787, v874, v786);
									v876 = orr_r(v784, v787);
									(v763, v764) = (v876, v875);
									break 'b58;
								}
							} else {
								(v763, v764) = (v784, v786);
								break 'b58;
							}
						} else {
							(v763, v764) = (v319, v321);
							break 'b58;
						}
					}
					v765 = bic_r(v322, v763);
					v766 = bsl_w(v765, splat64(0u64 as u64), v764);
					v209 = v766;
					break 'b13;
				} else {
					v209 = v321;
					break 'b13;
				}
			} else {
				v209 = v233;
				break 'b13;
			}
		} else {
			v209 = v97;
			break 'b13;
		}
	}
	return v209;
}

/// `consolidate_passes_again`'s chunk of every lane.
pub(super) unsafe fn i793cdce2fb4ec6a9(cx: Cx) {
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
	i9cd51a59878edc8a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_key`, called.
pub(super) unsafe fn i79489e7972ecc313(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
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
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i86d86791aa728a19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = i86d86791aa728a19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = iee38f807b53b48fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `rr_counted`, called.
pub(super) unsafe fn i797443c62058487e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = if06a6d26c65167f6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = if06a6d26c65167f6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i21179e79bde77c02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `phase_pstarts`, called.
pub(super) unsafe fn i79b2acb5a73cc6fb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = id584b6ae61160a35(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = id584b6ae61160a35(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words2(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i79b5ad9c0979972f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v230: R<4>;
	let mut v232: u64;
	let mut v234: R<2>;
	let mut v236: u32;
	let mut v243: u32;
	let mut v251: u32;
	v7 = k;
	v61 = (l64(a3)[first(&v7)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 40448);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v7, v75);
		v77 = bic_r(v7, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				v141 = fla(cx.fp as u64 + 23808, 176);
				cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v67 as u64); 8], &v138, 176);
				v144 = lda_u32(add64(v90, splat64(0u64 as u64)), v138);
				v145 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v138, v141, v144);
				v146 = lda_u64(v96, v138);
				v148 = add64(v145, v146);
				v150 = lda_u32(add64(v148, splat64(336u64 as u64)), v138);
				v152 = lda_u32(add64(v148, splat64(332u64 as u64)), v138);
				v154 = clt_r(v150, v152);
				v155 = bic_r(v138, v154);
				v158 = cge_r(v109, bsl_r(v155, v152, v150));
				v159 = and_r(v138, v158);
				v160 = orr_r(v137, v159);
				v161 = bic_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					v165 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(0u32 as u32));
					v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, (lo::<2, 4>(v165)));
					v168 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(1u32 as u32));
					v169 = lo::<2, 4>(v168);
					v170 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(2u32 as u32));
					v171 = lo::<2, 4>(v170);
					v172 = fla(cx.fp as u64 + 20992, 32);
					zro(at((cx.fp as u64 + 20992), iota(0), 32), &v161, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v175 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v177 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v179 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v181 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v183 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v185 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v187 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v171, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v194, v195) = (v161, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v196 = any(&v194);
							if v196 {
								v203 = clt_r(v195, v191);
								v204 = and_r(v194, v203);
								v205 = any(&v204);
								if v205 {
									v208 = (words2(v195)[first(&v204)] as u32);
									i483c67b270f6ccc2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v204, v172, v167, v169, v171, v208);
									v210 = bic_r(v204, v160);
									v211 = any(&v210);
									if v211 {
										v215 = bsl_r(v210, add_r(v195, splat(1u32 as u32)), v195);
										(v194, v195) = (v210, v215);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v199 = lda_u32(add64(v90, splat64(12u64 as u64)), v161);
						v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, v199);
						if v162 {
							v218 = 0u32;
							'l22: loop {
								'b26: {
									if v162 {
										v223 = 0u32;
										'l25: loop {
											v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v109));
											v230 = add64(v200, cat_w(add_r(add_r(v225, splat(4u32.wrapping_mul(v218) as u32)), splat(v223 as u32)), R([vdupq_n_u32(0); 2])));
											v232 = ((v218 as u64)).wrapping_mul(4u64);
											v234 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v232 as u64))) as *const u8, iota(0), 32);
											v236 = 24u32.wrapping_sub(8u32.wrapping_mul(v223));
											sta_u8(v230, v161, and_r(R(core::array::from_fn(|r| vshlq_u32(v234.0[r], vdupq_n_s32(-(((v236 as u32) % 32) as i32))))), splat(0xff)));
											if v162 {
												v243 = v223.wrapping_add(1u32);
												if v162 {
													if ((v243 < 4u32)) {
														v223 = v243;
														continue 'l25;
													} else {
														break 'b26;
													}
												} else {
													break 'b26;
												}
											} else {
												break 'b26;
											}
										}
									} else {
										break 'b26;
									}
								}
								if v162 {
									v251 = v218.wrapping_add(1u32);
									if v162 {
										if ((v251 < 8u32)) {
											v218 = v251;
											continue 'l22;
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
		} else {
			return ;
		}
	} else {
		ia9261c6f39683cf9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `drop_parts_clear_items_inner`, called.
pub(super) unsafe fn i7a0df7346fc297e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i592d070752b25a9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items_n`, called.
pub(super) unsafe fn i7a98476a49a5b6e8(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v60: R<4>;
	let mut v61: R<2>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v26 = v61;
			break 'b5;
		} else {
			v24 = i3167e0a41d04054c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_segments_items_inner`, called.
pub(super) unsafe fn i7aa9e6342d570a89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i6055a82274852d9c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_fences_items_inner`, called.
pub(super) unsafe fn i7aacd3aff9b73d26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i82158be3f1907877(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i596b474c9b0845d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ukl_stc_u32`, called.
pub(super) unsafe fn i7ac77141bffd6e73(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<4>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<2, 4>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `k0_relation`, called.
pub(super) unsafe fn i7afb51a391d03cd1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = i9a5978ec0a59bd5d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v7);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = i5d0ba81a8b042533(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `ungiven_one`, called.
pub(super) unsafe fn i7b2c012872be6d3f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: i32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v28: u32;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v92: R<2>;
	let mut v94: u32;
	let mut v98: u32;
	let mut v100: u64;
	let mut v101: R<2>;
	let mut v105: R<4>;
	let mut v106: i32;
	let mut v95: R<4>;
	let mut v115: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, splat(a1 as u32), a2);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 2]));
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v28 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v26 < v28)) {
					v36 = v26;
					break 'b6;
				} else {
					v36 = v28;
					break 'b6;
				}
			}
			(v38, v39, v40, v41, v42) = (v22, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v21);
			'l7: loop {
				'b12: {
					v43 = any(&v38);
					if v43 {
						v51 = clt_r(v39, splat(v36 as u32));
						v52 = and_r(v38, v51);
						v53 = any(&v52);
						if v53 {
							'b17: {
								v57 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v58 = mul_r(splat(4u32 as u32), v39);
								v63 = ld_u32((0u64.wrapping_add((v57 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v52, v58), 1);
								v64 = bsl_r(v52, v63, v40);
								v65 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v64.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v66 = v65;
								v67 = and_r(v52, v66);
								v68 = any(&v67);
								if v68 {
									v71 = i45e2f1c3854f270a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, splat64(a0 as u64), a1, a2, splat64(a3 as u64), v39, a4);
									v72 = bsl_r(v67, v71, v65);
									v75 = v72;
									break 'b17;
								} else {
									v75 = v65;
									break 'b17;
								}
							}
							v76 = v75;
							v77 = and_r(v52, v76);
							v78 = bsl_r(v77, splat(0u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v52, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v80, v84, v64, v78, v79);
								continue 'l7;
							} else {
								(v45, v46) = (v79, v78);
								break 'b12;
							}
						} else {
							(v45, v46) = (v42, v41);
							break 'b12;
						}
					} else {
						(v45, v46) = (v42, v41);
						break 'b12;
					}
				}
				v47 = bic_r(v22, v45);
				v48 = any(&v47);
				if v48 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v48 {
									if ((0u32 < a4)) {
										v94 = 0u32;
										'l28: loop {
											v95 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, splat(a1 as u32), a2, splat(v94 as u32));
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, splat64(a5 as u64), a6, splat(v94 as u32), v95);
											if v48 {
												v115 = v94.wrapping_add(1u32);
												if v48 {
													if ((v115 < a4)) {
														v94 = v115;
														continue 'l28;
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
								} else {
									break 'b27;
								}
							}
							v98 = ((-1i64 as i32) as u32);
							v100 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v101 = mul_r(splat(4u32 as u32), a6);
							v105 = add64(splat64(a5 as u64), add64(splat64(v100 as u64), cat_w(v101, R([vdupq_n_u32(0); 2]))));
							v106 = (v98 as i32);
							{ let i = words2(v101); stj_u32(v47, splat(v106 as u32), |j| ((0u64.wrapping_add((v100 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i71858fca522c78a7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v47, a5, a6, splat(v106 as u32));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v92 = bsl_r(v47, splat(1u32 as u32), v46);
					v32 = v92;
					break 'b5;
				} else {
					v32 = v46;
					break 'b5;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_open_items`'s chunk of every lane.
pub(super) unsafe fn i7b46df777d185d8d(cx: Cx) {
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
	i833aae4e607aac86(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_mode`, called.
pub(super) unsafe fn i7b6d5dc9bac15dbe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	'b5: {
		v6 = k;
		v26 = (l64(a0)[first(&v6)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v6, v28);
		v30 = (l64(a1)[first(&v6)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v6, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v6)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v6, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
				v46 = and_r(v45, splat(255u32 as u32));
				v49 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
				v50 = add_r(a5, splat(32u32 as u32));
				v53 = lda_u32(add64(a0, cat_w(v50, R([vdupq_n_u32(0); 2]))), v6);
				v54 = ceq_r(v53, splat(2u32 as u32));
				v56 = orr_r(v54, ceq_r(v53, splat(4u32 as u32)));
				v58 = orr_r(v56, ceq_r(v53, splat(5u32 as u32)));
				v59 = v58;
				v60 = and_r(v6, v59);
				v61 = any(&v60);
				if v61 {
					v67 = if759828690790dfd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v60, a0, a1, a2, a3, a4, v50);
					v69 = bsl_r(v60, ne64(v67, a2), v58);
					v72 = v69;
					break 'b6;
				} else {
					v72 = v58;
					break 'b6;
				}
			}
			v73 = v72;
			v74 = and_r(v6, v73);
			v75 = 0u64.wrapping_shl(32u64 as u32);
			v76 = bic_r(v6, v74);
			v77 = any(&v76);
			if v77 {
				v80 = ceq_r(v46, splat(6u32 as u32));
				v81 = and_r(v76, v80);
				v82 = 1u64.wrapping_shl(32u64 as u32);
				v83 = bsl_w(v81, splat64(v82 as u64), splat64(v75 as u64));
				v84 = orr_r(v74, v81);
				v85 = bic_r(v76, v84);
				v86 = any(&v85);
				if v86 {
					'b13: {
						v89 = ceq_r(v46, splat(2u32 as u32));
						v90 = v89;
						v91 = bic_r(v85, v90);
						v92 = ceq_r(v46, splat(3u32 as u32));
						v93 = v92;
						v94 = bic_r(v91, v93);
						v100 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v91, bsl_r(v94, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
						v101 = add_r(a5, splat(48u32 as u32));
						v104 = lda_u32(add64(a0, cat_w(v100, R([vdupq_n_u32(0); 2]))), v85);
						v105 = ceq_r(v104, splat(2u32 as u32));
						v107 = orr_r(v105, ceq_r(v104, splat(4u32 as u32)));
						v110 = orr_r(v107, ceq_r(v104, splat(5u32 as u32)));
						v111 = and_r(v85, v110);
						v112 = any(&v111);
						if v112 {
							v115 = if759828690790dfd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v111, a0, a1, a2, a3, a4, v100);
							v116 = lt64s(v115, splat64((0i64 as i64) as u64));
							v120 = orr_r(v116, ge64s(v115, cat_w(v49, R([vdupq_n_u32(0); 2]))));
							v121 = and_r(v111, v120);
							v122 = bsl_w(v121, splat64(v75 as u64), v83);
							v123 = orr_r(v84, v121);
							v124 = bic_r(v111, v123);
							v127 = bsl_w(v124, orr_r(splat64(v82 as u64), v115), v122);
							v128 = orr_r(v123, v124);
							(v131, v132) = (v128, v127);
							break 'b13;
						} else {
							(v131, v132) = (v84, v83);
							break 'b13;
						}
					}
					v133 = bic_r(v85, v131);
					v134 = any(&v133);
					if v134 {
						'b18: {
							v136 = orr_r(v89, v92);
							v137 = v136;
							v138 = and_r(v133, v137);
							v139 = any(&v138);
							if v139 {
								v144 = lda_u32(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v138);
								v145 = ceq_r(v144, splat(2u32 as u32));
								v147 = orr_r(v145, ceq_r(v144, splat(4u32 as u32)));
								v150 = bsl_r(v138, orr_r(v147, ceq_r(v144, splat(5u32 as u32))), v136);
								v153 = v150;
								break 'b18;
							} else {
								v153 = v136;
								break 'b18;
							}
						}
						'b21: {
							v154 = v153;
							v155 = and_r(v133, v154);
							v156 = any(&v155);
							if v156 {
								v158 = if759828690790dfd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v155, a0, a1, a2, a3, a4, v101);
								v159 = lt64s(v158, splat64((0i64 as i64) as u64));
								v163 = orr_r(v159, ge64s(v158, cat_w(v49, R([vdupq_n_u32(0); 2]))));
								v164 = and_r(v155, v163);
								v165 = bsl_w(v164, splat64(v75 as u64), v132);
								v166 = orr_r(v131, v164);
								v167 = bic_r(v155, v166);
								v168 = 2u64.wrapping_shl(32u64 as u32);
								v171 = bsl_w(v167, orr_r(splat64(v168 as u64), v158), v165);
								v172 = orr_r(v166, v167);
								(v175, v176) = (v172, v171);
								break 'b21;
							} else {
								(v175, v176) = (v131, v132);
								break 'b21;
							}
						}
						v177 = bic_r(v133, v175);
						v179 = ceq_r(v49, splat(0u32 as u32));
						v180 = bic_r(v177, v179);
						v184 = bsl_w(v177, shl64(cat_w(bsl_r(v180, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v176);
						v65 = v184;
						break 'b5;
					} else {
						v65 = v132;
						break 'b5;
					}
				} else {
					v65 = v83;
					break 'b5;
				}
			} else {
				v65 = splat64(v75 as u64);
				break 'b5;
			}
		} else {
			v63 = id76fc48e83ac7c22(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v26, v30, a2, v35, a4, a5);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i7b73e2c99ce848c3(cx: Cx) {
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
	idfb5a74e23cf8950(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_again_inner`, called.
pub(super) unsafe fn i7bd0d707391cf141(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v196: R<2>;
	let mut v173: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 2])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = ifde2db4b97a6c9e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 2])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = ia32458c3336dc519(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words2(v191)[first(&v124)] as u32);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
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
				if v60 {
					i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i9cd51a59878edc8a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

