//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i3cff7ecd2c72dd8c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v241: bool;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v227: u32;
	let mut v228: bool;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v298: bool;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v353: bool;
	let mut v284: R<2>;
	let mut v326: u32;
	let mut v327: bool;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v394: bool;
	let mut v293: R<2>;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v374: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v348: R<2>;
	let mut v384: R<2>;
	let mut v429: u32;
	let mut v430: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v448: bool;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v590: bool;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v565: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v626: R<2>;
	let mut v627: u64;
	let mut v628: u32;
	let mut v629: R<4>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v640: R<2>;
	let mut v643: R<4>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v982: u64;
	let mut v983: u32;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v668: u32;
	let mut v669: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v1024: u64;
	let mut v1026: u32;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: bool;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v693: bool;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v1034: u64;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v561: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v979: R<2>;
	let mut v558: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v715: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v738: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v748: R<2>;
	let mut v750: R<4>;
	let mut v751: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v768: bool;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v770: R<2>;
	let mut v975: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v784: R<4>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: u32;
	let mut v792: u32;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v827: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v863: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v864: bool;
	let mut v939: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v941: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: bool;
	let mut v889: u32;
	let mut v890: u32;
	let mut v891: bool;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v963: R<2>;
	let mut v966: R<2>;
	let mut v968: R<4>;
	let mut v969: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v916: R<2>;
	let mut v918: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v928: R<2>;
	let mut v930: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v27, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v27, v132);
		v134 = bic_r(v27, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v154 = (cx.fp as u64).wrapping_add(19968);
				v155 = (cx.fp as u64).wrapping_add(26880);
				if090ee4e42f84352(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				core::ptr::copy((v155 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				v161 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v161);
				v163 = i091bf1ae9ad426a1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v165 = (((v162.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v166 = v162.wrapping_add(504u64);
				v167 = (((v166 as u64)) as *const u32).read_unaligned();
				(v170, v171) = (v150, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v172 = any(&v170);
						if v172 {
							v175 = clt_r(v171, splat(v163 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								'b25: {
									v181 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v171));
									v184 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v181), 1);
									v185 = add_r(v181, splat(4u32 as u32));
									v188 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v185), 1);
									v189 = add_r(v181, splat(12u32 as u32));
									v192 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v189), 1);
									v193 = ceq_r(v192, splat(0u32 as u32));
									v196 = and_r(v193, cgt_r(v188, splat(0u32 as u32)));
									v197 = and_r(v176, v196);
									v198 = any(&v197);
									if v198 {
										'b29: {
											v202 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v184));
											v205 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v197, v202), 1);
											v206 = add_r(v205, splat(20u32 as u32));
											v209 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v197, v206), 1);
											v210 = cne_r(v209, splat(0u32 as u32));
											v211 = v210;
											v212 = and_r(v197, v211);
											v213 = any(&v212);
											if v213 {
												v227 = (words2(v205)[first(&v212) & 7] as u32);
												v228 = i041810dae31b597e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v212, v162, v227);
												v229 = bsl_r(v212, splat(if v228 { u32::MAX } else { 0 }), v210);
												v232 = v229;
												break 'b29;
											} else {
												v232 = v210;
												break 'b29;
											}
										}
										v233 = bsl_r(v197, v232, splat(if false { u32::MAX } else { 0 }));
										v216 = v233;
										break 'b25;
									} else {
										v216 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v217 = add_r(v181, splat(8u32 as u32));
								v219 = add64(splat64(v162 as u64), cat_w(v217, R([vdupq_n_u32(0); 2])));
								v220 = v216;
								v221 = bic_r(v176, v220);
								{ let i = words2(v217); stj_u32(v176, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v224 = bic_r(v176, v149);
								v225 = any(&v224);
								if v225 {
									v236 = bsl_r(v224, add_r(v171, splat(1u32 as u32)), v171);
									(v170, v171) = (v224, v236);
									continue 'l13;
								} else {
									(v239, v240) = (v150, splat(0u32 as u32));
									break 'b18;
								}
							} else {
								(v239, v240) = (v150, splat(0u32 as u32));
								break 'b18;
							}
						} else {
							(v239, v240) = (v150, splat(0u32 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v241 = any(&v239);
							if v241 {
								v244 = clt_r(v240, splat(v163 as u32));
								v245 = and_r(v239, v244);
								v246 = any(&v245);
								if v246 {
									'b36: {
										v250 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v240));
										v251 = add_r(v250, splat(8u32 as u32));
										v253 = add64(splat64(v162 as u64), cat_w(v251, R([vdupq_n_u32(0); 2])));
										v254 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v245, v251), 1);
										v256 = cne_r(and_r(v254, splat(1u32 as u32)), splat(0u32 as u32));
										v257 = v256;
										v258 = and_r(v245, v257);
										v259 = any(&v258);
										if v259 {
											v264 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v250), 1);
											v266 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v264));
											v269 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v266), 1);
											v270 = add_r(v269, splat(8u32 as u32));
											v273 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v270), 1);
											v274 = (words2(v273)[first(&v258) & 7] as u32);
											v275 = i40cd761f84bbdb01(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v162, v163, v165, v274, v274);
											v276 = bsl_r(v258, splat(if v275 { u32::MAX } else { 0 }), v256);
											v279 = v276;
											break 'b36;
										} else {
											v279 = v256;
											break 'b36;
										}
									}
									'b46: {
										v280 = v279;
										v281 = and_r(v245, v280);
										v282 = any(&v281);
										if v282 {
											v284 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v281, v251), 1);
											{ let i = words2(v251); stj_u32(v281, orr_r(v284, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v289 = bic_r(v245, v149);
									v290 = any(&v289);
									if v290 {
										v293 = bsl_r(v289, add_r(v240, splat(1u32 as u32)), v240);
										(v239, v240) = (v289, v293);
										continue 'l18;
									} else {
										(v296, v297) = (v150, splat(0u32 as u32));
										break 'b28;
									}
								} else {
									(v296, v297) = (v150, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v296, v297) = (v150, splat(0u32 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v298 = any(&v296);
								if v298 {
									v301 = clt_r(v297, splat(v163 as u32));
									v302 = and_r(v296, v301);
									v303 = any(&v302);
									if v303 {
										'b47: {
											v307 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v297));
											v308 = add_r(v307, splat(12u32 as u32));
											v311 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v302, v308), 1);
											v312 = ceq_r(v311, splat(0u32 as u32));
											v313 = v312;
											v314 = and_r(v302, v313);
											v315 = add_r(v307, splat(4u32 as u32));
											v318 = ld_u32(base_on(&v314, 0u64.wrapping_add((v162 as u64))), ix_on(v314, v315), 1);
											v320 = and_r(v312, cgt_r(v318, splat(0u32 as u32)));
											v321 = v320;
											v322 = and_r(v302, v321);
											v323 = any(&v322);
											if v323 {
												v326 = (words2(v297)[first(&v322) & 7] as u32);
												v327 = i9190da21570bc5cd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v322, v162, v163, v165, v326);
												v328 = bsl_r(v322, splat(if v327 { u32::MAX } else { 0 }), v320);
												v331 = v328;
												break 'b47;
											} else {
												v331 = v320;
												break 'b47;
											}
										}
										'b59: {
											v332 = v331;
											v333 = and_r(v302, v332);
											v334 = any(&v333);
											if v334 {
												v336 = add_r(v307, splat(8u32 as u32));
												v338 = add64(splat64(v162 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
												v339 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v333, v336), 1);
												{ let i = words2(v336); stj_u32(v333, orr_r(v339, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v344 = bic_r(v302, v149);
										v345 = any(&v344);
										if v345 {
											v348 = bsl_r(v344, add_r(v297, splat(1u32 as u32)), v297);
											(v296, v297) = (v344, v348);
											continue 'l28;
										} else {
											(v351, v352) = (v150, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v351, v352) = (v150, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v351, v352) = (v150, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v353 = any(&v351);
									if v353 {
										v356 = clt_r(v352, splat(v163 as u32));
										v357 = and_r(v351, v356);
										v358 = any(&v357);
										if v358 {
											'b60: {
												v362 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v352));
												v363 = add_r(v362, splat(8u32 as u32));
												v366 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v357, v363), 1);
												v369 = cne_r(and_r(v366, splat(8u32 as u32)), splat(0u32 as u32));
												v370 = and_r(v357, v369);
												v371 = any(&v370);
												if v371 {
													v374 = add_r(v362, splat(12u32 as u32));
													{ let i = words2(v374); stj_u32(v370, splat(9u32 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v380 = bic_r(v357, v149);
											v381 = any(&v380);
											if v381 {
												v384 = bsl_r(v380, add_r(v352, splat(1u32 as u32)), v352);
												(v351, v352) = (v380, v384);
												continue 'l39;
											} else {
												(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v394 = any(&v387);
										if v394 {
											v403 = clt_r(v388, splat(v163 as u32));
											v404 = and_r(v387, v403);
											v405 = any(&v404);
											if v405 {
												'b73: {
													v409 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v388));
													v412 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v409), 1);
													v413 = add_r(v409, splat(4u32 as u32));
													v416 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v413), 1);
													v417 = add_r(v409, splat(12u32 as u32));
													v420 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v417), 1);
													v422 = cne_r(v420, splat(0u32 as u32));
													v423 = and_r(v404, v422);
													v424 = bic_r(v404, v423);
													v425 = bic_r(v424, v149);
													v426 = any(&v425);
													if v426 {
														v429 = (words2(v388)[first(&v425) & 7] as u32);
														v430 = i2274673e455c146a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v425, v162, v163, v165, v429);
														(v441, v442, v443, v444, v445, v446, v447) = (v425, splat(0u32 as u32), v389, v390, v391, v392, v393);
														'l72: loop {
															v448 = any(&v441);
															if v448 {
																v451 = clt_r(v442, v416);
																v452 = and_r(v441, v451);
																v453 = any(&v452);
																if v453 {
																	'b92: {
																		v458 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), add_r(v412, v442)));
																		v461 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v452, v458), 1);
																		v462 = add_r(v461, splat(20u32 as u32));
																		v465 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v452, v462), 1);
																		v467 = ceq_r(v465, splat(0u32 as u32));
																		v468 = and_r(v452, v467);
																		v469 = bic_r(v452, v468);
																		v471 = ceq_r(v465, splat(2u32 as u32));
																		v472 = and_r(v469, v471);
																		v473 = bsl_r(v472, splat(3u32 as u32), splat(0u32 as u32));
																		v474 = orr_r(v468, v472);
																		v475 = bic_r(v469, v474);
																		v476 = add_r(v461, splat(16u32 as u32));
																		v479 = ld_u32(base_on(&v475, 0u64.wrapping_add((v162 as u64))), ix_on(v475, v476), 1);
																		v481 = ceq_r(v479, splat(4294967295u32 as u32));
																		v482 = bic_r(v475, v481);
																		v484 = bsl_r(v475, bsl_r(v482, splat(2u32 as u32), splat(1u32 as u32)), v473);
																		if v430 {
																			v488 = bsl_r(v452, ceq_r(v484, splat(3u32 as u32)), splat(if v430 { u32::MAX } else { 0 }));
																			v491 = v488;
																			break 'b92;
																		} else {
																			v491 = splat(if v430 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v492 = v491;
																		v493 = and_r(v452, v492);
																		v494 = bic_r(v452, v493);
																		v495 = bic_r(v494, v149);
																		v496 = any(&v495);
																		if v496 {
																			'b110: {
																				v499 = ceq_r(v484, splat(0u32 as u32));
																				v500 = and_r(v495, v499);
																				v501 = bic_r(v495, v499);
																				v503 = bsl_r(v500, add_r(v443, splat(1u32 as u32)), v443);
																				v505 = ceq_r(v484, splat(1u32 as u32));
																				v506 = and_r(v501, v505);
																				v507 = bic_r(v501, v505);
																				v509 = bsl_r(v506, add_r(v444, splat(1u32 as u32)), v444);
																				v510 = ceq_r(v484, splat(2u32 as u32));
																				v511 = v510;
																				v512 = and_r(v507, v511);
																				v513 = bic_r(v507, v511);
																				v515 = bsl_r(v512, add_r(v445, splat(1u32 as u32)), v445);
																				v517 = bsl_r(v513, add_r(v446, splat(1u32 as u32)), v446);
																				v518 = and_r(v495, v511);
																				v519 = any(&v518);
																				if v519 {
																					'b117: {
																						v531 = add_r(add_r(v461, splat(48u32 as u32)), splat(4u32 as u32));
																						v534 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v518, v531), 1);
																						v535 = add_r(v461, splat(8u32 as u32));
																						v538 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v518, v535), 1);
																						v539 = ceq_r(v534, v538);
																						v540 = v539;
																						v541 = bic_r(v518, v540);
																						v542 = any(&v541);
																						if v542 {
																							v551 = (words2(v534)[first(&v541) & 7] as u32);
																							v552 = (words2(v538)[first(&v541) & 7] as u32);
																							v553 = i40cd761f84bbdb01(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v541, v162, v163, v165, v551, v552);
																							v554 = bsl_r(v541, splat(if v553 { u32::MAX } else { 0 }), v539);
																							v557 = v554;
																							break 'b117;
																						} else {
																							v557 = v539;
																							break 'b117;
																						}
																					}
																					v558 = bsl_r(v518, v557, v510);
																					v545 = v558;
																					break 'b110;
																				} else {
																					v545 = v510;
																					break 'b110;
																				}
																			}
																			v546 = v545;
																			v547 = and_r(v495, v546);
																			v549 = bsl_r(v547, add_r(v447, splat(1u32 as u32)), v447);
																			(v522, v523, v524, v525, v526) = (v503, v509, v515, v517, v549);
																			break 'b103;
																		} else {
																			(v522, v523, v524, v525, v526) = (v443, v444, v445, v446, v447);
																			break 'b103;
																		}
																	}
																	v527 = bic_r(v452, v149);
																	v528 = any(&v527);
																	if v528 {
																		v561 = bsl_r(v527, add_r(v442, splat(1u32 as u32)), v442);
																		(v441, v442, v443, v444, v445, v446, v447) = (v527, v561, v522, v523, v524, v525, v526);
																		continue 'l72;
																	} else {
																		(v433, v434, v435, v436, v437) = (v522, v523, v524, v525, v526);
																		break 'b73;
																	}
																} else {
																	(v433, v434, v435, v436, v437) = (v443, v444, v445, v446, v447);
																	break 'b73;
																}
															} else {
																(v433, v434, v435, v436, v437) = (v443, v444, v445, v446, v447);
																break 'b73;
															}
														}
													} else {
														(v433, v434, v435, v436, v437) = (v389, v390, v391, v392, v393);
														break 'b73;
													}
												}
												v438 = bic_r(v404, v149);
												v439 = any(&v438);
												if v439 {
													v565 = bsl_r(v438, add_r(v388, splat(1u32 as u32)), v388);
													(v387, v388, v389, v390, v391, v392, v393) = (v438, v565, v433, v434, v435, v436, v437);
													continue 'l50;
												} else {
													(v396, v397, v398, v399, v400) = (v433, v434, v435, v437, v436);
													break 'b63;
												}
											} else {
												(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
												break 'b63;
											}
										} else {
											(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
											break 'b63;
										}
									}
									if v151 {
										v569 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v396));
										v571 = add_r(v569, mul_r(splat(4u32 as u32), v397));
										v573 = add_r(v571, mul_r(splat(4u32 as u32), v398));
										(v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v399, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v590 = any(&v576);
												if v590 {
													v601 = clt_r(v577, splat(v163 as u32));
													v602 = and_r(v576, v601);
													v603 = any(&v602);
													if v603 {
														'b93: {
															v607 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v577));
															v610 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v607), 1);
															v611 = add_r(v607, splat(4u32 as u32));
															v614 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v611), 1);
															v615 = add_r(v607, splat(12u32 as u32));
															v618 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v615), 1);
															v620 = cne_r(v618, splat(0u32 as u32));
															v621 = and_r(v602, v620);
															v622 = any(&v621);
															if v622 {
																v626 = bsl_r(v621, add_r(v578, splat(1u32 as u32)), v578);
																v627 = (cx.fp as u64).wrapping_add(20144);
																v628 = (((v627 as u64)) as *const u32).read_unaligned();
																v629 = fla((cx.fp as u64).wrapping_add(44544), 176);
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 8], &v621, 176);
																v631 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v628 as u32), v577);
																v632 = fla((cx.fp as u64).wrapping_add(50944), 80);
																i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v631);
																v634 = fla((cx.fp as u64).wrapping_add(62976), 80);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v636 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(0u32 as u32));
																v637 = lo::<2, 4>(v636);
																v638 = (((v627 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 8], &v621, 176);
																v640 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v638 as u32), v577);
																i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v640);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v643 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(1u32 as u32));
																v644 = lo::<2, 4>(v643);
																v645 = ceq_r(v579, splat(0u32 as u32));
																v647 = orr_r(v645, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v637.0[r]), vreinterpretq_s32_u32(v580.0[r])))));
																v648 = ceq_r(v637, v580);
																v652 = orr_r(v647, and_r(v648, clt_r(v644, v581)));
																v653 = and_r(v621, v652);
																v654 = bsl_r(v653, v637, v580);
																v655 = bsl_r(v653, v644, v581);
																v656 = bsl_r(v653, v618, v579);
																(v659, v660, v661, v662, v663) = (v621, v626, v656, v654, v655);
																break 'b93;
															} else {
																(v659, v660, v661, v662, v663) = (v58, v578, v579, v580, v581);
																break 'b93;
															}
														}
														'b105: {
															v664 = bic_r(v602, v659);
															v665 = bic_r(v664, v149);
															v666 = any(&v665);
															if v666 {
																v668 = (words2(v577)[first(&v665) & 7] as u32);
																v669 = i2274673e455c146a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v665, v162, v163, v165, v668);
																(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692) = (v665, splat(0u32 as u32), v582, v583, v584, v585, v586, v587, v588, v589);
																'l104: loop {
																	v693 = any(&v683);
																	if v693 {
																		v696 = clt_r(v684, v614);
																		v697 = and_r(v683, v696);
																		v698 = any(&v697);
																		if v698 {
																			'b122: {
																				v701 = add_r(v610, v684);
																				v703 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v701));
																				v706 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v703), 1);
																				v707 = add_r(v706, splat(24u32 as u32));
																				v710 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v707), 1);
																				v711 = add_r(v706, splat(48u32 as u32));
																				v712 = add_r(v706, splat(20u32 as u32));
																				v715 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v712), 1);
																				v717 = ceq_r(v715, splat(0u32 as u32));
																				v718 = and_r(v697, v717);
																				v719 = bic_r(v697, v718);
																				v721 = ceq_r(v715, splat(2u32 as u32));
																				v722 = and_r(v719, v721);
																				v723 = bsl_r(v722, splat(3u32 as u32), splat(0u32 as u32));
																				v724 = orr_r(v718, v722);
																				v725 = bic_r(v719, v724);
																				v726 = add_r(v706, splat(16u32 as u32));
																				v729 = ld_u32(base_on(&v725, 0u64.wrapping_add((v162 as u64))), ix_on(v725, v726), 1);
																				v731 = ceq_r(v729, splat(4294967295u32 as u32));
																				v732 = bic_r(v725, v731);
																				v734 = bsl_r(v725, bsl_r(v732, splat(2u32 as u32), splat(1u32 as u32)), v723);
																				if v669 {
																					v738 = bsl_r(v697, ceq_r(v734, splat(3u32 as u32)), splat(if v669 { u32::MAX } else { 0 }));
																					v741 = v738;
																					break 'b122;
																				} else {
																					v741 = splat(if v669 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v742 = v741;
																				v743 = and_r(v697, v742);
																				v744 = bic_r(v697, v743);
																				v745 = bic_r(v744, v149);
																				v746 = any(&v745);
																				if v746 {
																					v748 = add_r(v706, splat(8u32 as u32));
																					v750 = add64(splat64(v162 as u64), cat_w(v748, R([vdupq_n_u32(0); 2])));
																					v751 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v748), 1);
																					(v765, v766, v767) = (v745, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v768 = any(&v765);
																							if v768 {
																								v800 = clt_r(v766, splat(8u32 as u32));
																								v803 = and_r(v800, ceq_r(v767, splat(4294967295u32 as u32)));
																								v804 = and_r(v765, v803);
																								v805 = any(&v804);
																								if v805 {
																									v808 = cne_r(v751, splat(0u32 as u32));
																									v809 = v808;
																									v810 = and_r(v804, v809);
																									v813 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v766)));
																									v816 = ld_u32(base_on(&v810, 0u64.wrapping_add((v162 as u64))), ix_on(v810, v813), 1);
																									v819 = and_r(v808, ceq_r(v816, v751));
																									v820 = and_r(v804, v819);
																									v821 = bsl_r(v820, v766, v767);
																									v822 = bic_r(v804, v149);
																									v823 = any(&v822);
																									if v823 {
																										v827 = bsl_r(v822, add_r(v766, splat(1u32 as u32)), v766);
																										(v765, v766, v767) = (v822, v827, v821);
																										continue 'l125;
																									} else {
																										v770 = v821;
																										break 'b133;
																									}
																								} else {
																									v770 = v767;
																									break 'b133;
																								}
																							} else {
																								v770 = v767;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v771 = add_r(v706, splat(44u32 as u32));
																							{ let i = words2(v771); stj_u32(v745, v770, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v775 = ceq_r(v770, splat(4294967295u32 as u32));
																							v776 = ceq_r(v734, splat(0u32 as u32));
																							v778 = and_r(v775, v776);
																							v779 = and_r(v745, v778);
																							v781 = bsl_r(v779, add_r(v685, splat(1u32 as u32)), v685);
																							v782 = add_r(v706, splat(28u32 as u32));
																							v784 = add64(splat64(v162 as u64), cat_w(v782, R([vdupq_n_u32(0); 2])));
																							v785 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v782), 1);
																							v787 = cgt_r(v785, v686);
																							v788 = and_r(v745, v787);
																							v789 = ld_u32(base_on(&v788, 0u64.wrapping_add((v162 as u64))), ix_on(v788, v782), 1);
																							v790 = bsl_r(v788, v789, v686);
																							v791 = (words2(v706)[first(&v745) & 7] as u32);
																							v792 = i17df702ad59833b0(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v745, v162, v791);
																							v794 = bsl_r(v745, add_r(v687, splat(v792 as u32)), v687);
																							v795 = v776;
																							v796 = and_r(v745, v795);
																							v797 = bic_r(v745, v795);
																							v798 = any(&v796);
																							if v798 {
																								v831 = bsl_r(v796, add_r(v688, splat(1u32 as u32)), v688);
																								v833 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v688));
																								{ let i = words2(v833); stj_u32(v796, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v839 = v831;
																								break 'b138;
																							} else {
																								v839 = v688;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v840 = any(&v797);
																							if v840 {
																								'b144: {
																									v843 = ceq_r(v734, splat(1u32 as u32));
																									v844 = and_r(v797, v843);
																									v845 = bic_r(v797, v843);
																									v846 = any(&v844);
																									if v846 {
																										v855 = bsl_r(v844, add_r(v689, splat(1u32 as u32)), v689);
																										v857 = add_r(v569, mul_r(splat(4u32 as u32), v689));
																										{ let i = words2(v857); stj_u32(v844, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v863 = v855;
																										break 'b144;
																									} else {
																										v863 = v689;
																										break 'b144;
																									}
																								}
																								v864 = any(&v845);
																								if v864 {
																									'b157: {
																										v866 = ceq_r(v734, splat(2u32 as u32));
																										v867 = v866;
																										v868 = and_r(v845, v867);
																										v869 = any(&v868);
																										if v869 {
																											'b162: {
																												v872 = add_r(v711, splat(4u32 as u32));
																												v875 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v868, v872), 1);
																												v876 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v868, v748), 1);
																												v877 = ceq_r(v875, v876);
																												v878 = v877;
																												v879 = bic_r(v868, v878);
																												v880 = any(&v879);
																												if v880 {
																													v889 = (words2(v875)[first(&v879) & 7] as u32);
																													v890 = (words2(v876)[first(&v879) & 7] as u32);
																													v891 = i40cd761f84bbdb01(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v879, v162, v163, v165, v889, v890);
																													v892 = bsl_r(v879, splat(if v891 { u32::MAX } else { 0 }), v877);
																													v895 = v892;
																													break 'b162;
																												} else {
																													v895 = v877;
																													break 'b162;
																												}
																											}
																											v896 = bsl_r(v868, v895, v866);
																											v883 = v896;
																											break 'b157;
																										} else {
																											v883 = v866;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v884 = v883;
																										v885 = and_r(v845, v884);
																										v886 = bic_r(v845, v884);
																										v887 = any(&v885);
																										if v887 {
																											v899 = bsl_r(v885, add_r(v690, splat(1u32 as u32)), v690);
																											v901 = add_r(v571, mul_r(splat(4u32 as u32), v690));
																											{ let i = words2(v901); stj_u32(v885, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v907 = v899;
																											break 'b165;
																										} else {
																											v907 = v690;
																											break 'b165;
																										}
																									}
																									v908 = any(&v886);
																									if v908 {
																										'b170: {
																											v910 = and_r(v886, v867);
																											v911 = bic_r(v886, v867);
																											v912 = any(&v910);
																											if v912 {
																												v916 = bsl_r(v910, add_r(v691, splat(1u32 as u32)), v691);
																												v918 = add_r(v571, mul_r(splat(4u32 as u32), v691));
																												{ let i = words2(v918); stj_u32(v910, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v924 = v916;
																												break 'b170;
																											} else {
																												v924 = v691;
																												break 'b170;
																											}
																										}
																										v925 = any(&v911);
																										if v925 {
																											v928 = bsl_r(v911, add_r(v692, splat(1u32 as u32)), v692);
																											v930 = add_r(v573, mul_r(splat(4u32 as u32), v692));
																											{ let i = words2(v930); stj_u32(v911, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v849, v850, v851, v852) = (v863, v907, v924, v928);
																											break 'b143;
																										} else {
																											(v849, v850, v851, v852) = (v863, v907, v924, v692);
																											break 'b143;
																										}
																									} else {
																										(v849, v850, v851, v852) = (v863, v907, v691, v692);
																										break 'b143;
																									}
																								} else {
																									(v849, v850, v851, v852) = (v863, v690, v691, v692);
																									break 'b143;
																								}
																							} else {
																								(v849, v850, v851, v852) = (v689, v690, v691, v692);
																								break 'b143;
																							}
																						}
																						(v936, v937, v938) = (v745, splat(0u32 as u32), v711);
																						'l145: loop {
																							'b154: {
																								v939 = any(&v936);
																								if v939 {
																									v944 = clt_r(v937, v710);
																									v945 = and_r(v936, v944);
																									v946 = any(&v945);
																									if v946 {
																										v949 = add_r(v938, splat(8u32 as u32));
																										v952 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v945, v949), 1);
																										v957 = bsl_r(v945, add_r(v938, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v952)))), v938);
																										v958 = bic_r(v945, v149);
																										v959 = any(&v958);
																										if v959 {
																											v963 = bsl_r(v958, add_r(v937, splat(1u32 as u32)), v937);
																											(v936, v937, v938) = (v958, v963, v957);
																											continue 'l145;
																										} else {
																											v941 = v957;
																											break 'b154;
																										}
																									} else {
																										v941 = v938;
																										break 'b154;
																									}
																								} else {
																									v941 = v938;
																									break 'b154;
																								}
																							}
																							if v669 {
																								v966 = add_r(v941, splat(12u32 as u32));
																								v968 = add64(splat64(v162 as u64), cat_w(v966, R([vdupq_n_u32(0); 2])));
																								v969 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v966), 1);
																								{ let i = words2(v966); stj_u32(v745, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v781, v790, v794, v839, v849, v850, v851, v852);
																								break 'b126;
																							} else {
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v781, v790, v794, v839, v849, v850, v851, v852);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v754, v755, v756, v757, v758, v759, v760, v761) = (v685, v686, v687, v688, v689, v690, v691, v692);
																					break 'b126;
																				}
																			}
																			v762 = bic_r(v697, v149);
																			v763 = any(&v762);
																			if v763 {
																				v975 = bsl_r(v762, add_r(v684, splat(1u32 as u32)), v684);
																				(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692) = (v762, v975, v754, v755, v756, v757, v758, v759, v760, v761);
																				continue 'l104;
																			} else {
																				(v672, v673, v674, v675, v676, v677, v678, v679) = (v754, v755, v756, v757, v758, v759, v760, v761);
																				break 'b105;
																			}
																		} else {
																			(v672, v673, v674, v675, v676, v677, v678, v679) = (v685, v686, v687, v688, v689, v690, v691, v692);
																			break 'b105;
																		}
																	} else {
																		(v672, v673, v674, v675, v676, v677, v678, v679) = (v685, v686, v687, v688, v689, v690, v691, v692);
																		break 'b105;
																	}
																}
															} else {
																(v672, v673, v674, v675, v676, v677, v678, v679) = (v582, v583, v584, v585, v586, v587, v588, v589);
																break 'b105;
															}
														}
														v680 = bic_r(v602, v149);
														v681 = any(&v680);
														if v681 {
															v979 = bsl_r(v680, add_r(v577, splat(1u32 as u32)), v577);
															(v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v680, v979, v660, v661, v662, v663, v672, v673, v674, v675, v676, v677, v678, v679);
															continue 'l74;
														} else {
															(v592, v593, v594, v595, v596, v597, v598) = (v660, v673, v672, v674, v661, v662, v663);
															break 'b85;
														}
													} else {
														(v592, v593, v594, v595, v596, v597, v598) = (v578, v583, v582, v584, v579, v580, v581);
														break 'b85;
													}
												} else {
													(v592, v593, v594, v595, v596, v597, v598) = (v578, v583, v582, v584, v579, v580, v581);
													break 'b85;
												}
											}
											if v151 {
												'b100: {
													v982 = v162.wrapping_add(476u64);
													v983 = i789a262a63eda0a1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v162, v163);
													(((v982 as u64)) as *mut u32).write_unaligned(v983);
													(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v150)] as u32));
													(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v593)[last(&v150)] as u32));
													(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v150)] as u32));
													(((v166 as u64)) as *mut u32).write_unaligned(v167);
													(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v150)] as u32));
													(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v569)[last(&v150)] as u32));
													(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v398)[last(&v150)] as u32));
													(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v150)] as u32));
													(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v150)] as u32));
													(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v150)] as u32));
													(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v594)[last(&v150)] as u32));
													(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v399)[last(&v150)] as u32));
													(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v595)[last(&v150)] as u32));
													v1011 = cne_r(v596, splat(0u32 as u32));
													v1012 = and_r(v150, v1011);
													v1013 = any(&v1012);
													if v1013 {
														(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v1012)] as u32));
														(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v597)[last(&v1012)] as i32));
														(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v598)[last(&v1012)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1024 = v112.wrapping_add(412u64);
												v1026 = (((v162.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1024 as u64)) as *mut u32).write_unaligned(v1026.wrapping_sub(320u32));
												v1030 = cne_r(v592, splat(0u32 as u32));
												v1031 = and_r(v150, v1030);
												v1032 = any(&v1031);
												if v1032 {
													v1034 = v112.wrapping_add(360u64);
													(((v1034 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v596))[last(&v1031)] as u32));
													return ;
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

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn i3d07c061c767bcd0(cx: Cx) {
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
	i09ca6943ddf16a58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i3d4217c1ccc96c88(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i86bb9526f500751c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i1597ec7d6b356d1a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `ord_of`, called.
pub(super) unsafe fn i3d72772757c8c659(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v55: bool;
	let mut v117: u32;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v85: R<4>;
	let mut v87: u64;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v114: R<4>;
	v2 = k;
	v19 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
	id913bd590f64a2f4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
	cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v32 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v33 = (cx.fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b6: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			v44 = splat(if ((v37 < v42)) { u32::MAX } else { 0 });
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v44);
			v47 = (((base_on(&v45, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v2, splat((if any(&v46) { 0u32 } else { ((((v47.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v55 = any(&v2);
			if v55 {
				v117 = v37.wrapping_add(1u32);
				if v55 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v57 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v58 = (cx.fp as u64).wrapping_add(6156);
		v59 = (((v58 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(v59 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v61 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v62 = (((v58 as u64)) as *const u32).read_unaligned();
		v63 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v65 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v67 = add64(v63, splat64(80u64 as u64));
		v68 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v69 = i2241c0171d7b29a9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v62 as u32), v68, v67);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(cne_r(v69, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v73 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v74 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v75 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v76 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, sub_r(v74, v76), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v80, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v85 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v87 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v87 as u32))) as u32), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v92 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v92, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v95 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v96 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v97 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v99 = add_r(mul_r(splat(4u32 as u32), v97), splat(7u32 as u32));
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v96, and_r(v99, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v104 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v105 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v106 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v105, mul_r(splat(8u32 as u32), v106)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v111 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v111, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v114 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn i3d8917cfaee6224f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `ch_term`, called.
pub(super) unsafe fn i3da91c926eeadd0e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v39: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		(((a3 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		if ((v20 == 4294967295u32)) {
			v39 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = fla((cx.fp as u64).wrapping_add(15104), 368);
			v32 = fla((cx.fp as u64).wrapping_add(26880), 368);
			i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v1, a0, v20, 0u32, a1, 1u32, a2);
			v34 = fla((cx.fp as u64).wrapping_add(70144), 368);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v1, 368);
			v37 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v1, v31);
			v39 = v37;
			break 'b3;
		}
	}
	'b6: {
		v41 = cne_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v1, v41);
		v43 = any(&v42);
		if v43 {
			v45 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v42, a0, v20, v39);
			v46 = fla((cx.fp as u64).wrapping_add(15104), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v42, a0, v45);
			v48 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v42, 80);
			v50 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v42, v46, v39, splat(2u32 as u32));
			(((a3 as u64)) as *mut i64).write_unaligned((l64(v50)[last(&v42)] as i64));
			(v54, v55) = (v42, 1u32);
			break 'b6;
		} else {
			(v54, v55) = (v7, v12);
			break 'b6;
		}
	}
	'b11: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b12: {
				if ((v22 == 4294967295u32)) {
					v66 = splat(4294967295u32 as u32);
					break 'b12;
				} else {
					if v57 {
						v72 = fla((cx.fp as u64).wrapping_add(15104), 368);
						v73 = fla((cx.fp as u64).wrapping_add(26880), 368);
						i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v56, a0, v22, 0u32, a1, 1u32, a2);
						v75 = fla((cx.fp as u64).wrapping_add(70144), 368);
						cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v56, 368);
						cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v56, 368);
						v78 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v56, v72);
						v66 = v78;
						break 'b12;
					} else {
						v66 = splat(v12 as u32);
						break 'b12;
					}
				}
			}
			'b17: {
				v68 = cne_r(v66, splat(4294967295u32 as u32));
				v69 = and_r(v56, v68);
				v70 = any(&v69);
				if v70 {
					v81 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v69, a0, v22, v66);
					v82 = fla((cx.fp as u64).wrapping_add(15104), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v69, a0, v81);
					v84 = fla((cx.fp as u64).wrapping_add(27136), 80);
					cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v69, 80);
					v86 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v69, v82, v66, splat(2u32 as u32));
					(((a3 as u64)) as *mut i64).write_unaligned((l64(v86)[last(&v69)] as i64));
					v88 = bsl_r(v69, splat(4u32 as u32), splat(v55 as u32));
					v89 = orr_r(v54, v69);
					(v92, v93) = (v89, v88);
					break 'b17;
				} else {
					(v92, v93) = (v54, splat(v55 as u32));
					break 'b17;
				}
			}
			v94 = bic_r(v56, v92);
			v95 = any(&v94);
			if v95 {
				'b22: {
					if ((v24 == 4294967295u32)) {
						v102 = splat(4294967295u32 as u32);
						break 'b22;
					} else {
						if v95 {
							v108 = fla((cx.fp as u64).wrapping_add(15104), 368);
							v109 = fla((cx.fp as u64).wrapping_add(26880), 368);
							i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v94, a0, v24, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(70144), 368);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v94, 368);
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v94, 368);
							v114 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v94, v108);
							v102 = v114;
							break 'b22;
						} else {
							v102 = splat(v12 as u32);
							break 'b22;
						}
					}
				}
				'b27: {
					v104 = cne_r(v102, splat(4294967295u32 as u32));
					v105 = and_r(v94, v104);
					v106 = any(&v105);
					if v106 {
						v117 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v105, a0, v24, v102);
						v118 = fla((cx.fp as u64).wrapping_add(15104), 80);
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v105, a0, v117);
						v120 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v105, 80);
						v122 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v105, v118, v102, splat(2u32 as u32));
						(((a3 as u64)) as *mut i64).write_unaligned((l64(v122)[last(&v105)] as i64));
						v124 = bsl_r(v105, splat(5u32 as u32), v93);
						v125 = orr_r(v92, v105);
						(v128, v129) = (v125, v124);
						break 'b27;
					} else {
						(v128, v129) = (v92, v93);
						break 'b27;
					}
				}
				v130 = bic_r(v94, v128);
				v131 = any(&v130);
				if v131 {
					'b32: {
						if ((v26 == 4294967295u32)) {
							v138 = splat(4294967295u32 as u32);
							break 'b32;
						} else {
							if v131 {
								v147 = fla((cx.fp as u64).wrapping_add(15104), 368);
								v148 = fla((cx.fp as u64).wrapping_add(26880), 368);
								i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v130, a0, v26, 0u32, a1, 1u32, a2);
								v150 = fla((cx.fp as u64).wrapping_add(70144), 368);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v130, 368);
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v130, 368);
								v153 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v130, v147);
								v138 = v153;
								break 'b32;
							} else {
								v138 = splat(v12 as u32);
								break 'b32;
							}
						}
					}
					v140 = cne_r(v138, splat(4294967295u32 as u32));
					v141 = and_r(v130, v140);
					v142 = bsl_r(v141, splat(6u32 as u32), v129);
					v143 = orr_r(v128, v141);
					v144 = bic_r(v130, v143);
					v145 = bsl_r(v144, splat(0u32 as u32), v142);
					v62 = v145;
					break 'b11;
				} else {
					v62 = v129;
					break 'b11;
				}
			} else {
				v62 = v93;
				break 'b11;
			}
		} else {
			v62 = splat(v55 as u32);
			break 'b11;
		}
	}
	return v62;
}

/// `clif_bloom_mask`, called.
#[inline]
pub(super) unsafe fn i3dbb92d196fbef5a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

/// `wv_parent`, called.
pub(super) unsafe fn i3de1869b9da57bc0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v22: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(40u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i3446394ac60eb88b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = i36a400371403400a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `wv_of_stratum`, called.
pub(super) unsafe fn i3df1593e670bf6fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `text_unicode`, called.
pub(super) unsafe fn i3e127bd947cb1134(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i6e96f1afed9fd11e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i591781f7821d973c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i6e96f1afed9fd11e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i591781f7821d973c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `consolidate_encsum`'s chunk of every lane.
pub(super) unsafe fn i3e2120a28f1017e7(cx: Cx) {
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
	idea327a1e164a40c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn i3e2de4898d916b50(cx: Cx) {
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
	id12e613059552d48(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_port`, called.
pub(super) unsafe fn i3e5145232f5ae181(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v21: R<2>;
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
		v15 = ic7264beaaaffbc82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i96547ff8d674253c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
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

/// `wave_head_clear_items_inner`, called.
pub(super) unsafe fn i3e58b573cbf50a07(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i2ce0278233f26fd5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `kill_place_pass`, called.
pub(super) unsafe fn i3e95205ee71f6670(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i6794e7a4aa439bf2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `sk_group_add_own`, called.
pub(super) unsafe fn i3ea198c47e9a2b16(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: u32;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v85: u64;
	let mut v86: i64;
	let mut v87: R<4>;
	let mut v88: i64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v83: R<2>;
	let mut v113: u32;
	let mut v103: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v175: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v192: R<2>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u64;
	let mut v183: R<4>;
	let mut v188: R<2>;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = (l64(a1)[first(&v7) & 7] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v7, v26);
	v28 = any(&v27);
	if v28 {
		v30 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
		(v34, v35) = (v7, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v39 = clt_r(v35, v30);
				v40 = and_r(v34, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v44 = add_r(v35, a3);
						v46 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v47 = (v46 as u32);
						v49 = clt_r(v44, v30);
						v50 = and_r(v40, v49);
						v51 = bic_r(v40, v49);
						v52 = any(&v50);
						if v52 {
							v55 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a1, v44, splat(a2 as u32));
							v58 = v55;
							break 'b10;
						} else {
							v58 = splat64(v16 as u64);
							break 'b10;
						}
					}
					'b13: {
						v59 = bsl_w(v51, splat64((0i64 as i64) as u64), v58);
						v60 = (v47 == 3u32);
						if v60 {
							v65 = splat(if v60 { u32::MAX } else { 0 });
							break 'b13;
						} else {
							'b20: {
								v63 = (v47 == 1u32);
								if v63 {
									'b22: {
										v76 = cge_r(v44, v30);
										v77 = v76;
										v78 = bic_r(v40, v77);
										v79 = any(&v78);
										if v79 {
											v85 = a0.wrapping_add(24u64);
											v86 = (((v85 as u64)) as *const i64).read_unaligned();
											v87 = sub64(v59, splat64(v86 as u64));
											v88 = (((v85 as u64)) as *const i64).read_unaligned();
											v89 = ge64s(v59, splat64(v88 as u64));
											v91 = and_r(v89, ge64s(v87, splat64((0i64 as i64) as u64)));
											v94 = and_r(v91, lt64s(v87, splat64((4096i64 as i64) as u64)));
											v95 = bic_r(v78, v94);
											v99 = bsl_r(v78, cne_r(bsl_r(v95, splat(4294967295u32 as u32), (lo::<2, 4>(v87))), splat(4294967295u32 as u32)), v76);
											v102 = v99;
											break 'b22;
										} else {
											v102 = v76;
											break 'b22;
										}
									}
									v103 = bsl_r(v40, v102, splat(if v63 { u32::MAX } else { 0 }));
									v82 = v103;
									break 'b20;
								} else {
									v82 = splat(if v63 { u32::MAX } else { 0 });
									break 'b20;
								}
							}
							v83 = bsl_r(v40, v82, splat(if v60 { u32::MAX } else { 0 }));
							v65 = v83;
							break 'b13;
						}
					}
					'b21: {
						v66 = v65;
						v67 = bic_r(v40, v66);
						v69 = iffbd69af9b2354e1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						v70 = (a5 as i64);
						v72 = ceq_r(a3, splat(0u32 as u32));
						v73 = and_r(v40, v72);
						v74 = any(&v73);
						if v74 {
							((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v69);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b31: {
						v113 = ((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
						if ((v113 != 0u32)) {
							'b29: {
								if v52 {
									v121 = if345c9e908fe28dd(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a0, v59);
									v124 = v121;
									break 'b29;
								} else {
									v124 = splat64(v21 as u64);
									break 'b29;
								}
							}
							v125 = bsl_w(v51, splat64(0u64 as u64), v124);
							v128 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<2, 4>(and_r(v125, splat64(65535u64 as u64)))), a3, a4, a5);
							v131 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<2, 4>(shr64(v125, (16u64 as u32) % 64))), a3, a4, a5);
							v133 = eq64(v125, splat64(1u64 as u64));
							v134 = bic_r(v40, v133);
							v136 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
							if v74 {
								v138 = sub_r(v30, v35);
								v140 = clt_r(v138, splat(a4 as u32));
								v141 = bic_r(v73, v140);
								v143 = cat_w(bsl_r(v141, splat(a4 as u32), v138), R([vdupq_n_u32(0); 2]));
								v144 = (((a0 as u64)) as *const u64).read_unaligned();
								(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v144 as u64), v143))[last(&v73)] as u64));
								if ((v47 == 1u32)) {
									v150 = a0.wrapping_add(40u64);
									v151 = (v128 as u64);
									v154 = v151.wrapping_add((((v131 as u64)).wrapping_shl(16u64 as u32)));
									v155 = (((v150 as u64)) as *const u64).read_unaligned();
									(((v150 as u64)) as *mut u64).write_unaligned(v155.wrapping_add(v154));
									v158 = a0.wrapping_add(32u64);
									v159 = (v136 as u64);
									v160 = (((v158 as u64)) as *const u64).read_unaligned();
									(((v158 as u64)) as *mut u64).write_unaligned(v160.wrapping_add(v159));
									break 'b31;
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						} else {
							if v74 {
								v167 = clt_r(sub_r(v30, v35), splat(a4 as u32));
								v168 = bic_r(v73, v167);
								v170 = bsl_r(v168, add_r(v35, splat(a4 as u32)), v30);
								(v173, v174) = (v73, v35);
								'l30: loop {
									v175 = any(&v173);
									if v175 {
										v178 = clt_r(v174, v170);
										v179 = and_r(v173, v178);
										v180 = any(&v179);
										if v180 {
											v183 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a1, v174, splat(a2 as u32));
											ia921a5f102469ec1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a0, v183, 1u64);
											if v180 {
												v188 = bsl_r(v179, add_r(v174, splat(1u32 as u32)), v174);
												(v173, v174) = (v179, v188);
												continue 'l30;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						}
					}
					if v41 {
						v192 = bsl_r(v40, add_r(v35, splat(a4 as u32)), v35);
						(v34, v35) = (v40, v192);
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
		i05cb364569250acf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, v24, a2, a3, a4, a5);
		return ;
	}
}

/// `merge_stats_items_n`, called.
pub(super) unsafe fn i3ecf240295065e72(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, false);
		v11 = fla((cx.fp as u64).wrapping_add(55296), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(55296), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(38400), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v25);
		v27 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(35328)) as *const u8, iota(0), 64);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
		v33 = cne_r(v31, splat(0u32 as u32));
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = fla((cx.fp as u64).wrapping_add(25600), 288);
			i010f277199b5ed14(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v34, v8, splat64(v26 as u64));
			v39 = fla((cx.fp as u64).wrapping_add(60416), 288);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(60416), &v34, 288);
			v41 = fla((cx.fp as u64).wrapping_add(35328), 288);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(25600), &v34, 288);
			v43 = fla((cx.fp as u64).wrapping_add(35340), 288);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(35340)) as *const u8, iota(0), 288);
			v45 = fla((cx.fp as u64).wrapping_add(35352), 288);
			v46 = ld_u32(((cx.fp as u64).wrapping_add(35352)) as *const u8, iota(0), 288);
			v47 = mul_r(v44, v46);
			v48 = fla((cx.fp as u64).wrapping_add(35344), 288);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(35344)) as *const u8, iota(0), 288);
			v50 = fla((cx.fp as u64).wrapping_add(35356), 288);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(35356)) as *const u8, iota(0), 288);
			v53 = add_r(v47, mul_r(v49, v51));
			v54 = fla((cx.fp as u64).wrapping_add(35348), 288);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(35348)) as *const u8, iota(0), 288);
			v56 = fla((cx.fp as u64).wrapping_add(35360), 288);
			v57 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 288);
			v60 = bsl_r(v34, add_r(v53, mul_r(v55, v57)), splat(0u32 as u32));
			v63 = v60;
			break 'b3;
		} else {
			v63 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v63;
}

