//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied9f50a43f074eaf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v27: R<1>;
	let mut v58: R<1>;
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
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v241: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v227: u32;
	let mut v228: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v298: bool;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v353: bool;
	let mut v284: R<1>;
	let mut v326: u32;
	let mut v327: bool;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v394: bool;
	let mut v293: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v374: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v348: R<1>;
	let mut v384: R<1>;
	let mut v429: u32;
	let mut v430: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v448: bool;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v590: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v565: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v626: R<1>;
	let mut v627: u64;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: u32;
	let mut v640: R<1>;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v982: u64;
	let mut v983: u32;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v668: u32;
	let mut v669: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v1024: u64;
	let mut v1026: u32;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v693: bool;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v1034: u64;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v561: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v979: R<1>;
	let mut v558: R<1>;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v738: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v748: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v768: bool;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v770: R<1>;
	let mut v975: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<2>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v792: u32;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v863: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v864: bool;
	let mut v939: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v941: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v889: u32;
	let mut v890: u32;
	let mut v891: bool;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v928: R<1>;
	let mut v930: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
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
				i23d41abef7242429(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				core::ptr::copy((v155 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				v161 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v161);
				v163 = i666e257ced5879aa(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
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
												v227 = (words1(v205)[first(&v212) & 15] as u32);
												v228 = ia86adc618bfbb8c2(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v212, v162, v227);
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
								v219 = add64(splat64(v162 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
								v220 = v216;
								v221 = bic_r(v176, v220);
								{ let i = words1(v217); stj_u32(v176, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										v253 = add64(splat64(v162 as u64), cat_w(v251, R([vdupq_n_u32(0); 1])));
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
											v274 = (words1(v273)[first(&v258) & 15] as u32);
											v275 = id297788dc32f2688(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v162, v163, v165, v274, v274);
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
											{ let i = words1(v251); stj_u32(v281, orr_r(v284, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v326 = (words1(v297)[first(&v322) & 15] as u32);
												v327 = ic04bf1610030229a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v322, v162, v163, v165, v326);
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
												v338 = add64(splat64(v162 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
												v339 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v333, v336), 1);
												{ let i = words1(v336); stj_u32(v333, orr_r(v339, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													{ let i = words1(v374); stj_u32(v370, splat(9u32 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														v429 = (words1(v388)[first(&v425) & 15] as u32);
														v430 = if60eae5ff45cc09e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v425, v162, v163, v165, v429);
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
																							v551 = (words1(v534)[first(&v541) & 15] as u32);
																							v552 = (words1(v538)[first(&v541) & 15] as u32);
																							v553 = id297788dc32f2688(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v541, v162, v163, v165, v551, v552);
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
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 16], &v621, 176);
																v631 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v628 as u32), v577);
																v632 = fla((cx.fp as u64).wrapping_add(50944), 80);
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v631);
																v634 = fla((cx.fp as u64).wrapping_add(62976), 80);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v636 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(0u32 as u32));
																v637 = lo::<1, 2>(v636);
																v638 = (((v627 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 16], &v621, 176);
																v640 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v638 as u32), v577);
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v640);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v643 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(1u32 as u32));
																v644 = lo::<1, 2>(v643);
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
																v668 = (words1(v577)[first(&v665) & 15] as u32);
																v669 = if60eae5ff45cc09e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v665, v162, v163, v165, v668);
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
																					v750 = add64(splat64(v162 as u64), cat_w(v748, R([vdupq_n_u32(0); 1])));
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
																							{ let i = words1(v771); stj_u32(v745, v770, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v775 = ceq_r(v770, splat(4294967295u32 as u32));
																							v776 = ceq_r(v734, splat(0u32 as u32));
																							v778 = and_r(v775, v776);
																							v779 = and_r(v745, v778);
																							v781 = bsl_r(v779, add_r(v685, splat(1u32 as u32)), v685);
																							v782 = add_r(v706, splat(28u32 as u32));
																							v784 = add64(splat64(v162 as u64), cat_w(v782, R([vdupq_n_u32(0); 1])));
																							v785 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v782), 1);
																							v787 = cgt_r(v785, v686);
																							v788 = and_r(v745, v787);
																							v789 = ld_u32(base_on(&v788, 0u64.wrapping_add((v162 as u64))), ix_on(v788, v782), 1);
																							v790 = bsl_r(v788, v789, v686);
																							v791 = (words1(v706)[first(&v745) & 15] as u32);
																							v792 = i0c617d972c27c76f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v745, v162, v791);
																							v794 = bsl_r(v745, add_r(v687, splat(v792 as u32)), v687);
																							v795 = v776;
																							v796 = and_r(v745, v795);
																							v797 = bic_r(v745, v795);
																							v798 = any(&v796);
																							if v798 {
																								v831 = bsl_r(v796, add_r(v688, splat(1u32 as u32)), v688);
																								v833 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v688));
																								{ let i = words1(v833); stj_u32(v796, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words1(v857); stj_u32(v844, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													v889 = (words1(v875)[first(&v879) & 15] as u32);
																													v890 = (words1(v876)[first(&v879) & 15] as u32);
																													v891 = id297788dc32f2688(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v879, v162, v163, v165, v889, v890);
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
																											{ let i = words1(v901); stj_u32(v885, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												{ let i = words1(v918); stj_u32(v910, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words1(v930); stj_u32(v911, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																								v968 = add64(splat64(v162 as u64), cat_w(v966, R([vdupq_n_u32(0); 1])));
																								v969 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v966), 1);
																								{ let i = words1(v966); stj_u32(v745, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v983 = iddc384dc00f13327(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v162, v163);
													(((v982 as u64)) as *mut u32).write_unaligned(v983);
													(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v592)[last(&v150)] as u32));
													(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v150)] as u32));
													(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v150)] as u32));
													(((v166 as u64)) as *mut u32).write_unaligned(v167);
													(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v150)] as u32));
													(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v569)[last(&v150)] as u32));
													(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v398)[last(&v150)] as u32));
													(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v150)] as u32));
													(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v150)] as u32));
													(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v150)] as u32));
													(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v594)[last(&v150)] as u32));
													(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v150)] as u32));
													(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v150)] as u32));
													v1011 = cne_r(v596, splat(0u32 as u32));
													v1012 = and_r(v150, v1011);
													v1013 = any(&v1012);
													if v1013 {
														(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v596)[last(&v1012)] as u32));
														(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v597)[last(&v1012)] as i32));
														(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v598)[last(&v1012)] as u32));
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
													(((v1034 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v596))[last(&v1031)] as u32));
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

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd3485ebe4701c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede6858005b801ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33812), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v133 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i749cda5ffdf51ccd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3670c58a7d5a01(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee392846a906cfcd(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ieeea9fe9bd6643c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee8c0ed0ce7eff53(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i359bff262d196c64(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee9044bbf773ab57(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 16]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 16]; let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee9cf7ed041a9ef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: i64;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: i64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b3: {
		v1 = k;
		v11 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v16 = v11;
			break 'b3;
		} else {
			v16 = v12;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v20 = v12;
			break 'b6;
		} else {
			v20 = v11;
			break 'b6;
		}
	}
	'b9: {
		v21 = i7df670743dcc904d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v22 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i7df670743dcc904d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v24, a0, v20, a4);
			v28 = bsl_r(v24, v27, v22);
			v31 = v28;
			break 'b9;
		} else {
			v31 = v22;
			break 'b9;
		}
	}
	'b14: {
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b15: {
				v37 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v34, a0, v16, a4);
				v38 = fla((cx.fp as u64).wrapping_add(14592), 80);
				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v34, a0, v37);
				v40 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v34, 80);
				v42 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v34, v38, a4, splat(a2 as u32));
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v42)[last(&v34)] as i64));
				v44 = (((a5 as u64)) as *const i64).read_unaligned();
				v45 = fla((cx.fp as u64).wrapping_add(21760), 368);
				v46 = (cx.fp as u64).wrapping_add(33536);
				if9145db00fb858b9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v34, a0, v20, a2, v44);
				v48 = (cx.fp as u64).wrapping_add(76288);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 368);
				cpy(at((cx.fp as u64).wrapping_add(21760), iota(0), 368), [(v46 as u64); 16], &v34, 368);
				v51 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v34, v45);
				v53 = ceq_r(cne_r(v51, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v54 = v53;
				v55 = and_r(v34, v54);
				v56 = any(&v55);
				if v56 {
					v61 = (((a5 as u64)) as *const i64).read_unaligned();
					v62 = fla((cx.fp as u64).wrapping_add(14592), 368);
					v63 = fla((cx.fp as u64).wrapping_add(26368), 368);
					if9145db00fb858b9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v55, a0, v16, a2, v61);
					v65 = (cx.fp as u64).wrapping_add(69120);
					cpy(at((cx.fp as u64).wrapping_add(26368), iota(0), 368), [(v65 as u64); 16], &v55, 368);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26368), &v55, 368);
					v68 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v55, v62);
					v70 = bsl_r(v55, ceq_r(v68, a4), v53);
					v73 = v70;
					break 'b15;
				} else {
					v73 = v53;
					break 'b15;
				}
			}
			v74 = bsl_r(v34, v73, splat(if false { u32::MAX } else { 0 }));
			v59 = v74;
			break 'b14;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v59;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb8555bc68bdc3d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v24: bool;
	let mut v15: u32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v26: i64;
	let mut v27: i64;
	let mut v28: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(224u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v24 = false;
			break 'b3;
		} else {
			v15 = i269942f7fcee0bd1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v24 = false;
				break 'b3;
			} else {
				v20 = if2796abbd72fcdf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v21 = (words1(v20)[first(&v2) & 15] as u32);
				v22 = (v21 != 4294967295u32);
				if v22 {
					v26 = i804fdfe1dd34c571(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v21);
					v27 = (((v10 as u64)) as *const i64).read_unaligned();
					v28 = (v26 == v27);
					v24 = v28;
					break 'b3;
				} else {
					v24 = v22;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec620e2c323813b(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	if8382dc088c6520d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieedb1407d8df68ad(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = (((a0 as u64)) as *const u32).read_unaligned();
	(v7, v8, v9) = (v0, splat(v5 as u32), v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = [(a0 as u64); 16]; let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeea9fe9bd6643c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v126: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words1(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef1909fc89cd412(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v138: R<2>;
	let mut v142: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v34 = lda_u32(v21, v26);
					v35 = fla((cx.fp as u64).wrapping_add(19968), 368);
					v36 = (l64(a0)[first(&v26) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26) & 15] as u32);
						i9acd90ab7b90e434(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v26, 368);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26) & 15] as u32);
						iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v26, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v26, 368);
				v54 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, a0, v73, v57);
									v75 = fla((cx.fp as u64).wrapping_add(39168), 80);
									v76 = (l64(a0)[first(&v69) & 15] as u64);
									v78 = eq64(a0, splat64(v76 as u64));
									v79 = bic_r(v69, v78);
									v80 = any(&v79);
									if v80 {
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, a0, v74);
										v84 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v69, 80);
										break 'b17;
									} else {
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v76, v74);
										v88 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v69, 80);
										break 'b17;
									}
								}
								'b22: {
									v91 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v75, v57, splat(2u32 as u32));
									v92 = eq64(v91, a3);
									v93 = v92;
									v94 = and_r(v69, v93);
									v95 = any(&v94);
									if v95 {
										'b23: {
											v97 = lda_u32(v21, v94);
											v98 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, a0, v97, v57);
											v99 = (l64(a0)[first(&v94) & 15] as u64);
											v101 = eq64(a0, splat64(v99 as u64));
											v102 = bic_r(v94, v101);
											v103 = any(&v102);
											if v103 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, a0, v98);
												v112 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v94, 80);
												break 'b23;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, v99, v98);
												v116 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v94, 80);
												break 'b23;
											}
										}
										v119 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, v75, v57, splat(3u32 as u32));
										v121 = bsl_r(v94, eq64(v119, a4), v92);
										v106 = v121;
										break 'b22;
									} else {
										v106 = v92;
										break 'b22;
									}
								}
								'b28: {
									v107 = v106;
									v108 = and_r(v69, v107);
									v109 = any(&v108);
									if v109 {
										'b29: {
											v123 = lda_u32(v21, v108);
											v124 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a0, v123, v57);
											v125 = (l64(a0)[first(&v108) & 15] as u64);
											v127 = eq64(a0, splat64(v125 as u64));
											v128 = bic_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a0, v124);
												v138 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v108, 80);
												break 'b29;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, v125, v124);
												v142 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v108, 80);
												break 'b29;
											}
										}
										v145 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, v75, v57, splat(4u32 as u32));
										v147 = bsl_r(v108, eq64(v145, a5), v106);
										v132 = v147;
										break 'b28;
									} else {
										v132 = v106;
										break 'b28;
									}
								}
								'b34: {
									v133 = v132;
									v134 = and_r(v69, v133);
									v135 = any(&v134);
									if v135 {
										'b35: {
											v149 = lda_u32(v21, v134);
											v150 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, a0, v149, v57);
											v151 = (l64(a0)[first(&v134) & 15] as u64);
											v153 = eq64(a0, splat64(v151 as u64));
											v154 = bic_r(v134, v153);
											v155 = any(&v154);
											if v155 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, a0, v150);
												v164 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v134, 80);
												break 'b35;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, v151, v150);
												v168 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v134, 80);
												break 'b35;
											}
										}
										v171 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, v75, v57, splat(5u32 as u32));
										v173 = bsl_r(v134, (lo::<1, 2>(v171)), v58);
										v174 = orr_r(v59, v134);
										(v158, v159) = (v174, v173);
										break 'b34;
									} else {
										(v158, v159) = (v59, v58);
										break 'b34;
									}
								}
								v160 = bic_r(v69, v158);
								v161 = any(&v160);
								if v161 {
									v176 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v160, v33);
									v177 = bsl_r(v160, v176, v57);
									(v56, v57, v58, v59) = (v160, v177, v159, v158);
									continue 'l9;
								} else {
									(v62, v63) = (v158, v159);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i48076d019811fd59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef3f5e40f995eb5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4) & 15] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = i9b79791d26056dae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 1])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<1, 2>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 1]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = i3ba11a64ffacdec3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `phase_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef457e705bda0e2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 288);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v37); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i1a2d304dda1d6ead(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v84 = lda_u32(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i33f745e67deefbc7(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i3cffad12d55ac8ff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v158 = bsl_r(v121, add_r(v100, splat(a5 as u32)), v100);
							(v99, v100, v101, v102) = (v121, v158, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i85a3186625a11214(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i85a3186625a11214(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v161 = lda_u64(a1, v116);
				v162 = add64(a1, splat64(16u64 as u64));
				v163 = lda_u32(v162, v116);
				v164 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v161, cat_w(add_r(v163, splat(v164 as u32)), R([vdupq_n_u32(0); 1]))), v116, v109);
				v169 = lda_u64(a1, v116);
				v170 = lda_u32(v162, v116);
				sta_u64(add64(v169, cat_w(add_r(add_r(v170, splat(v164 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0da7a727b40765(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			if1c8c36efa9263d7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief68393038d924a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = if8d65d1840efe5fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ib891751c177fb82e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief814ff520c789c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

