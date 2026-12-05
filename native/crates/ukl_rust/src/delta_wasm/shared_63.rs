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
pub(super) unsafe fn id49b10cd06f48eb2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
											v275 = ibdfad9ffa371dc18(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v162, v163, v165, v274, v274);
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
												v327 = i659befe5549c28c9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v322, v162, v163, v165, v326);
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
														v430 = i00b2bf0332e2d612(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v425, v162, v163, v165, v429);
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
																							v553 = ibdfad9ffa371dc18(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v541, v162, v163, v165, v551, v552);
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
																v669 = i00b2bf0332e2d612(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v665, v162, v163, v165, v668);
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
																													v891 = ibdfad9ffa371dc18(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v879, v162, v163, v165, v889, v890);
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
													v983 = ib6fb89a4c5f9d011(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v162, v163);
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

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4a042f6e1d1be64(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words2(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		{ let i = words2(v29); stj_u32(v0, (lo::<2, 4>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4b03a9fb19dad12(cx: Cx) {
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
	i633300b7fe97e6d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4b354d58bee428b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i3066c8d1c17e1c2f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ic_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4c560c1ec0cf16e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: i64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i12cf81d14c106e05(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = splat64(v77 as u64);
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i99d209a813d44fce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, splat(a1 as u32));
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i12cf81d14c106e05(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = i12cf81d14c106e05(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = (a1 as u64);
									v157 = (v32 as u64);
									v158 = v156.wrapping_mul(v157);
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = (v158.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v158 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v155.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v155.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = (a1 as u64);
						v165 = (v163 as i64);
						v168 = v164.wrapping_mul(((((v165 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v165.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v160 as i64)));
						v42 = splat64(v182 as u64);
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = iaba1806b1c341d09(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b50;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b50;
									}
								}
							}
							'b58: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = i12cf81d14c106e05(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b58;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b58;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b58;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = splat64(v338 as u64);
							break 'b3;
						} else {
							'b40: {
								v231 = i12cf81d14c106e05(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = iaba1806b1c341d09(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = splat64(v404 as u64);
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4cc1328b7639a07(cx: Cx) {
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
	ifb17586b0dae1db0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ok`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id4f5aa31dba314d0(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(768), 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words2(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla((cx.fp as u64).wrapping_add(1024), 4);
						v35 = ia425a34a6e6db00d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = i83e54ed701f62aab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `wv_px_code`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id507bba03b538481(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i69872c0f93e5e3bb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = ia0ef1a1af3d1ba24(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `wv_map_holds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id50a585ffe6e82f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v91: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v138: bool;
	let mut v120: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a5)[first(&v2) & 7] as u64);
		v40 = eq64(a5, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b7: {
				v46 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
				v49 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v50 = and_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a2, splat64(8u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = mul_r(splat(8u32 as u32), v46);
					v65 = lda_u32(add64(v58, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v72 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v65), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v73 = lda_u64(v57, v50);
					v79 = lda_u32(add64(v73, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					(v87, v88, v89, v90) = (v50, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v10);
					'l6: loop {
						'b14: {
							v91 = any(&v87);
							if v91 {
								v100 = clt_r(v88, a6);
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v105 = id1631a9945359bcd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v101, a0, a1, v65, v72, v79, v88);
									v109 = lda_u64(add64(a5, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v101);
									v111 = ne64(v105, v109);
									v112 = and_r(v101, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v89);
									v114 = orr_r(v90, v112);
									v115 = bic_r(v101, v114);
									v116 = any(&v115);
									if v116 {
										v120 = bsl_r(v115, add_r(v88, splat(1u32 as u32)), v88);
										(v87, v88, v89, v90) = (v115, v120, v113, v114);
										continue 'l6;
									} else {
										(v93, v94) = (v114, v113);
										break 'b14;
									}
								} else {
									(v93, v94) = (v90, v89);
									break 'b14;
								}
							} else {
								(v93, v94) = (v90, v89);
								break 'b14;
							}
						}
						v95 = bic_r(v50, v93);
						v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v94);
						v97 = orr_r(v93, v95);
						(v82, v83) = (v97, v96);
						break 'b7;
					}
				} else {
					(v82, v83) = (v10, splat(if v21 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v84 = bic_r(v2, v82);
			v85 = any(&v84);
			if v85 {
				v123 = lda_u64(a2, v84);
				v125 = lda_u32(add64(a2, splat64(32u64 as u64)), v84);
				v130 = lda_u32(add64(v123, mul64(cat_w(add_r(v125, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v131 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, v130);
				(v134, v135, v136, v137) = (v84, splat(0u32 as u32), v83, v82);
				'l15: loop {
					'b22: {
						v138 = any(&v134);
						if v138 {
							v146 = clt_r(v135, a6);
							v147 = and_r(v134, v146);
							v148 = any(&v147);
							if v148 {
								v151 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v147, v131, v46, v135);
								v155 = lda_u64(add64(a5, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v147);
								v157 = ne64(v151, v155);
								v158 = and_r(v147, v157);
								v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v136);
								v160 = orr_r(v137, v158);
								v161 = bic_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									v166 = bsl_r(v161, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135, v136, v137) = (v161, v166, v159, v160);
									continue 'l15;
								} else {
									(v140, v141) = (v160, v159);
									break 'b22;
								}
							} else {
								(v140, v141) = (v137, v136);
								break 'b22;
							}
						} else {
							(v140, v141) = (v137, v136);
							break 'b22;
						}
					}
					v142 = bic_r(v84, v140);
					v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v141);
					v55 = v143;
					break 'b5;
				}
			} else {
				v55 = v83;
				break 'b5;
			}
		} else {
			v53 = iee82bcaf92a3efee(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, v38, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id5365e1a4c6299fc(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `phase_seal`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id5508f2ab8bde2e4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v21: u32;
	let mut v25: u64;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<4>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v72: u64;
	let mut v74: u64;
	let mut v80: u32;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v115: u64;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v124: u64;
	let mut v127: u64;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v145: u64;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	'b5: {
		v15 = k;
		v21 = 0u32;
		v25 = 0u64;
		v29 = lda_u64(a1, v15);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v15);
		v33 = ceq_r(v31, splat(0u32 as u32));
		v34 = and_r(v15, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = fla((cx.fp as u64).wrapping_add(10240), 248);
				v38 = (l64(a0)[first(&v34) & 7] as u64);
				v40 = eq64(a0, splat64(v38 as u64));
				v41 = bic_r(v34, v40);
				v42 = any(&v41);
				if v42 {
					i28847b04e41c5ab6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, splat64(a2 as u64));
					v50 = fla((cx.fp as u64).wrapping_add(36352), 248);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(36352), &v34, 248);
					break 'b6;
				} else {
					i518a86484e136029(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v38, a2);
					v54 = (cx.fp as u64).wrapping_add(36352);
					cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 248), [(v54 as u64); 8], &v34, 248);
					break 'b6;
				}
			}
			'b13: {
				v57 = ie56d354f114c5acc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v37);
				v58 = bsl_r(v34, v57, splat(0u32 as u32));
				v60 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v66 = (((a2.wrapping_add(((((((v60 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				v67 = bsl_r(v34, splat(v66 as u32), splat(0u32 as u32));
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v58)[last(&v34)] as u32));
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v34)] as u32));
				v72 = a2.wrapping_add(368u64);
				v74 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v80 = (((a2.wrapping_add(((((((v74 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v72 as u64)) as *mut u32).write_unaligned(v80);
				v82 = a2.wrapping_add(376u64);
				v83 = lda_u64(a1, v34);
				v85 = lda_u64(add64(v83, splat64(40u64 as u64)), v34);
				(((v82 as u64)) as *mut u64).write_unaligned((l64(v85)[last(&v34)] as u64));
				v87 = a2.wrapping_add(384u64);
				v88 = lda_u64(a1, v34);
				v90 = lda_u64(add64(v88, splat64(40u64 as u64)), v34);
				v91 = add64(a0, splat64(208u64 as u64));
				v92 = lda_u32(v91, v34);
				v94 = cne_r(v92, splat(4294967295u32 as u32));
				v95 = and_r(v34, v94);
				v96 = bic_r(v34, v94);
				v97 = any(&v95);
				if v97 {
					v99 = lda_u32(v91, v95);
					v100 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v95, a0, v99);
					v102 = lda_u64(add64(v100, splat64(384u64 as u64)), v95);
					v105 = v102;
					break 'b13;
				} else {
					v105 = splat64(v25 as u64);
					break 'b13;
				}
			}
			(((v87 as u64)) as *mut u64).write_unaligned((l64(add64(v90, bsl_w(v96, splat64(0u64 as u64), v105)))[last(&v34)] as u64));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v45, v46) = (v58, v67);
			break 'b5;
		} else {
			(v45, v46) = (splat(0u32 as u32), splat(0u32 as u32));
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b14: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v115 = a3.wrapping_add(328u64);
			(((v115 as u64)) as *mut u64).write_unaligned((l64(cat_w(v31, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v118 = a3.wrapping_add(336u64);
			v119 = lda_u64(a1, v15);
			v121 = lda_u32(add64(v119, splat64(0u64 as u64)), v15);
			(((v118 as u64)) as *mut u64).write_unaligned((l64(cat_w(v121, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v124 = a3.wrapping_add(344u64);
			(((v124 as u64)) as *mut u64).write_unaligned((l64(cat_w(v45, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v127 = a3.wrapping_add(352u64);
			(((v127 as u64)) as *mut u64).write_unaligned((l64(cat_w(v46, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v130 = a3.wrapping_add(360u64);
			v131 = bic_r(v15, v33);
			if v35 {
				v134 = lda_u32(add64(a0, splat64(208u64 as u64)), v34);
				v135 = add_r(v45, v46);
				v136 = (words2(v134)[first(&v34) & 7] as u32);
				v137 = (words2(v135)[first(&v34) & 7] as u32);
				v138 = i0b2577c1481f16af(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v136, v137);
				v141 = v138;
				break 'b14;
			} else {
				v141 = splat(v21 as u32);
				break 'b14;
			}
		}
		(((v130 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v131, splat(0u32 as u32), v141), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
		v145 = a3.wrapping_add(368u64);
		v147 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
		v149 = lda_u32(add64(v147, splat64(336u64 as u64)), v15);
		v151 = lda_u32(add64(v147, splat64(332u64 as u64)), v15);
		v153 = clt_r(v149, v151);
		v154 = bic_r(v15, v153);
		(((v145 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v154, v151, v149), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
		return ;
	}
}

/// `rr_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id5681f6fe233ed82(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v149: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v162: R<2>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = iaf93b3bcaf8815ef(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla((cx.fp as u64).wrapping_add(768), 24);
					v41 = fla((cx.fp as u64).wrapping_add(1536), 24);
					v42 = (l64(a0)[first(&v33) & 7] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i7a525687ad822879(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					} else {
						ibd7d01755ca5c360(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v33, 24);
				v58 = fla((cx.fp as u64).wrapping_add(776), 24);
				v59 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
				v60 = fla((cx.fp as u64).wrapping_add(780), 24);
				v61 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 2]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 2]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 2]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i07586809a1967523(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

