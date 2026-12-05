//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838ac7987f261131(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v316: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v355: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v380: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v195: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v495: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v404: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v564: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v640: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v665: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v622: R<1>;
	let mut v679: bool;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v789: bool;
	let mut v705: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v710: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v730: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v737: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v824: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v856: R<1>;
	let mut v779: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v81 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = i8d8904fce749bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v11 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
						v133 = and_r(v122, ceq_r(v130, splat(4294967295u32 as u32)));
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b29: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v142, a0, v130);
									v150 = v147;
									break 'b29;
								} else {
									v150 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v151 = bsl_r(v143, splat(0u32 as u32), v150);
								v152 = lda_u64(v31, v137);
								v153 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v152, v83, v39);
								v154 = lda_u64(v33, v137);
								v156 = lda_u32(add64(v154, v48), v137);
								v159 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v160 = v159;
								v161 = and_r(v137, v160);
								v162 = any(&v161);
								if v162 {
									v164 = lda_u64(v66, v161);
									v165 = lda_u64(v66, v161);
									v166 = lda_u32(v69, v161);
									v168 = lda_u32(add64(v165, splat64(324u64 as u64)), v161);
									v175 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v168, v166), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v161);
									v178 = bsl_r(v161, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v175.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v159);
									v181 = v178;
									break 'b41;
								} else {
									v181 = v159;
									break 'b41;
								}
							}
							v182 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v183 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i3287557c13724279(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
							v185 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v188 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v182);
							(v190, v191, v192, v193, v194) = (v137, v188, v136, splat(0u32 as u32), v135);
							'l47: loop {
								'b64: {
									v195 = any(&v190);
									if v195 {
										v204 = cne_r(v191, splat(4294967295u32 as u32));
										v205 = and_r(v190, v204);
										v206 = any(&v205);
										if v206 {
											'b78: {
												v209 = and_r(v205, v141);
												v210 = any(&v209);
												if v210 {
													'b84: {
														v213 = cge_r(v191, v151);
														v214 = v213;
														v215 = bic_r(v209, v214);
														v216 = any(&v215);
														if v216 {
															v226 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v215, a0, v130, v191);
															v228 = bsl_r(v215, ceq_r(v226, R([vdupq_n_u32(0); 1])), v213);
															v231 = v228;
															break 'b84;
														} else {
															v231 = v213;
															break 'b84;
														}
													}
													v232 = bsl_r(v209, v231, v122);
													v219 = v232;
													break 'b78;
												} else {
													v219 = v122;
													break 'b78;
												}
											}
											'b95: {
												v220 = v219;
												v221 = and_r(v205, v220);
												v222 = bic_r(v205, v221);
												v223 = bic_r(v222, v192);
												v224 = any(&v223);
												if v224 {
													v234 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, a1, v39, v81, v191);
													v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
													v237 = and_r(v223, v236);
													v238 = orr_r(v221, v237);
													v239 = bic_r(v223, v238);
													v240 = bic_r(v239, v192);
													v241 = any(&v240);
													if v241 {
														'b112: {
															v250 = cne_r(v153, splat(4294967295u32 as u32));
															v251 = v250;
															v252 = and_r(v240, v251);
															v253 = any(&v252);
															if v253 {
																v256 = lda_u64(v31, v252);
																v257 = if5c0d83a4a64fe80(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v256, v83, v39, v153, v81, v191, v181);
																v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
																v262 = v259;
																break 'b112;
															} else {
																v262 = v250;
																break 'b112;
															}
														}
														v263 = v262;
														v264 = and_r(v240, v263);
														v265 = orr_r(v238, v264);
														v266 = bic_r(v240, v265);
														v267 = bic_r(v266, v192);
														v268 = any(&v267);
														if v268 {
															v270 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v267, a0, a1, v191, splat((1i64 as i32) as u32), a3, a4, v193);
															v271 = bsl_r(v267, v270, v193);
															if a2 {
																v274 = bsl_r(v267, v270, v194);
																v275 = orr_r(v192, v267);
																(v244, v245, v246) = (v275, v271, v274);
																break 'b95;
															} else {
																(v244, v245, v246) = (v192, v271, v194);
																break 'b95;
															}
														} else {
															(v244, v245, v246) = (v192, v193, v194);
															break 'b95;
														}
													} else {
														(v244, v245, v246) = (v192, v193, v194);
														break 'b95;
													}
												} else {
													(v244, v245, v246) = (v192, v193, v194);
													break 'b95;
												}
											}
											v247 = bic_r(v205, v244);
											v248 = any(&v247);
											if v248 {
												v278 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, v182);
												v279 = bsl_r(v247, v278, v191);
												(v190, v191, v192, v193, v194) = (v247, v279, v244, v245, v246);
												continue 'l47;
											} else {
												(v197, v198, v199) = (v244, v245, v246);
												break 'b64;
											}
										} else {
											(v197, v198, v199) = (v192, v193, v194);
											break 'b64;
										}
									} else {
										(v197, v198, v199) = (v192, v193, v194);
										break 'b64;
									}
								}
								v200 = bic_r(v137, v197);
								v201 = any(&v200);
								if v201 {
									'b87: {
										v283 = cne_r(v153, splat(4294967295u32 as u32));
										v284 = and_r(v200, v283);
										v285 = bic_r(v200, v283);
										v286 = any(&v284);
										if v286 {
											v289 = i8d8904fce749bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v284, a0, a1, v153, a2, a3, a4, v198);
											v292 = v289;
											break 'b87;
										} else {
											v292 = splat(v11 as u32);
											break 'b87;
										}
									}
									v294 = bsl_r(v200, bsl_r(v285, v198, v292), v199);
									v295 = orr_r(v197, v200);
									(v91, v92, v93) = (v295, v294, v198);
									break 'b8;
								} else {
									(v91, v92, v93) = (v197, v199, v198);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v297 = lda_u64(v31, v94);
					v298 = add64(a0, splat64(208u64 as u64));
					v299 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v297, v298, v39);
					v301 = cne_r(v299, splat(4294967295u32 as u32));
					v302 = and_r(v94, v301);
					v303 = any(&v302);
					if v303 {
						v306 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v302, 48);
						v308 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v309 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v311 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v299));
						v314 = lda_u32(add64(v309, cat_w(v311, R([vdupq_n_u32(0); 1]))), v302);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v302, 48);
						v316 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v320 = lda_u32(add64(v316, cat_w(add_r(v311, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v302);
						v322 = cge_r(v314, v320);
						v323 = and_r(v302, v322);
						v324 = bsl_r(v323, splat(0u32 as u32), v92);
						v325 = orr_r(v91, v323);
						v326 = bic_r(v302, v325);
						v327 = any(&v326);
						if v327 {
							v336 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v298), &v326, 48);
							v338 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v339 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v340 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v345 = lda_u32(add64(v338, mul64(cat_w(add_r(v340, v299), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v326);
							v346 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v326, a0, v345);
							(v349, v350, v351, v352, v353, v354) = (v326, v314, v325, splat(v27 as u32), v93, v324);
							'l26: loop {
								'b38: {
									v355 = any(&v349);
									if v355 {
										v365 = clt_r(v350, v320);
										v366 = and_r(v349, v365);
										v367 = any(&v366);
										if v367 {
											'b50: {
												v370 = iaf2d73324973f22e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v366, a0, a1, v346, v350);
												v372 = ceq_r(v370, R([vdupq_n_u32(0); 1]));
												v373 = and_r(v366, v372);
												v374 = bic_r(v366, v373);
												v375 = bic_r(v374, v351);
												v376 = any(&v375);
												if v376 {
													v380 = lda_u64(add64(v346, splat64(600u64 as u64)), v375);
													v386 = lda_u32(add64(v346, add64(v380, cat_w(mul_r(splat(4u32 as u32), v350), R([vdupq_n_u32(0); 1])))), v375);
													v387 = bsl_r(v375, v386, v352);
													v388 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v375, a0, a1, v350, v387, a3, a4, v353);
													v389 = bsl_r(v375, v388, v353);
													if a2 {
														v399 = bsl_r(v375, v388, v354);
														v400 = orr_r(v351, v375);
														(v392, v393, v394, v395) = (v400, v387, v389, v399);
														break 'b50;
													} else {
														(v392, v393, v394, v395) = (v351, v387, v389, v354);
														break 'b50;
													}
												} else {
													(v392, v393, v394, v395) = (v351, v352, v353, v354);
													break 'b50;
												}
											}
											v396 = bic_r(v366, v392);
											v397 = any(&v396);
											if v397 {
												v404 = bsl_r(v396, add_r(v350, splat(1u32 as u32)), v350);
												(v349, v350, v351, v352, v353, v354) = (v396, v404, v392, v393, v394, v395);
												continue 'l26;
											} else {
												(v357, v358, v359) = (v392, v394, v395);
												break 'b38;
											}
										} else {
											(v357, v358, v359) = (v351, v353, v354);
											break 'b38;
										}
									} else {
										(v357, v358, v359) = (v351, v353, v354);
										break 'b38;
									}
								}
								v360 = bic_r(v326, v357);
								v361 = bsl_r(v360, v358, v359);
								v362 = orr_r(v357, v360);
								(v330, v331, v332) = (v362, v361, v358);
								break 'b23;
							}
						} else {
							(v330, v331, v332) = (v325, v324, v93);
							break 'b23;
						}
					} else {
						(v330, v331, v332) = (v91, v92, v93);
						break 'b23;
					}
				}
				v333 = bic_r(v94, v330);
				v334 = any(&v333);
				if v334 {
					v407 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v333, 48);
					v409 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v411 = cle_r(v410, splat(1u32 as u32));
					v412 = v411;
					v413 = bic_r(v333, v412);
					v414 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v415 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v419 = ceq_r(orr_r(v411, ceq_r(v415, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v420 = and_r(v333, v419);
					v421 = bsl_r(v420, splat(0u32 as u32), v331);
					v422 = orr_r(v330, v420);
					v423 = bic_r(v333, v422);
					v424 = any(&v423);
					if v424 {
						'b46: {
							v427 = lda_u64(v31, v423);
							v428 = mul_r(splat(8u32 as u32), v39);
							v434 = lda_u32(add64(v427, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v423);
							v435 = lda_u64(v31, v423);
							v441 = lda_u32(add64(v435, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v423);
							v442 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, a0, v434);
							v443 = lda_u64(v33, v423);
							v445 = lda_u32(add64(v443, v48), v423);
							v449 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v450 = bic_r(v423, v449);
							v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v453 = i48912ea529b1dd97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, a0);
							v454 = v452;
							v455 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, v298, v454, v453);
							v456 = sub_r(R([vdupq_n_u32(0); 1]), v454);
							v457 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, v298, v456, v453);
							v459 = ceq_r(v441, splat(4294967295u32 as u32));
							v460 = and_r(v423, v459);
							v461 = any(&v460);
							if v461 {
								v464 = ceq_r(v434, splat(4294967295u32 as u32));
								v467 = orr_r(v464, ceq_r(v457, R([vdupq_n_u32(0); 1])));
								v468 = and_r(v460, v467);
								v469 = bsl_r(v468, splat(0u32 as u32), v421);
								v470 = orr_r(v422, v468);
								v471 = bic_r(v460, v470);
								v472 = any(&v471);
								if v472 {
									v481 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v482 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, a0, v434);
									v484 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v471, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v471, 352);
									v487 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, v481);
									(v490, v491, v492, v493, v494) = (v471, v487, v470, v332, v469);
									'l51: loop {
										'b67: {
											v495 = any(&v490);
											if v495 {
												v505 = cne_r(v491, splat(4294967295u32 as u32));
												v506 = and_r(v490, v505);
												v507 = any(&v506);
												if v507 {
													'b81: {
														v510 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v506, a0, a1, v39, v434, v491);
														v511 = ceq_r(v510, R([vdupq_n_u32(0); 1]));
														v512 = v511;
														v513 = bic_r(v506, v512);
														v514 = any(&v513);
														if v514 {
															v517 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v513, a0, a1, v39, v491, (-1i64 as i32));
															v519 = bsl_r(v513, ceq_r(v517, R([vdupq_n_u32(0); 1])), v511);
															v522 = v519;
															break 'b81;
														} else {
															v522 = v511;
															break 'b81;
														}
													}
													'b98: {
														v523 = v522;
														v524 = and_r(v506, v523);
														v525 = bic_r(v506, v524);
														v526 = bic_r(v525, v492);
														v527 = any(&v526);
														if v527 {
															v529 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v526, a0, a1, v491, v456, a3, a4, v493);
															v530 = bsl_r(v526, v529, v493);
															if a2 {
																v539 = bsl_r(v526, v529, v494);
																v540 = orr_r(v492, v526);
																(v533, v534, v535) = (v540, v530, v539);
																break 'b98;
															} else {
																(v533, v534, v535) = (v492, v530, v494);
																break 'b98;
															}
														} else {
															(v533, v534, v535) = (v492, v493, v494);
															break 'b98;
														}
													}
													v536 = bic_r(v506, v533);
													v537 = any(&v536);
													if v537 {
														v543 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v536, v481);
														v544 = bsl_r(v536, v543, v491);
														(v490, v491, v492, v493, v494) = (v536, v544, v533, v534, v535);
														continue 'l51;
													} else {
														(v497, v498, v499) = (v533, v534, v535);
														break 'b67;
													}
												} else {
													(v497, v498, v499) = (v492, v493, v494);
													break 'b67;
												}
											} else {
												(v497, v498, v499) = (v492, v493, v494);
												break 'b67;
											}
										}
										v500 = bic_r(v471, v497);
										v501 = bsl_r(v500, v498, v499);
										v502 = orr_r(v497, v500);
										(v475, v476, v477) = (v502, v498, v501);
										break 'b46;
									}
								} else {
									(v475, v476, v477) = (v470, v332, v469);
									break 'b46;
								}
							} else {
								(v475, v476, v477) = (v422, v332, v421);
								break 'b46;
							}
						}
						v478 = bic_r(v423, v475);
						v479 = any(&v478);
						if v479 {
							'b68: {
								v547 = v455;
								v548 = and_r(v478, v547);
								v549 = bic_r(v478, v547);
								v550 = any(&v548);
								if v550 {
									v553 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v441);
									v556 = v553;
									break 'b68;
								} else {
									v556 = splat(v11 as u32);
									break 'b68;
								}
							}
							v557 = bsl_r(v549, v442, v556);
							(v559, v560, v561, v562, v563) = (v478, v442, v475, v476, v477);
							'l75: loop {
								'b92: {
									v564 = any(&v559);
									if v564 {
										v573 = clt_r(v560, v557);
										v574 = and_r(v559, v573);
										v575 = any(&v574);
										if v575 {
											'b109: {
												v578 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v574, a0, v441, v560);
												v579 = ceq_r(v578, R([vdupq_n_u32(0); 1]));
												v580 = v579;
												v581 = bic_r(v574, v580);
												v582 = any(&v581);
												if v582 {
													v585 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v581, a0, a1, v39, v441, v560);
													v587 = bsl_r(v581, ceq_r(v585, R([vdupq_n_u32(0); 1])), v579);
													v590 = v587;
													break 'b109;
												} else {
													v590 = v579;
													break 'b109;
												}
											}
											'b118: {
												v591 = v590;
												v592 = bic_r(v574, v591);
												v593 = any(&v592);
												if v593 {
													v595 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v592, a0, a1, v39, v560, (1i64 as i32));
													v597 = bsl_r(v592, ceq_r(v595, R([vdupq_n_u32(0); 1])), v590);
													v600 = v597;
													break 'b118;
												} else {
													v600 = v590;
													break 'b118;
												}
											}
											'b130: {
												v601 = v600;
												v602 = and_r(v574, v601);
												v603 = bic_r(v574, v602);
												v604 = bic_r(v603, v561);
												v605 = any(&v604);
												if v605 {
													v607 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v604, a0, a1, v560, v454, a3, a4, v562);
													v608 = bsl_r(v604, v607, v562);
													if a2 {
														v617 = bsl_r(v604, v607, v563);
														v618 = orr_r(v561, v604);
														(v611, v612, v613) = (v618, v608, v617);
														break 'b130;
													} else {
														(v611, v612, v613) = (v561, v608, v563);
														break 'b130;
													}
												} else {
													(v611, v612, v613) = (v561, v562, v563);
													break 'b130;
												}
											}
											v614 = bic_r(v574, v611);
											v615 = any(&v614);
											if v615 {
												v622 = bsl_r(v614, add_r(v560, splat(1u32 as u32)), v560);
												(v559, v560, v561, v562, v563) = (v614, v622, v611, v612, v613);
												continue 'l75;
											} else {
												(v566, v567, v568) = (v611, v612, v613);
												break 'b92;
											}
										} else {
											(v566, v567, v568) = (v561, v562, v563);
											break 'b92;
										}
									} else {
										(v566, v567, v568) = (v561, v562, v563);
										break 'b92;
									}
								}
								v569 = bic_r(v478, v566);
								v570 = any(&v569);
								if v570 {
									v625 = ceq_r(v434, splat(4294967295u32 as u32));
									v628 = orr_r(v625, ceq_r(v457, R([vdupq_n_u32(0); 1])));
									v629 = and_r(v569, v628);
									v630 = bsl_r(v629, v567, v568);
									v631 = orr_r(v566, v629);
									v632 = bic_r(v569, v631);
									v633 = any(&v632);
									if v633 {
										(v638, v639) = (v632, v441);
										'l115: loop {
											'b127: {
												v640 = any(&v638);
												if v640 {
													v647 = cne_r(v639, splat(4294967295u32 as u32));
													v650 = and_r(v647, cne_r(v639, v434));
													v651 = and_r(v638, v650);
													v652 = any(&v651);
													if v652 {
														v655 = fla((cx.fp as u64).wrapping_add(12032), 80);
														id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v651, a0, v639);
														v657 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v651, 80);
														v660 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v661 = bsl_r(v651, v660, v639);
														v662 = bic_r(v651, v631);
														(v638, v639) = (v662, v661);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v643 = ceq_r(v639, v434);
												v644 = and_r(v632, v643);
												v645 = any(&v644);
												if v645 {
													v665 = bsl_r(v644, v441, v639);
													(v674, v675, v676, v677, v678) = (v644, v665, v631, v567, v630);
													'l135: loop {
														'b143: {
															v679 = any(&v674);
															if v679 {
																v686 = cne_r(v675, v434);
																v687 = and_r(v674, v686);
																v688 = any(&v687);
																if v688 {
																	v691 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v692 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v687, a0, v675);
																	v694 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v687, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v687, 80);
																	v697 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v687, v691);
																	(v700, v701, v702, v703, v704) = (v687, splat(0u32 as u32), v676, v677, v678);
																	'l145: loop {
																		'b155: {
																			v705 = any(&v700);
																			if v705 {
																				v716 = clt_r(v701, v697);
																				v717 = and_r(v700, v716);
																				v718 = any(&v717);
																				if v718 {
																					'b161: {
																						v721 = id3765073d5facfc2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v717, a0, v691, v701);
																						v722 = ceq_r(v721, splat(4294967295u32 as u32));
																						v724 = orr_r(v722, cge_r(v721, v442));
																						v725 = v724;
																						v726 = bic_r(v717, v725);
																						v727 = any(&v726);
																						if v727 {
																							v730 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v731 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v732 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v726, a0, v731, v721);
																							v734 = bsl_r(v726, ceq_r(v732, R([vdupq_n_u32(0); 1])), v724);
																							v737 = v734;
																							break 'b161;
																						} else {
																							v737 = v724;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v738 = v737;
																						v739 = bic_r(v717, v738);
																						v740 = any(&v739);
																						if v740 {
																							v742 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v739, a0, a1, v39, v434, v721);
																							v744 = bsl_r(v739, ceq_r(v742, R([vdupq_n_u32(0); 1])), v737);
																							v747 = v744;
																							break 'b167;
																						} else {
																							v747 = v737;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v748 = v747;
																						v749 = bic_r(v717, v748);
																						v750 = any(&v749);
																						if v750 {
																							v752 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v749, a0, a1, v39, v721, (-1i64 as i32));
																							v754 = bsl_r(v749, ceq_r(v752, R([vdupq_n_u32(0); 1])), v747);
																							v757 = v754;
																							break 'b173;
																						} else {
																							v757 = v747;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v758 = v757;
																						v759 = and_r(v717, v758);
																						v760 = bic_r(v717, v759);
																						v761 = bic_r(v760, v702);
																						v762 = any(&v761);
																						if v762 {
																							v764 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v761, a0, a1, v721, v456, a3, a4, v703);
																							v765 = bsl_r(v761, v764, v703);
																							if a2 {
																								v774 = bsl_r(v761, v764, v704);
																								v775 = orr_r(v702, v761);
																								(v768, v769, v770) = (v775, v765, v774);
																								break 'b183;
																							} else {
																								(v768, v769, v770) = (v702, v765, v704);
																								break 'b183;
																							}
																						} else {
																							(v768, v769, v770) = (v702, v703, v704);
																							break 'b183;
																						}
																					}
																					v771 = bic_r(v717, v768);
																					v772 = any(&v771);
																					if v772 {
																						v779 = bsl_r(v771, add_r(v701, splat(1u32 as u32)), v701);
																						(v700, v701, v702, v703, v704) = (v771, v779, v768, v769, v770);
																						continue 'l145;
																					} else {
																						(v707, v708, v709) = (v768, v769, v770);
																						break 'b155;
																					}
																				} else {
																					(v707, v708, v709) = (v702, v703, v704);
																					break 'b155;
																				}
																			} else {
																				(v707, v708, v709) = (v702, v703, v704);
																				break 'b155;
																			}
																		}
																		v710 = bic_r(v687, v707);
																		v711 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v712 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v713 = bsl_r(v710, v712, v675);
																		(v674, v675, v676, v677, v678) = (v710, v713, v707, v708, v709);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v681 = bic_r(v644, v676);
														v682 = bsl_r(v681, v677, v678);
														v683 = orr_r(v676, v681);
														(v668, v669, v670) = (v683, v677, v682);
														break 'b136;
													}
												} else {
													(v668, v669, v670) = (v631, v567, v630);
													break 'b136;
												}
											}
											v671 = bic_r(v632, v668);
											v672 = any(&v671);
											if v672 {
												(v784, v785, v786, v787, v788) = (v671, splat(0u32 as u32), v668, v669, v670);
												'l144: loop {
													'b152: {
														v789 = any(&v784);
														if v789 {
															v798 = clt_r(v785, v442);
															v799 = and_r(v784, v798);
															v800 = any(&v799);
															if v800 {
																'b160: {
																	v803 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v799, a0, v434, v785);
																	v804 = ceq_r(v803, R([vdupq_n_u32(0); 1]));
																	v805 = v804;
																	v806 = bic_r(v799, v805);
																	v807 = any(&v806);
																	if v807 {
																		v810 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, v441, v785);
																		v811 = bsl_r(v806, v810, v804);
																		v814 = v811;
																		break 'b160;
																	} else {
																		v814 = v804;
																		break 'b160;
																	}
																}
																'b166: {
																	v815 = v814;
																	v816 = bic_r(v799, v815);
																	v817 = any(&v816);
																	if v817 {
																		v819 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v816, a0, a1, v39, v434, v785);
																		v821 = bsl_r(v816, ceq_r(v819, R([vdupq_n_u32(0); 1])), v814);
																		v824 = v821;
																		break 'b166;
																	} else {
																		v824 = v814;
																		break 'b166;
																	}
																}
																'b172: {
																	v825 = v824;
																	v826 = bic_r(v799, v825);
																	v827 = any(&v826);
																	if v827 {
																		v829 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v826, a0, a1, v39, v785, (-1i64 as i32));
																		v831 = bsl_r(v826, ceq_r(v829, R([vdupq_n_u32(0); 1])), v824);
																		v834 = v831;
																		break 'b172;
																	} else {
																		v834 = v824;
																		break 'b172;
																	}
																}
																'b180: {
																	v835 = v834;
																	v836 = and_r(v799, v835);
																	v837 = bic_r(v799, v836);
																	v838 = bic_r(v837, v786);
																	v839 = any(&v838);
																	if v839 {
																		v841 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v838, a0, a1, v785, v456, a3, a4, v787);
																		v842 = bsl_r(v838, v841, v787);
																		if a2 {
																			v851 = bsl_r(v838, v841, v788);
																			v852 = orr_r(v786, v838);
																			(v845, v846, v847) = (v852, v842, v851);
																			break 'b180;
																		} else {
																			(v845, v846, v847) = (v786, v842, v788);
																			break 'b180;
																		}
																	} else {
																		(v845, v846, v847) = (v786, v787, v788);
																		break 'b180;
																	}
																}
																v848 = bic_r(v799, v845);
																v849 = any(&v848);
																if v849 {
																	v856 = bsl_r(v848, add_r(v785, splat(1u32 as u32)), v785);
																	(v784, v785, v786, v787, v788) = (v848, v856, v845, v846, v847);
																	continue 'l144;
																} else {
																	(v791, v792, v793) = (v845, v846, v847);
																	break 'b152;
																}
															} else {
																(v791, v792, v793) = (v786, v787, v788);
																break 'b152;
															}
														} else {
															(v791, v792, v793) = (v786, v787, v788);
															break 'b152;
														}
													}
													v794 = bic_r(v671, v791);
													v795 = bsl_r(v794, v792, v793);
													v59 = v795;
													break 'b5;
												}
											} else {
												v59 = v670;
												break 'b5;
											}
										}
									} else {
										v59 = v630;
										break 'b5;
									}
								} else {
									v59 = v568;
									break 'b5;
								}
							}
						} else {
							v59 = v477;
							break 'b5;
						}
					} else {
						v59 = v421;
						break 'b5;
					}
				} else {
					v59 = v331;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839041b885f018de(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v12: R<1>;
	v0 = k;
	v7 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
	v12 = lda_u32(add64(v7, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	return cat_w(v12, R([vdupq_n_u32(0); 1]));
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839bbb3deefff09d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83abb70047592203(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v207: R<1>;
	let mut v293: R<1>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u64;
	let mut v313: R<1>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v338: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v342: R<1>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v402: u32;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v230: u32;
	let mut v345: u32;
	let mut v421: u64;
	let mut v422: i64;
	let mut v423: i64;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v350: R<1>;
	let mut v427: i64;
	let mut v428: u64;
	let mut v429: i64;
	let mut v496: bool;
	let mut v811: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: u64;
	let mut v833: u64;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: u64;
	let mut v855: u64;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: bool;
	let mut v221: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v435: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u32;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u32;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v814: u32;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v868: bool;
	let mut v360: R<1>;
	let mut v498: R<2>;
	let mut v508: R<2>;
	let mut v500: u64;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: u64;
	let mut v506: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v876: R<1>;
	let mut v878: u32;
	let mut v882: R<1>;
	let mut v883: u32;
	let mut v891: u64;
	let mut v893: u32;
	let mut v894: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v797: u32;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v936: R<1>;
	let mut v898: R<1>;
	let mut v513: bool;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v939: u32;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v905: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v908: u32;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v932: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v569: bool;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v677: u64;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v691: R<1>;
	let mut v692: u32;
	let mut v700: u64;
	let mut v703: u64;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v640: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v722: R<1>;
	let mut v723: u32;
	let mut v731: u64;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: R<1>;
	let mut v600: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v606: u64;
	let mut v609: u64;
	let mut v613: u32;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v643: u32;
	let mut v740: bool;
	let mut v741: u64;
	let mut v742: u64;
	let mut v617: R<2>;
	let mut v627: R<2>;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v622: u64;
	let mut v625: R<2>;
	let mut v748: R<1>;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v766: R<1>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v636: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i31134f17d1095b6f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v221 = if any(&v217) { v172.wrapping_add(1u32) } else { v172 };
								if v218 {
									if ((v221 < v61)) {
										(v172, v173) = (v221, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v230 = if any(&v208) { v153.wrapping_add(1u32) } else { v153 };
					if v209 {
						if ((v230 < v59)) {
							(v153, v154) = (v230, v207);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v261 = add_r(splat(v140 as u32), mul_r(v239, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b46: {
								v293 = add_r(splat(v55 as u32), v239);
								v294 = (cx.fp as u64).wrapping_add(13568);
								v295 = (cx.fp as u64).wrapping_add(57344);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v297 = (cx.fp as u64).wrapping_add(57384);
								v298 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v299 = (cx.fp as u64).wrapping_add(57440);
								v300 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v307 = bsl_r(v238, add_r(splat(v298 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v300 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v240);
								v308 = (words1(v307)[first(&v238) & 7] as u32);
								v309 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v308);
								v311 = (cx.fp as u64).wrapping_add(60928);
								if any(&v238) { core::ptr::copy((v311 as u64) as *const u8, (v309 as u64) as *mut u8, 88); }
								v313 = add_r(splat(v59 as u32), v293);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v315 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v316 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = bsl_r(v238, add_r(splat(v315 as u32), mul_r(add_r(mul_r(add_r(mul_r(v313, splat(v316 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v241);
								v324 = (words1(v323)[first(&v238) & 7] as u32);
								v328 = (((base_on(&v238, (v51.wrapping_add(((v324.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (cx.fp as u64).wrapping_add(15616);
								i75ab5158d4d90df5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v309, v328);
								v331 = (cx.fp as u64).wrapping_add(80896);
								if any(&v238) { core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64); }
								if any(&v238) { core::ptr::copy((v329 as u64) as *const u8, (v294 as u64) as *mut u8, 64); }
								v334 = add_r(v261, splat(8u32 as u32));
								v335 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v335 == 5u32)) {
									v340 = bsl_r(v238, splat(2u32 as u32), v242);
									v344 = v340;
									break 'b46;
								} else {
									v342 = bsl_r(v238, splat(0u32 as u32), v242);
									v344 = v342;
									break 'b46;
								}
							}
							'b67: {
								v345 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v345 == 5u32)) {
									v348 = bsl_r(v238, v293, v243);
									v352 = v348;
									break 'b67;
								} else {
									v350 = bsl_r(v238, splat(0u32 as u32), v243);
									v352 = v350;
									break 'b67;
								}
							}
							v353 = (words1(v334)[first(&v238) & 7] as u32);
							v354 = (words1(v344)[first(&v238) & 7] as u32);
							v355 = (words1(v239)[first(&v238) & 7] as u32);
							v356 = (words1(v352)[first(&v238) & 7] as u32);
							v357 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a1, v50, v353, v294, v354, v355, v356, 0u32, a2);
							if ((!v357)) {
								v360 = orr_r(v244, v238);
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v360, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						} else {
							v338 = any(&v238);
							if v338 {
								'b59: {
									v363 = (cx.fp as u64).wrapping_add(13312);
									v364 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v366 = (cx.fp as u64).wrapping_add(57384);
									v367 = (((v366 as u64)) as *const u32).read_unaligned();
									v368 = (cx.fp as u64).wrapping_add(57440);
									v369 = (((v368 as u64)) as *const u32).read_unaligned();
									v376 = bsl_r(v238, add_r(splat(v367 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v369 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v245);
									v377 = (words1(v376)[first(&v238) & 7] as u32);
									v378 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v51, v377);
									v380 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
									v382 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v378, 4294967295u32);
									v384 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
									v386 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v382);
									v388 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v390 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
									v392 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v390 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									core::ptr::copy((v392 as u64) as *const u8, (v363 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v363 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
									v397 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v363 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
									v399 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v401 = (((v366 as u64)) as *const u32).read_unaligned();
									v402 = (((v368 as u64)) as *const u32).read_unaligned();
									v409 = bsl_r(v238, add_r(splat(v401 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v402 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v246);
									v410 = (words1(v409)[first(&v238) & 7] as u32);
									v411 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v410);
									v413 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 88);
									core::ptr::copy((v411 as u64) as *const u8, (v399 as u64) as *mut u8, 88);
									v416 = (words1(v239)[first(&v238) & 7] as u32);
									v417 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v49, v59, v416);
									if ((v63 > 16u32)) {
										v421 = (cx.fp as u64).wrapping_add(22536);
										v422 = (((v421 as u64)) as *const i64).read_unaligned();
										v423 = (((v399 as u64)) as *const i64).read_unaligned();
										if ((v422 >= v423)) {
											v427 = (((v421 as u64)) as *const i64).read_unaligned();
											v428 = (v427 as u64);
											v429 = (((v399 as u64)) as *const i64).read_unaligned();
											if ((v428.wrapping_sub(((v429 as u64))) >= 262144u64)) {
												'b91: {
													v435 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v435 as u64) as *mut u8, 0, 12);
													(((v435 as u64)) as *mut u32).write_unaligned(1u32);
													v438 = (cx.fp as u64).wrapping_add(28932);
													(((v438 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(28936);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v442 as u64) as *mut u8, 0, 12);
													(((v442 as u64)) as *mut u32).write_unaligned(3u32);
													v445 = (cx.fp as u64).wrapping_add(29444);
													(((v445 as u64)) as *mut u32).write_unaligned(4u32);
													v447 = (cx.fp as u64).wrapping_add(29448);
													(((v447 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v450 = (((v366 as u64)) as *const u32).read_unaligned();
													v451 = (((v368 as u64)) as *const u32).read_unaligned();
													v458 = bsl_r(v238, add_r(splat(v450 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v451 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v247);
													v459 = (words1(v458)[first(&v238) & 7] as u32);
													v460 = (cx.fp as u64).wrapping_add(40192);
													i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, 0u32, v63, v459);
													v462 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v462 as u64) as *const u8, (v460 as u64) as *mut u8, 88);
													v464 = (cx.fp as u64).wrapping_add(32256);
													id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v460, 4294967295u32);
													v466 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v466 as u64) as *const u8, (v464 as u64) as *mut u8, 248);
													v468 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v464);
													v470 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v470 as u64) as *const u8, (v468 as u64) as *mut u8, 64);
													v472 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v468 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
													v474 = (((v472 as u64)) as *const u32).read_unaligned();
													if ((v474 == 0u32)) {
														v498 = bsl_w(v238, splat64(0u64 as u64), v248);
														v508 = v498;
														break 'b91;
													} else {
														v500 = (cx.fp as u64).wrapping_add(57392);
														v501 = (((v500 as u64)) as *const u64).read_unaligned();
														v502 = (cx.fp as u64).wrapping_add(57400);
														v503 = (((v502 as u64)) as *const u64).read_unaligned();
														v506 = bsl_w(v238, splat64(8u64.wrapping_mul(v501.wrapping_add(v503)) as u64), v248);
														v508 = v506;
														break 'b91;
													}
												}
												'b105: {
													v509 = bsl_w(v238, v508, v249);
													v510 = add64(v509, splat64(128u64 as u64));
													v511 = (v417 != 0u32);
													if v511 {
														v513 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, v63);
														v514 = bsl_r(v238, splat(if v513 { u32::MAX } else { 0 }), splat(if v511 { u32::MAX } else { 0 }));
														v517 = v514;
														break 'b105;
													} else {
														v517 = splat(if v511 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v338 {
														(v519, v520, v521, v522, v523, v524, v525) = (v238, splat(0u32 as u32), v250, v251, v252, v510, splat(3u32 as u32));
														'l112: loop {
															'b119: {
																v526 = cgt_r(v520, splat(0u32 as u32));
																v528 = and_r(v526, splat(if ((v417 == 0u32)) { u32::MAX } else { 0 }));
																v529 = ceq_r(v520, splat(1u32 as u32));
																v534 = orr_r(v528, and_r(and_r(v529, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), v517));
																v535 = and_r(v519, v534);
																v536 = bic_r(v519, v535);
																v537 = bic_r(v536, v244);
																v538 = any(&v537);
																if v538 {
																	v550 = mul64(cat_w(v520, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v552 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v537, v520), 4);
																	(v563, v564, v565, v566, v567, v568) = (v537, v552, v521, v522, v523, splat64(0u64 as u64));
																	'l118: loop {
																		'b130: {
																			v569 = any(&v563);
																			if v569 {
																				v583 = ld_u32((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v563, v520), 4);
																				v585 = clt_r(v564, v583);
																				v586 = and_r(v563, v585);
																				v587 = any(&v586);
																				if v587 {
																					'b140: {
																						core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																						v591 = (((v366 as u64)) as *const u32).read_unaligned();
																						v592 = (((v368 as u64)) as *const u32).read_unaligned();
																						v599 = bsl_r(v586, add_r(splat(v591 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v592 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v564), splat(128u32 as u32))), v565);
																						v600 = (words1(v599)[first(&v586) & 7] as u32);
																						v601 = (cx.fp as u64).wrapping_add(54016);
																						v602 = (words1(v239)[first(&v586) & 7] as u32);
																						v603 = (words1(v564)[first(&v586) & 7] as u32);
																						i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, a0, v602, v603, v63, v600);
																						core::ptr::copy((v462 as u64) as *const u8, (v601 as u64) as *mut u8, 88);
																						v606 = (cx.fp as u64).wrapping_add(46080);
																						id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v601, 4294967295u32);
																						core::ptr::copy((v466 as u64) as *const u8, (v606 as u64) as *mut u8, 248);
																						v609 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v606);
																						core::ptr::copy((v470 as u64) as *const u8, (v609 as u64) as *mut u8, 64);
																						core::ptr::copy((v609 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
																						v613 = (((v472 as u64)) as *const u32).read_unaligned();
																						if ((v613 == 0u32)) {
																							v617 = bsl_w(v586, splat64(0u64 as u64), v566);
																							v627 = v617;
																							break 'b140;
																						} else {
																							v619 = (cx.fp as u64).wrapping_add(57392);
																							v620 = (((v619 as u64)) as *const u64).read_unaligned();
																							v621 = (cx.fp as u64).wrapping_add(57400);
																							v622 = (((v621 as u64)) as *const u64).read_unaligned();
																							v625 = bsl_w(v586, splat64(8u64.wrapping_mul(v620.wrapping_add(v622)) as u64), v566);
																							v627 = v625;
																							break 'b140;
																						}
																					}
																					v628 = bsl_w(v586, v627, v567);
																					v631 = bsl_w(v586, add64(v568, add64(v628, splat64(128u64 as u64))), v568);
																					v632 = bic_r(v586, v244);
																					v633 = any(&v632);
																					if v633 {
																						v636 = bsl_r(v632, add_r(v564, splat(1u32 as u32)), v564);
																						(v563, v564, v565, v566, v567, v568) = (v632, v636, v599, v627, v628, v631);
																						continue 'l118;
																					} else {
																						(v571, v572, v573, v574) = (v631, v599, v627, v628);
																						break 'b130;
																					}
																				} else {
																					(v571, v572, v573, v574) = (v568, v565, v566, v567);
																					break 'b130;
																				}
																			} else {
																				(v571, v572, v573, v574) = (v568, v565, v566, v567);
																				break 'b130;
																			}
																		}
																		v575 = bic_r(v537, v244);
																		v577 = lt64(v571, v524);
																		v578 = and_r(v575, v577);
																		v579 = bsl_w(v578, v571, v524);
																		v580 = bsl_r(v578, v520, v525);
																		(v555, v556, v557, v558, v559) = (v572, v573, v574, v579, v580);
																		break 'b119;
																	}
																} else {
																	(v555, v556, v557, v558, v559) = (v521, v522, v523, v524, v525);
																	break 'b119;
																}
															}
															v560 = bic_r(v519, v244);
															v561 = any(&v560);
															if v561 {
																v640 = bsl_r(v560, add_r(v520, splat(1u32 as u32)), v520);
																if v561 {
																	v643 = (words1(v640)[first(&v560) & 7] as u32);
																	if ((v643 < 3u32)) {
																		(v519, v520, v521, v522, v523, v524, v525) = (v560, v640, v555, v556, v557, v558, v559);
																		continue 'l112;
																	} else {
																		(v540, v541, v542, v543) = (v559, v555, v556, v557);
																		break 'b113;
																	}
																} else {
																	(v540, v541, v542, v543) = (v559, v555, v556, v557);
																	break 'b113;
																}
															} else {
																(v540, v541, v542, v543) = (v559, v555, v556, v557);
																break 'b113;
															}
														}
													} else {
														(v540, v541, v542, v543) = (splat(3u32 as u32), v250, v251, v252);
														break 'b113;
													}
												}
												v544 = bic_r(v238, v244);
												v545 = any(&v544);
												if v545 {
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v650 = (((v366 as u64)) as *const u32).read_unaligned();
													v651 = (((v368 as u64)) as *const u32).read_unaligned();
													v658 = bsl_r(v544, add_r(splat(v650 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v651 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
													v659 = (words1(v658)[first(&v544) & 7] as u32);
													v663 = (((v51.wrapping_add(((v659.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v664 = (v663 != 0u32);
													v665 = clt_r(v540, splat(3u32 as u32));
													v666 = ceq_r(v540, splat(1u32 as u32));
													v672 = and_r(v665, ceq_r(and_r(and_r(v666, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), splat(if v664 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v673 = and_r(v544, v672);
													v674 = any(&v673);
													if v674 {
														'b133: {
															v677 = (cx.fp as u64).wrapping_add(43520);
															v680 = add64(splat64(v435 as u64), mul64(cat_w(v540, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v681 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
															v683 = (((v366 as u64)) as *const u32).read_unaligned();
															v684 = (((v368 as u64)) as *const u32).read_unaligned();
															v691 = bsl_r(v673, add_r(splat(v683 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v684 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v681), splat(128u32 as u32))), v254);
															v692 = (words1(v691)[first(&v673) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v51, v692);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
															id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v378, 4294967295u32);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v382);
															core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
															v700 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v390 as u64) as *const u8, (v700 as u64) as *mut u8, 64);
															core::ptr::copy((v700 as u64) as *const u8, (v677 as u64) as *mut u8, 64);
															v703 = (cx.fp as u64).wrapping_add(47616);
															v704 = v666;
															v705 = and_r(v673, v704);
															v706 = bic_r(v673, v704);
															v707 = bsl_w(v705, splat64(v677 as u64), v255);
															v708 = any(&v706);
															if v708 {
																v711 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v706, v540), 4);
																v712 = add_r(v711, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																v714 = (((v366 as u64)) as *const u32).read_unaligned();
																v715 = (((v368 as u64)) as *const u32).read_unaligned();
																v722 = bsl_r(v706, add_r(splat(v714 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v715 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v712), splat(128u32 as u32))), v256);
																v723 = (words1(v722)[first(&v706) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v51, v723);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
																id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v378, 4294967295u32);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v382);
																core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
																v731 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v390 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
																v733 = bsl_w(v706, splat64(v731 as u64), v707);
																(v736, v737) = (v733, v722);
																break 'b133;
															} else {
																(v736, v737) = (v707, v256);
																break 'b133;
															}
														}
														{ let f = l64(v736); core::ptr::copy(f[first(&v673) & 7] as *const u8, (v703 as u64) as *mut u8, 64); }
														v740 = (words1(cne_r(v540, splat(1u32 as u32)))[first(&v673) & 7] != 0);
														v741 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v677, v703, v740);
														v742 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v363, v363, false);
														if ((v741 < v742)) {
															core::ptr::copy((v677 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
															core::ptr::copy((v703 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
															v748 = bsl_r(v706, splat(18u32 as u32), bsl_r(v705, splat(0u32 as u32), v257));
															v749 = (words1(v748)[first(&v673) & 7] as u32);
															v750 = bsl_r(v673, splat(v749 as u32), splat(0u32 as u32));
															v752 = ceq_r(v540, splat(0u32 as u32));
															v753 = and_r(v673, v752);
															v754 = bic_r(v673, v752);
															v756 = bsl_r(v754, splat(1u32 as u32), bsl_r(v753, splat(0u32 as u32), v258));
															v757 = (words1(v756)[first(&v673) & 7] as u32);
															v758 = bsl_r(v673, splat(v757 as u32), splat(0u32 as u32));
															v759 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															v760 = bsl_r(v673, v759, splat(0u32 as u32));
															v761 = bsl_r(v705, splat(0u32 as u32), v259);
															v762 = ld_u32(base_on(&v706, 0u64.wrapping_add((v435 as u64))), ix_on(v706, v540), 4);
															v764 = bsl_r(v706, add_r(v762, splat(1u32 as u32)), v761);
															v765 = (words1(v764)[first(&v673) & 7] as u32);
															v766 = bsl_r(v673, splat(v765 as u32), splat(0u32 as u32));
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, v750, v758, v760, v766, v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v748, v756, v764);
															break 'b59;
														} else {
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v257, v258, v259);
															break 'b59;
														}
													} else {
														(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v254, v255, v256, v257, v258, v259);
														break 'b59;
													}
												} else {
													(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v253, v254, v255, v256, v257, v258, v259);
													break 'b59;
												}
											} else {
												(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
												break 'b59;
											}
										} else {
											(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
											break 'b59;
										}
									} else {
										(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
										break 'b59;
									}
								}
								v496 = any(&v478);
								if v496 {
									v769 = add_r(v261, splat(0u32 as u32));
									{ let i = words1(v769); stj_u32(v478, v479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v773 = add_r(v261, splat(4u32 as u32));
									{ let i = words1(v773); stj_u32(v478, v480, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v778 = (words1(add_r(v261, splat(8u32 as u32)))[first(&v478) & 7] as u32);
									v779 = (words1(v239)[first(&v478) & 7] as u32);
									v780 = (words1(v481)[first(&v478) & 7] as u32);
									v781 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v478, a1, v50, v778, v395, 0u32, v779, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 1]));
									v784 = and_r(v478, v783);
									v785 = orr_r(v244, v784);
									v786 = bic_r(v478, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v479, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v797 = (words1(add_r(v261, splat(72u32 as u32)))[first(&v792) & 7] as u32);
												v798 = (words1(v239)[first(&v792) & 7] as u32);
												v799 = (words1(v482)[first(&v792) & 7] as u32);
												v800 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v797, v397, 0u32, v798, v799, 0u32, a2);
												v802 = bsl_r(v792, ceq_r(v800, R([vdupq_n_u32(0); 1])), v790);
												v805 = v802;
												break 'b100;
											} else {
												v805 = v790;
												break 'b100;
											}
										}
										v806 = v805;
										v807 = and_r(v786, v806);
										v808 = orr_r(v785, v807);
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v808, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									} else {
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v785, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									}
								} else {
									(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
									break 'b49;
								}
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						}
					}
					v290 = bic_r(v238, v270);
					v291 = any(&v290);
					if v291 {
						v811 = bsl_r(v290, add_r(v239, splat(1u32 as u32)), v239);
						if v291 {
							v814 = (words1(v811)[first(&v290) & 7] as u32);
							if ((v814 < v59)) {
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v290, v811, v271, v272, v273, v274, v270, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289);
								continue 'l18;
							} else {
								v264 = v270;
								break 'b19;
							}
						} else {
							v264 = v270;
							break 'b19;
						}
					} else {
						v264 = v270;
						break 'b19;
					}
				}
			} else {
				v264 = v20;
				break 'b19;
			}
		}
		v265 = bic_r(v9, v264);
		v266 = any(&v265);
		if v266 {
			if v266 {
				if v73 {
					(v822, v823, v824, v825, v826, v827) = (v265, splat(0u32 as u32), splat(v19 as u32), v264, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v829 = add_r(splat(v150 as u32), mul_r(v823, splat(200u32 as u32)));
							v830 = add_r(v829, splat(8u32 as u32));
							v831 = (cx.fp as u64).wrapping_add(57344);
							if any(&v822) { core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104); }
							v833 = (cx.fp as u64).wrapping_add(57392);
							v834 = (((base_on(&v822, (v833 as u64)) as u64)) as *const u32).read_unaligned();
							v835 = mul_r(splat(2u32 as u32), v823);
							v839 = bsl_r(v822, add_r(splat(v834 as u32), mul_r(add_r(v835, splat(0u32 as u32)), splat(128u32 as u32))), v824);
							v840 = (words1(v839)[first(&v822) & 7] as u32);
							v841 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v840);
							v843 = (cx.fp as u64).wrapping_add(76288);
							if any(&v822) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88); }
							v845 = (cx.fp as u64).wrapping_add(59904);
							id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
							v847 = (cx.fp as u64).wrapping_add(88064);
							if any(&v822) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248); }
							v849 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
							v851 = (cx.fp as u64).wrapping_add(85504);
							if any(&v822) { core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v853 = (cx.fp as u64).wrapping_add(70656);
							if any(&v822) { core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64); }
							v855 = (cx.fp as u64).wrapping_add(13312);
							if any(&v822) { core::ptr::copy((v853 as u64) as *const u8, (v855 as u64) as *mut u8, 64); }
							v857 = (words1(v830)[first(&v822) & 7] as u32);
							v858 = (words1(v823)[first(&v822) & 7] as u32);
							v859 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v857, v855, 1u32, v858, 0u32, 0u32, a2);
							if ((!v859)) {
								v866 = orr_r(v825, v822);
								(v870, v871, v872) = (v866, v826, v827);
								break 'b86;
							} else {
								v868 = any(&v822);
								if v868 {
									v876 = add_r(v829, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
									v878 = (((v833 as u64)) as *const u32).read_unaligned();
									v882 = bsl_r(v822, add_r(splat(v878 as u32), mul_r(add_r(v835, splat(1u32 as u32)), splat(128u32 as u32))), v826);
									v883 = (words1(v882)[first(&v822) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v883);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
									core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
									v891 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v853 as u64) as *const u8, (v891 as u64) as *mut u8, 64);
									v893 = (words1(v876)[first(&v822) & 7] as u32);
									v894 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v893, v891, 1u32, v858, 1u32, 0u32, a2);
									if ((!v894)) {
										v898 = orr_r(v825, v822);
										(v870, v871, v872) = (v898, v882, v827);
										break 'b86;
									} else {
										if v868 {
											v901 = add_r(v829, splat(136u32 as u32));
											v903 = add_r(splat(v59.wrapping_add(v65) as u32), v823);
											core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
											v905 = (cx.fp as u64).wrapping_add(57384);
											v906 = (((v905 as u64)) as *const u32).read_unaligned();
											v907 = (cx.fp as u64).wrapping_add(57440);
											v908 = (((v907 as u64)) as *const u32).read_unaligned();
											v915 = bsl_r(v822, add_r(splat(v906 as u32), mul_r(add_r(mul_r(add_r(mul_r(v903, splat(v908 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v827);
											v916 = (words1(v915)[first(&v822) & 7] as u32);
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v916);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
											id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
											core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
											v924 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v853 as u64) as *const u8, (v924 as u64) as *mut u8, 64);
											v926 = (words1(v901)[first(&v822) & 7] as u32);
											v927 = (words1(v903)[first(&v822) & 7] as u32);
											v928 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v926, v924, 0u32, v927, 0u32, 0u32, a2);
											if ((!v928)) {
												v932 = orr_r(v825, v822);
												(v870, v871, v872) = (v932, v882, v915);
												break 'b86;
											} else {
												(v870, v871, v872) = (v825, v882, v915);
												break 'b86;
											}
										} else {
											(v870, v871, v872) = (v825, v882, v827);
											break 'b86;
										}
									}
								} else {
									(v870, v871, v872) = (v825, v826, v827);
									break 'b86;
								}
							}
						}
						v873 = bic_r(v822, v870);
						v874 = any(&v873);
						if v874 {
							v936 = bsl_r(v873, add_r(v823, splat(1u32 as u32)), v823);
							if v874 {
								v939 = (words1(v936)[first(&v873) & 7] as u32);
								if ((v939 < v55)) {
									(v822, v823, v824, v825, v826, v827) = (v873, v936, v839, v870, v871, v872);
									continue 'l62;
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
	}
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ccb7de266de28c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	v1 = k;
	v12 = fla((cx.fp as u64).wrapping_add(12544), 24);
	v13 = fla((cx.fp as u64).wrapping_add(13312), 24);
	i4554cc70ee44f76a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v15 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13312), &v1, 24);
	v18 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v21 = ia9b578c315b12559(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v20);
	{ let i = words1(iota(0)); stj_u64(v1, v21, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v24 = fla((cx.fp as u64).wrapping_add(12548), 24);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(12548)) as *const u8, iota(0), 24);
	v26 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v25);
	v27 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v28 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v27);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v26, v28), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(14096), 48);
	v33 = fla((cx.fp as u64).wrapping_add(12556), 24);
	v34 = ld_u32(((cx.fp as u64).wrapping_add(12556)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v34, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14104), 48);
	v38 = fla((cx.fp as u64).wrapping_add(12560), 24);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(14112), 48);
	v43 = fla((cx.fp as u64).wrapping_add(12552), 24);
	v44 = ld_u32(((cx.fp as u64).wrapping_add(12552)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v44, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(14120), 48);
	v48 = fla((cx.fp as u64).wrapping_add(12564), 24);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v49, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = 0u32;
	'l1: loop {
		v55 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v56 = (v55 as u32);
		v58 = ((v53 as u64)).wrapping_mul(8u64);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v58 as u64))) as *const u8, iota(0), 48);
		v61 = v56.wrapping_add(40u32);
		v63 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v61, a4, v53, v60);
		v64 = any(&v1);
		if v64 {
			v66 = v53.wrapping_add(1u32);
			if v64 {
				if ((v66 < 6u32)) {
					v53 = v66;
					continue 'l1;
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d23dc794b7f741(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			v24 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = ic476d70f990fef4a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, v28);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e3ee32f6ca6b41(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i8fc16930e6fadba5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fa060f6a16bf69(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

