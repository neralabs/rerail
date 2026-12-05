//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic908e49d626bcd98(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v93);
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
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				core::ptr::copy((v155 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				v161 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v161);
				v163 = i4c41a4eec04cb154(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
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
									v181 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v171));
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
												v228 = id573549d9d5a9226(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v212, v162, v227);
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
										v250 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v240));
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
											v275 = i324dc25007476bbf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v162, v163, v165, v274, v274);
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
											v307 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v297));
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
												v327 = iefedf3b7c587c44f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v322, v162, v163, v165, v326);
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
												v362 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v352));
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
													v409 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v388));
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
														v430 = i57076b9fcf6f7e3c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v425, v162, v163, v165, v429);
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
																							v553 = i324dc25007476bbf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v541, v162, v163, v165, v551, v552);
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
															v607 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v577));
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
																v631 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v628 as u32), v577);
																v632 = fla((cx.fp as u64).wrapping_add(50944), 80);
																idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v631);
																v634 = fla((cx.fp as u64).wrapping_add(62976), 80);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v636 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(0u32 as u32));
																v637 = lo::<2, 4>(v636);
																v638 = (((v627 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 8], &v621, 176);
																v640 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v638 as u32), v577);
																idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v640);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v643 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(1u32 as u32));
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
																v669 = i57076b9fcf6f7e3c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v665, v162, v163, v165, v668);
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
																							v792 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v745, v162, v791);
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
																													v891 = i324dc25007476bbf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v879, v162, v163, v165, v889, v890);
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
													v983 = i21e41cc9a6a8fc81(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v162, v163);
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

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic90efb4d00e98aff(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i880348a011224d15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic9950956e9468a2f(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i1807b69915a8c63f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic9d969dc2f59c1fa(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v74: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v94: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v106: bool;
	let mut v102: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v231: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v233: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v139: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v256: R<2>;
	let mut v328: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v262: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v383: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v385: u32;
	let mut v390: R<2>;
	let mut v392: u64;
	let mut v393: R<2>;
	let mut v340: bool;
	let mut v336: R<2>;
	let mut v377: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v406: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v301: R<2>;
	let mut v373: R<2>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 2]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(a7, v71);
																					v127 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(a7, v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words2(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, (-1i64 as i32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							{ let i = words2(v162); stj_u32(v50, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(a7, v238);
																					v289 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(a7, v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, (-1i64 as i32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i069a5191d1910473(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(a7, v310);
																					v361 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v342 = bic_r(v321, v198);
																		v343 = add_r(a7, v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, (-1i64 as i32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(a7, v233);
														v387 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(a7, v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words2(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic9ef24c4bf52cfcb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, splat(a2 as u32));
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, splat(a1 as u32));
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, splat(0u32 as u32));
			v29 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, splat(a1 as u32));
			v31 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), splat(a1 as u32));
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), splat(a1 as u32));
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `po_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica0108308ccdf627(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v65: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1) & 7] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1) & 7] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			sta_u32(a3, v1, splat(4294967295u32 as u32));
			sta_u32(a4, v1, splat(4294967295u32 as u32));
			v40 = lda_u64(a1, v1);
			v41 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			v42 = id363396362432541(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v40, v37, v41);
			v44 = cne_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v45);
			v47 = any(&v46);
			if v47 {
				v53 = lo::<2, 4>(v37);
				v54 = add64(a1, splat64(8u64 as u64));
				v55 = lda_u64(v54, v46);
				v57 = lda_u32(add64(v55, splat64(320u64 as u64)), v46);
				(v60, v61, v62) = (v46, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								v81 = cne_r(v53, splat(0u32 as u32));
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = lda_u64(v54, v83);
								v91 = lda_u32(add64(v84, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v61), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83);
								v94 = and_r(v81, ceq_r(v91, v53));
								v95 = and_r(v77, v94);
								v96 = bsl_r(v95, v61, v62);
								v97 = bic_r(v77, v45);
								v98 = any(&v97);
								if v98 {
									v102 = bsl_r(v97, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v97, v102, v96);
									continue 'l6;
								} else {
									v65 = v96;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v46, v67);
					v69 = orr_r(v45, v68);
					v70 = bic_r(v46, v69);
					v71 = any(&v70);
					if v71 {
						v105 = lda_u64(v54, v70);
						v106 = mul_r(splat(8u32 as u32), v65);
						v112 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a4, v70, v112);
						v114 = lda_u64(v54, v70);
						v120 = lda_u32(add64(v114, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a3, v70, v120);
						v122 = bsl_r(v70, v65, splat(4294967295u32 as u32));
						v51 = v122;
						break 'b5;
					} else {
						v51 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v51 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v49 = i789840be618365a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, v30);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica0dad9f846120e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_held_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica42df77ac243432(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((cx.fp as u64).wrapping_add(6656), 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((cx.fp as u64).wrapping_add(18432), 368);
			i5e209f9c5f21f654(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, a0, a4, a1, v27, a3);
			v30 = fla((cx.fp as u64).wrapping_add(61440), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v15, 368);
			cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v15, 368);
			v33 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, v18);
			v34 = bsl_r(v15, v33, splat(4294967295u32 as u32));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v37;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica442045dba5cf5e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(v11, v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v30 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v11))));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v11.0[r], vdupq_n_u32(31))))))), v12);
					if v24 {
						v47 = bsl_r(v23, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v23, v47, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica80adb50d45a108(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i3627d3b4e659029c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaaa79d7efd037b0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `xctx`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icad2e044c0427f41(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}

