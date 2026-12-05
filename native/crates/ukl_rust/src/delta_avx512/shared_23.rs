//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i682ed59f3169c512(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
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
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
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
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v354: bool;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v379: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v195: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v493: bool;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v402: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v550: R<1>;
	let mut v553: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v561: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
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
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v278: R<1>;
	let mut v541: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v636: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v661: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v618: R<1>;
	let mut v676: bool;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v779: R<1>;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: u32;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v784: bool;
	let mut v705: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v819: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v829: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v850: u32;
	let mut v774: u32;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i570f05e496b968e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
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
						v81 = i57df5efb432ad82e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = i2b41172c5d82f72b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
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
									v109 = ibb20842a4b97ee9f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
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
									v147 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v142, a0, v130);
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
								v153 = i2b41172c5d82f72b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v152, v83, v39);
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
							iff5232d9736b9b4c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
							v185 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v188 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v182);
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
															v226 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v215, a0, v130, v191);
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
													v234 = i13443f7b6afd5981(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, a1, v39, v81, v191);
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
																v257 = i03a5ccc501857e48(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v256, v83, v39, v153, v81, v191, v181);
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
															v270 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v267, a0, a1, v191, splat((1i64 as i32) as u32), a3, a4, v193);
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
												v278 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, v182);
												(v190, v191, v192, v193, v194) = (v247, v278, v244, v245, v246);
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
										v282 = cne_r(v153, splat(4294967295u32 as u32));
										v283 = and_r(v200, v282);
										v284 = bic_r(v200, v282);
										v285 = any(&v283);
										if v285 {
											v288 = ibb20842a4b97ee9f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v283, a0, a1, v153, a2, a3, a4, v198);
											v291 = v288;
											break 'b87;
										} else {
											v291 = splat(v11 as u32);
											break 'b87;
										}
									}
									v293 = bsl_r(v200, bsl_r(v284, v198, v291), v199);
									v294 = orr_r(v197, v200);
									(v91, v92, v93) = (v294, v293, v198);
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
					v296 = lda_u64(v31, v94);
					v297 = add64(a0, splat64(208u64 as u64));
					v298 = ib07738348e876537(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v296, v297, v39);
					v300 = cne_r(v298, splat(4294967295u32 as u32));
					v301 = and_r(v94, v300);
					v302 = any(&v301);
					if v302 {
						v305 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v301, 48);
						v307 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v308 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v310 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v298));
						v313 = lda_u32(add64(v308, cat_w(v310, R([vdupq_n_u32(0); 1]))), v301);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v301, 48);
						v315 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v319 = lda_u32(add64(v315, cat_w(add_r(v310, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v301);
						v321 = cge_r(v313, v319);
						v322 = and_r(v301, v321);
						v323 = bsl_r(v322, splat(0u32 as u32), v92);
						v324 = orr_r(v91, v322);
						v325 = bic_r(v301, v324);
						v326 = any(&v325);
						if v326 {
							v335 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v297), &v325, 48);
							v337 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v338 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v339 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v337, mul64(cat_w(add_r(v339, v298), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v325);
							v345 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v325, a0, v344);
							(v348, v349, v350, v351, v352, v353) = (v325, v313, v324, splat(v27 as u32), v93, v323);
							'l26: loop {
								'b38: {
									v354 = any(&v348);
									if v354 {
										v364 = clt_r(v349, v319);
										v365 = and_r(v348, v364);
										v366 = any(&v365);
										if v366 {
											'b50: {
												v369 = ia6cce71f3b690815(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v365, a0, a1, v345, v349);
												v371 = ceq_r(v369, R([vdupq_n_u32(0); 1]));
												v372 = and_r(v365, v371);
												v373 = bic_r(v365, v372);
												v374 = bic_r(v373, v350);
												v375 = any(&v374);
												if v375 {
													v379 = lda_u64(add64(v345, splat64(600u64 as u64)), v374);
													v385 = lda_u32(add64(v345, add64(v379, cat_w(mul_r(splat(4u32 as u32), v349), R([vdupq_n_u32(0); 1])))), v374);
													v386 = bsl_r(v374, v385, v351);
													v387 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v374, a0, a1, v349, v386, a3, a4, v352);
													v388 = bsl_r(v374, v387, v352);
													if a2 {
														v398 = bsl_r(v374, v387, v353);
														v399 = orr_r(v350, v374);
														(v391, v392, v393, v394) = (v399, v386, v388, v398);
														break 'b50;
													} else {
														(v391, v392, v393, v394) = (v350, v386, v388, v353);
														break 'b50;
													}
												} else {
													(v391, v392, v393, v394) = (v350, v351, v352, v353);
													break 'b50;
												}
											}
											v395 = bic_r(v365, v391);
											v396 = any(&v395);
											if v396 {
												v402 = add_r(v349, splat(1u32 as u32));
												(v348, v349, v350, v351, v352, v353) = (v395, v402, v391, v392, v393, v394);
												continue 'l26;
											} else {
												(v356, v357, v358) = (v391, v393, v394);
												break 'b38;
											}
										} else {
											(v356, v357, v358) = (v350, v352, v353);
											break 'b38;
										}
									} else {
										(v356, v357, v358) = (v350, v352, v353);
										break 'b38;
									}
								}
								v359 = bic_r(v325, v356);
								v360 = bsl_r(v359, v357, v358);
								v361 = orr_r(v356, v359);
								(v329, v330, v331) = (v361, v360, v357);
								break 'b23;
							}
						} else {
							(v329, v330, v331) = (v324, v323, v93);
							break 'b23;
						}
					} else {
						(v329, v330, v331) = (v91, v92, v93);
						break 'b23;
					}
				}
				v332 = bic_r(v94, v329);
				v333 = any(&v332);
				if v333 {
					v405 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v332, 48);
					v407 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v408 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v409 = cle_r(v408, splat(1u32 as u32));
					v410 = v409;
					v411 = bic_r(v332, v410);
					v412 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v413 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v417 = ceq_r(orr_r(v409, ceq_r(v413, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v418 = and_r(v332, v417);
					v419 = bsl_r(v418, splat(0u32 as u32), v330);
					v420 = orr_r(v329, v418);
					v421 = bic_r(v332, v420);
					v422 = any(&v421);
					if v422 {
						'b46: {
							v425 = lda_u64(v31, v421);
							v426 = mul_r(splat(8u32 as u32), v39);
							v432 = lda_u32(add64(v425, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v426, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v421);
							v433 = lda_u64(v31, v421);
							v439 = lda_u32(add64(v433, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v426, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v421);
							v440 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, a0, v432);
							v441 = lda_u64(v33, v421);
							v443 = lda_u32(add64(v441, v48), v421);
							v447 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v443.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v448 = bic_r(v421, v447);
							v450 = bsl_r(v448, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v451 = i8b2d95fb9dd8982e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, a0);
							v452 = v450;
							v453 = i66edda17fe766f74(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, v297, v452, v451);
							v454 = sub_r(R([vdupq_n_u32(0); 1]), v452);
							v455 = i66edda17fe766f74(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, v297, v454, v451);
							v457 = ceq_r(v439, splat(4294967295u32 as u32));
							v458 = and_r(v421, v457);
							v459 = any(&v458);
							if v459 {
								v462 = ceq_r(v432, splat(4294967295u32 as u32));
								v465 = orr_r(v462, ceq_r(v455, R([vdupq_n_u32(0); 1])));
								v466 = and_r(v458, v465);
								v467 = bsl_r(v466, splat(0u32 as u32), v419);
								v468 = orr_r(v420, v466);
								v469 = bic_r(v458, v468);
								v470 = any(&v469);
								if v470 {
									v479 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v480 = fla((cx.fp as u64).wrapping_add(23040), 352);
									icdd3292823238324(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v469, a0, v432);
									v482 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v469, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v469, 352);
									v485 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v469, v479);
									(v488, v489, v490, v491, v492) = (v469, v485, v468, v331, v467);
									'l51: loop {
										'b67: {
											v493 = any(&v488);
											if v493 {
												v503 = cne_r(v489, splat(4294967295u32 as u32));
												v504 = and_r(v488, v503);
												v505 = any(&v504);
												if v505 {
													'b81: {
														v508 = i13443f7b6afd5981(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v504, a0, a1, v39, v432, v489);
														v509 = ceq_r(v508, R([vdupq_n_u32(0); 1]));
														v510 = v509;
														v511 = bic_r(v504, v510);
														v512 = any(&v511);
														if v512 {
															v515 = i2a8d6c7ae7607dfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v511, a0, a1, v39, v489, (-1i64 as i32));
															v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 1])), v509);
															v520 = v517;
															break 'b81;
														} else {
															v520 = v509;
															break 'b81;
														}
													}
													'b98: {
														v521 = v520;
														v522 = and_r(v504, v521);
														v523 = bic_r(v504, v522);
														v524 = bic_r(v523, v490);
														v525 = any(&v524);
														if v525 {
															v527 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v524, a0, a1, v489, v454, a3, a4, v491);
															v528 = bsl_r(v524, v527, v491);
															if a2 {
																v537 = bsl_r(v524, v527, v492);
																v538 = orr_r(v490, v524);
																(v531, v532, v533) = (v538, v528, v537);
																break 'b98;
															} else {
																(v531, v532, v533) = (v490, v528, v492);
																break 'b98;
															}
														} else {
															(v531, v532, v533) = (v490, v491, v492);
															break 'b98;
														}
													}
													v534 = bic_r(v504, v531);
													v535 = any(&v534);
													if v535 {
														v541 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v534, v479);
														(v488, v489, v490, v491, v492) = (v534, v541, v531, v532, v533);
														continue 'l51;
													} else {
														(v495, v496, v497) = (v531, v532, v533);
														break 'b67;
													}
												} else {
													(v495, v496, v497) = (v490, v491, v492);
													break 'b67;
												}
											} else {
												(v495, v496, v497) = (v490, v491, v492);
												break 'b67;
											}
										}
										v498 = bic_r(v469, v495);
										v499 = bsl_r(v498, v496, v497);
										v500 = orr_r(v495, v498);
										(v473, v474, v475) = (v500, v496, v499);
										break 'b46;
									}
								} else {
									(v473, v474, v475) = (v468, v331, v467);
									break 'b46;
								}
							} else {
								(v473, v474, v475) = (v420, v331, v419);
								break 'b46;
							}
						}
						v476 = bic_r(v421, v473);
						v477 = any(&v476);
						if v477 {
							'b68: {
								v544 = v453;
								v545 = and_r(v476, v544);
								v546 = bic_r(v476, v544);
								v547 = any(&v545);
								if v547 {
									v550 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v545, a0, v439);
									v553 = v550;
									break 'b68;
								} else {
									v553 = splat(v11 as u32);
									break 'b68;
								}
							}
							v554 = bsl_r(v546, v440, v553);
							(v556, v557, v558, v559, v560) = (v476, v440, v473, v474, v475);
							'l75: loop {
								'b92: {
									v561 = any(&v556);
									if v561 {
										v570 = clt_r(v557, v554);
										v571 = and_r(v556, v570);
										v572 = any(&v571);
										if v572 {
											'b109: {
												v575 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, v439, v557);
												v576 = ceq_r(v575, R([vdupq_n_u32(0); 1]));
												v577 = v576;
												v578 = bic_r(v571, v577);
												v579 = any(&v578);
												if v579 {
													v582 = i13443f7b6afd5981(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v578, a0, a1, v39, v439, v557);
													v584 = bsl_r(v578, ceq_r(v582, R([vdupq_n_u32(0); 1])), v576);
													v587 = v584;
													break 'b109;
												} else {
													v587 = v576;
													break 'b109;
												}
											}
											'b118: {
												v588 = v587;
												v589 = bic_r(v571, v588);
												v590 = any(&v589);
												if v590 {
													v592 = i2a8d6c7ae7607dfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v589, a0, a1, v39, v557, (1i64 as i32));
													v594 = bsl_r(v589, ceq_r(v592, R([vdupq_n_u32(0); 1])), v587);
													v597 = v594;
													break 'b118;
												} else {
													v597 = v587;
													break 'b118;
												}
											}
											'b130: {
												v598 = v597;
												v599 = and_r(v571, v598);
												v600 = bic_r(v571, v599);
												v601 = bic_r(v600, v558);
												v602 = any(&v601);
												if v602 {
													v604 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v557, v452, a3, a4, v559);
													v605 = bsl_r(v601, v604, v559);
													if a2 {
														v614 = bsl_r(v601, v604, v560);
														v615 = orr_r(v558, v601);
														(v608, v609, v610) = (v615, v605, v614);
														break 'b130;
													} else {
														(v608, v609, v610) = (v558, v605, v560);
														break 'b130;
													}
												} else {
													(v608, v609, v610) = (v558, v559, v560);
													break 'b130;
												}
											}
											v611 = bic_r(v571, v608);
											v612 = any(&v611);
											if v612 {
												v618 = add_r(v557, splat(1u32 as u32));
												(v556, v557, v558, v559, v560) = (v611, v618, v608, v609, v610);
												continue 'l75;
											} else {
												(v563, v564, v565) = (v608, v609, v610);
												break 'b92;
											}
										} else {
											(v563, v564, v565) = (v558, v559, v560);
											break 'b92;
										}
									} else {
										(v563, v564, v565) = (v558, v559, v560);
										break 'b92;
									}
								}
								v566 = bic_r(v476, v563);
								v567 = any(&v566);
								if v567 {
									v621 = ceq_r(v432, splat(4294967295u32 as u32));
									v624 = orr_r(v621, ceq_r(v455, R([vdupq_n_u32(0); 1])));
									v625 = and_r(v566, v624);
									v626 = bsl_r(v625, v564, v565);
									v627 = orr_r(v563, v625);
									v628 = bic_r(v566, v627);
									v629 = any(&v628);
									if v629 {
										(v634, v635) = (v628, v439);
										'l115: loop {
											'b127: {
												v636 = any(&v634);
												if v636 {
													v643 = cne_r(v635, splat(4294967295u32 as u32));
													v646 = and_r(v643, cne_r(v635, v432));
													v647 = and_r(v634, v646);
													v648 = any(&v647);
													if v648 {
														v651 = fla((cx.fp as u64).wrapping_add(12032), 80);
														ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v647, a0, v635);
														v653 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v647, 80);
														v656 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v657 = bsl_r(v647, v656, v635);
														v658 = bic_r(v647, v627);
														(v634, v635) = (v658, v657);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v639 = ceq_r(v635, v432);
												v640 = and_r(v628, v639);
												v641 = any(&v640);
												if v641 {
													v661 = bsl_r(v640, v439, v635);
													(v670, v671, v672, v673, v674, v675) = (v640, v661, splat(v11 as u32), v627, v564, v626);
													'l135: loop {
														'b143: {
															v676 = any(&v670);
															if v676 {
																v683 = cne_r(v671, v432);
																v684 = and_r(v670, v683);
																v685 = any(&v684);
																if v685 {
																	v688 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v689 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v684, a0, v671);
																	v691 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v684, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v684, 80);
																	v695 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v696 = bsl_r(v684, v695, v672);
																	v697 = i59e1472cc10d892e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v684, v688);
																	(v700, v701, v702, v703, v704) = (v684, 0u32, v673, v674, v675);
																	'l145: loop {
																		'b155: {
																			v705 = any(&v700);
																			if v705 {
																				v714 = clt_r(splat(v701 as u32), v697);
																				v715 = and_r(v700, v714);
																				v716 = any(&v715);
																				if v716 {
																					'b161: {
																						v719 = id129f117a1198b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v715, a0, v688, splat(v701 as u32));
																						v720 = ceq_r(v719, splat(4294967295u32 as u32));
																						v722 = orr_r(v720, cge_r(v719, v440));
																						v723 = v722;
																						v724 = bic_r(v715, v723);
																						v725 = any(&v724);
																						if v725 {
																							v728 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v724, a0, v696, v719);
																							v730 = bsl_r(v724, ceq_r(v728, R([vdupq_n_u32(0); 1])), v722);
																							v733 = v730;
																							break 'b161;
																						} else {
																							v733 = v722;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v734 = v733;
																						v735 = bic_r(v715, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = i13443f7b6afd5981(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v735, a0, a1, v39, v432, v719);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 1])), v733);
																							v743 = v740;
																							break 'b167;
																						} else {
																							v743 = v733;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v744 = v743;
																						v745 = bic_r(v715, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = i2a8d6c7ae7607dfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v745, a0, a1, v39, v719, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 1])), v743);
																							v753 = v750;
																							break 'b173;
																						} else {
																							v753 = v743;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v754 = v753;
																						v755 = and_r(v715, v754);
																						v756 = bic_r(v715, v755);
																						v757 = bic_r(v756, v702);
																						v758 = any(&v757);
																						if v758 {
																							v760 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v757, a0, a1, v719, v454, a3, a4, v703);
																							v761 = bsl_r(v757, v760, v703);
																							if a2 {
																								v770 = bsl_r(v757, v760, v704);
																								v771 = orr_r(v702, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b183;
																							} else {
																								(v764, v765, v766) = (v702, v761, v704);
																								break 'b183;
																							}
																						} else {
																							(v764, v765, v766) = (v702, v703, v704);
																							break 'b183;
																						}
																					}
																					v767 = bic_r(v715, v764);
																					v768 = any(&v767);
																					if v768 {
																						v774 = v701.wrapping_add(1u32);
																						(v700, v701, v702, v703, v704) = (v767, v774, v764, v765, v766);
																						continue 'l145;
																					} else {
																						(v707, v708, v709) = (v764, v765, v766);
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
																		v710 = bic_r(v684, v707);
																		v711 = bsl_r(v710, v696, v671);
																		(v670, v671, v672, v673, v674, v675) = (v710, v711, v696, v707, v708, v709);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v678 = bic_r(v640, v673);
														v679 = bsl_r(v678, v674, v675);
														v680 = orr_r(v673, v678);
														(v664, v665, v666) = (v680, v674, v679);
														break 'b136;
													}
												} else {
													(v664, v665, v666) = (v627, v564, v626);
													break 'b136;
												}
											}
											v667 = bic_r(v628, v664);
											v668 = any(&v667);
											if v668 {
												(v779, v780, v781, v782, v783) = (v667, 0u32, v664, v665, v666);
												'l144: loop {
													'b152: {
														v784 = any(&v779);
														if v784 {
															v793 = clt_r(splat(v780 as u32), v440);
															v794 = and_r(v779, v793);
															v795 = any(&v794);
															if v795 {
																'b160: {
																	v798 = i3876fcb971efe28d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v794, a0, v432, v780);
																	v799 = ceq_r(v798, R([vdupq_n_u32(0); 1]));
																	v800 = v799;
																	v801 = bic_r(v794, v800);
																	v802 = any(&v801);
																	if v802 {
																		v805 = i3876fcb971efe28d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v801, a0, v439, v780);
																		v806 = bsl_r(v801, v805, v799);
																		v809 = v806;
																		break 'b160;
																	} else {
																		v809 = v799;
																		break 'b160;
																	}
																}
																'b166: {
																	v810 = v809;
																	v811 = bic_r(v794, v810);
																	v812 = any(&v811);
																	if v812 {
																		v814 = i7278809ed0bf0d35(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v811, a0, a1, v39, v432, v780);
																		v816 = bsl_r(v811, ceq_r(v814, R([vdupq_n_u32(0); 1])), v809);
																		v819 = v816;
																		break 'b166;
																	} else {
																		v819 = v809;
																		break 'b166;
																	}
																}
																'b172: {
																	v820 = v819;
																	v821 = bic_r(v794, v820);
																	v822 = any(&v821);
																	if v822 {
																		v824 = i6c0eb694a5286312(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v821, a0, a1, v39, v780, (-1i64 as i32));
																		v826 = bsl_r(v821, ceq_r(v824, R([vdupq_n_u32(0); 1])), v819);
																		v829 = v826;
																		break 'b172;
																	} else {
																		v829 = v819;
																		break 'b172;
																	}
																}
																'b180: {
																	v830 = v829;
																	v831 = and_r(v794, v830);
																	v832 = bic_r(v794, v831);
																	v833 = bic_r(v832, v781);
																	v834 = any(&v833);
																	if v834 {
																		v836 = i890667c3d3ab504e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v833, a0, a1, splat(v780 as u32), v454, a3, a4, v782);
																		v837 = bsl_r(v833, v836, v782);
																		if a2 {
																			v846 = bsl_r(v833, v836, v783);
																			v847 = orr_r(v781, v833);
																			(v840, v841, v842) = (v847, v837, v846);
																			break 'b180;
																		} else {
																			(v840, v841, v842) = (v781, v837, v783);
																			break 'b180;
																		}
																	} else {
																		(v840, v841, v842) = (v781, v782, v783);
																		break 'b180;
																	}
																}
																v843 = bic_r(v794, v840);
																v844 = any(&v843);
																if v844 {
																	v850 = v780.wrapping_add(1u32);
																	(v779, v780, v781, v782, v783) = (v843, v850, v840, v841, v842);
																	continue 'l144;
																} else {
																	(v786, v787, v788) = (v840, v841, v842);
																	break 'b152;
																}
															} else {
																(v786, v787, v788) = (v781, v782, v783);
																break 'b152;
															}
														} else {
															(v786, v787, v788) = (v781, v782, v783);
															break 'b152;
														}
													}
													v789 = bic_r(v667, v786);
													v790 = bsl_r(v789, v787, v788);
													v59 = v790;
													break 'b5;
												}
											} else {
												v59 = v666;
												break 'b5;
											}
										}
									} else {
										v59 = v626;
										break 'b5;
									}
								} else {
									v59 = v565;
									break 'b5;
								}
							}
						} else {
							v59 = v475;
							break 'b5;
						}
					} else {
						v59 = v419;
						break 'b5;
					}
				} else {
					v59 = v330;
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

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685946552fbe5921(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 15] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685a4db45d455737(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v53: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v57: u32;
	let mut v62: R<1>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: bool;
	let mut v172: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: bool;
	let mut v164: u32;
	let mut v98: u32;
	let mut v108: bool;
	let mut v102: u32;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: bool;
	let mut v160: bool;
	let mut v161: R<1>;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v149: bool;
	let mut v153: bool;
	let mut v156: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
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
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53) = (v19, v10, v14, 0u32);
			'l11: loop {
				'b18: {
					v57 = (((a0.wrapping_add(((v50.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v57)) {
						(v67, v68, v69) = (0u32, v51, v52);
						'l17: loop {
							'b23: {
								v73 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
								v76 = (((a0.wrapping_add(((v73 as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 != 1u32)) {
									(v90, v91) = (v68, v69);
									break 'b23;
								} else {
									'b30: {
										v96 = (0u32 < v38);
										if v96 {
											v114 = true;
											break 'b30;
										} else {
											v114 = v96;
											break 'b30;
										}
									}
									'b40: {
										if v114 {
											v98 = 0u32;
											'l39: loop {
												'b45: {
													v102 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v98))));
													v105 = (((a0.wrapping_add(((v102 as u64))) as u64)) as *const u32).read_unaligned();
													v106 = (v105 == 2u32);
													if v106 {
														v121 = (((a0.wrapping_add(((v102.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v125 = (((a0.wrapping_add(((v73.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v126 = (v121 == v125);
														v129 = v126;
														break 'b45;
													} else {
														v129 = v106;
														break 'b45;
													}
												}
												'b48: {
													if v129 {
														v134 = (((a0.wrapping_add(((v102.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v138 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v134 == v138);
														v142 = v139;
														break 'b48;
													} else {
														v142 = v129;
														break 'b48;
													}
												}
												v143 = bic_r(v3, v68);
												v144 = any(&v143);
												if v144 {
													v146 = v98.wrapping_add(1u32);
													if v144 {
														'b55: {
															v149 = (v146 < v38);
															if v149 {
																v153 = if any(&v143) { ((!v142)) } else { v149 };
																v156 = v153;
																break 'b55;
															} else {
																v156 = v149;
																break 'b55;
															}
														}
														if v156 {
															v98 = v146;
															continue 'l39;
														} else {
															v108 = v142;
															break 'b40;
														}
													} else {
														v108 = v142;
														break 'b40;
													}
												} else {
													v108 = v142;
													break 'b40;
												}
											}
										} else {
											v108 = false;
											break 'b40;
										}
									}
									v109 = bic_r(v3, v68);
									if ((!v108)) {
										v160 = if any(&v109) { true } else { v69 };
										v161 = orr_r(v68, v109);
										(v90, v91) = (v161, v160);
										break 'b23;
									} else {
										(v90, v91) = (v68, v69);
										break 'b23;
									}
								}
							}
							v92 = bic_r(v3, v90);
							v93 = any(&v92);
							if v93 {
								v164 = v67.wrapping_add(1u32);
								if v93 {
									if ((v164 < v57)) {
										(v67, v68, v69) = (v164, v90, v91);
										continue 'l17;
									} else {
										(v79, v80) = (v90, v91);
										break 'b18;
									}
								} else {
									(v79, v80) = (v90, v91);
									break 'b18;
								}
							} else {
								(v79, v80) = (v90, v91);
								break 'b18;
							}
						}
					} else {
						(v79, v80) = (v51, v52);
						break 'b18;
					}
				}
				v84 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v57))));
				v85 = bic_r(v3, v79);
				v86 = any(&v85);
				if v86 {
					v172 = v53.wrapping_add(1u32);
					if v86 {
						if ((v172 < v18)) {
							(v50, v51, v52, v53) = (v84, v79, v80, v172);
							continue 'l11;
						} else {
							(v60, v61) = (v79, v80);
							break 'b12;
						}
					} else {
						(v60, v61) = (v79, v80);
						break 'b12;
					}
				} else {
					(v60, v61) = (v79, v80);
					break 'b12;
				}
			}
		} else {
			(v60, v61) = (v10, v14);
			break 'b12;
		}
	}
	v62 = bic_r(v3, v60);
	return (if any(&v62) { false } else { v61 });
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i688023ad3e59c61d(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v24: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v24 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = fla((cx.fp as u64).wrapping_add(14080), 352);
			v13 = fla((cx.fp as u64).wrapping_add(25344), 352);
			i67eb16087e84ac37(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v0, a0, splat(v8 as u32), 0u32, a1);
			v15 = fla((cx.fp as u64).wrapping_add(66560), 352);
			cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(66560), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(25344), &v0, 352);
			v18 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v0, v12);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = bic_r(v0, v20);
			v22 = any(&v21);
			if v22 {
				v26 = if5f2846e302d590b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, a0, v8, v18);
				v27 = fla((cx.fp as u64).wrapping_add(14080), 80);
				id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, a0, v26);
				v29 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v21, 80);
				v31 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, v27, v18, splat(1u32 as u32));
				v33 = bsl_r(v21, (lo::<1, 2>(v31)), splat(4294967295u32 as u32));
				v24 = v33;
				break 'b3;
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6885ec0d76c3a161(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v134: R<1>;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v224: u32;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v277: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v302: bool;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v443: u32;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v359: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v321: u32;
	let mut v324: R<2>;
	let mut v367: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v369: R<1>;
	let mut v371: u32;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v379: i32;
	let mut v383: R<1>;
	let mut v406: bool;
	let mut v402: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v549: R<1>;
	let mut v555: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v581: u32;
	let mut v397: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v582: bool;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v408: R<1>;
	let mut v411: R<2>;
	let mut v570: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v432: u32;
	let mut v595: R<2>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v601: u32;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v623: R<1>;
	let mut v625: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v637: u32;
	let mut v638: u64;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	let mut v655: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u32;
	v13 = k;
	v43 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v88 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v106 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(16u32) as u32), a28);
			v111 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v106, splat(v111 as u32));
			v113 = v112;
			v114 = bic_r(v13, v113);
			v115 = any(&v114);
			if v115 {
				'b8: {
					v118 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v119 = (v118 != 0u32);
					if v119 {
						v134 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v130 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v132 = bsl_r(v114, splat(if ((v130 != 0u32)) { u32::MAX } else { 0 }), splat(if v119 { u32::MAX } else { 0 }));
						v134 = v132;
						break 'b8;
					}
				}
				v135 = bsl_r(v114, v134, v112);
				v122 = v135;
				break 'b7;
			} else {
				v122 = v112;
				break 'b7;
			}
		}
		v123 = v122;
		v124 = and_r(v13, v123);
		v125 = bic_r(v13, v124);
		v126 = any(&v125);
		if v126 {
			v138 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v138);
			v141 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v141);
			v144 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v144);
			v147 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v147);
			v150 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v150);
			v153 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v125, v78, v153);
			v155 = v151.wrapping_add(324u64);
			v156 = (((v155 as u64)) as *const u32).read_unaligned();
			v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v106), splat(3u32 as u32))));
			v163 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v125, v160), 1);
			v166 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v167 = and_r(v125, v166);
			v168 = orr_r(v124, v167);
			v169 = bic_r(v125, v168);
			v170 = any(&v169);
			if v170 {
				v173 = (((v95 as u64)) as *const u32).read_unaligned();
				v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = i4597e5d80bf26aaa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v169, v139, v148, v151, v106, v173);
				v177 = ic6d621e58bf38cf0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v169, v139, v148, v151, v106, v173, v175);
				v178 = cne_r(v177, splat(4294967295u32 as u32));
				v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
				v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
				v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v187 = and_r(v169, v186);
				v188 = orr_r(v168, v187);
				v189 = bic_r(v169, v188);
				v190 = any(&v189);
				if v190 {
					'b19: {
						v193 = (((v155 as u64)) as *const u32).read_unaligned();
						v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v106), splat(0u32 as u32))));
						v200 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
						v201 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v189, v139, v200, v173);
						v202 = and_r(v163, splat(268435455u32 as u32));
						v203 = add_r(v201, splat(8u32 as u32));
						v206 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
						v207 = (cx.fp as u64).wrapping_add(23552);
						v208 = v92.wrapping_add(56u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v189, v78, v209);
						v211 = v92.wrapping_add(60u64);
						v212 = (((v211 as u64)) as *const u32).read_unaligned();
						v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v189, v78, v212);
						v214 = (cx.fp as u64).wrapping_add(25088);
						i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v189, v92, v210, v213, 5u32, v175, 2u32);
						v216 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 48);
						core::ptr::copy((v214 as u64) as *const u8, (v207 as u64) as *mut u8, 48);
						v220 = (((v214.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v222 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
						v224 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
						v230 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v227), 1);
						v231 = cne_r(v230, splat(0u32 as u32));
						v232 = i701481a6841ab081(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v189, v139, v148, v151, v106, v173);
						v234 = cne_r(v232, splat(4294967295u32 as u32));
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v239 = i721511b04cb7ba03(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v235, v78, v139, v142, v145, v148, v207, v151, v154, v106, v173, v175);
							v241 = ceq_r(v239, splat(4294967295u32 as u32));
							v242 = and_r(v235, v241);
							v243 = orr_r(v188, v242);
							v244 = bic_r(v235, v243);
							v245 = any(&v244);
							if v245 {
								'b25: {
									v252 = mul_r(splat(4u32 as u32), v239);
									v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
									v258 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v244, v255), 1);
									v259 = cat_w(v258, R([vdupq_n_u32(0); 1]));
									v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
									v265 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v244, v262), 1);
									v268 = add64(v259, sx64(v265));
									v269 = cne_r(v202, splat(268435455u32 as u32));
									v272 = and_r(v269, cne_r(v202, splat(268435454u32 as u32)));
									v273 = and_r(v244, v272);
									v274 = any(&v273);
									if v274 {
										v277 = add_r(splat(5u32 as u32), v177);
										v281 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v273, v277), 4);
										v282 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v273, v78, v281);
										(v300, v301) = (v273, 0u32);
										'l24: loop {
											'b36: {
												v302 = any(&v300);
												if v302 {
													v310 = clt_r(splat(v301 as u32), v206);
													v311 = and_r(v300, v310);
													v312 = any(&v311);
													if v312 {
														v315 = icfe3920ba766e8f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v78, v139, v142, v145, v148, v207, v151, v106, v201, v301);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v282, v202, splat(v301 as u32), v315);
														v317 = bic_r(v311, v243);
														v318 = any(&v317);
														if v318 {
															v321 = v301.wrapping_add(1u32);
															(v300, v301) = (v317, v321);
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
												v304 = bic_r(v273, v243);
												v305 = v231;
												v306 = and_r(v304, v305);
												v307 = any(&v306);
												if v307 {
													v324 = idee59682d5c28abb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v306, v78, v139, v148, v207, v151, v106);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v306, v282, v202, v206, v324);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v329 = eq64(v259, splat64((0i64 as i64) as u64));
											v330 = bic_r(v304, v329);
											v332 = bsl_r(v330, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v334 = lda_u64(add64(v282, splat64(600u64 as u64)), v304);
											v339 = add64(v282, add64(v334, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 1]))));
											v340 = v332;
											sta_u32(v339, v304, v340);
											if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v304, v282, v202, v340);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v287 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(3u32 as u32))));
								v290 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v244, v287), 1);
								v291 = eq64(v259, v268);
								v294 = orr_r(v291, ceq_r(v290, splat(268435455u32 as u32)));
								v295 = and_r(v244, v294);
								v296 = orr_r(v243, v295);
								v297 = bic_r(v244, v296);
								v298 = any(&v297);
								if v298 {
									'b45: {
										v344 = id2baf2ee94f974f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v297, v139, v148, v151, v106, v173);
										v345 = add_r(splat(5u32 as u32), v344);
										v349 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v297, v345), 4);
										v350 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v297, v78, v349);
										v352 = lt64s(splat64((0i64 as i64) as u64), v259);
										v353 = and_r(v297, v352);
										v354 = any(&v353);
										if v354 {
											(v365, v366) = (v353, 0u32);
											'l44: loop {
												'b58: {
													v367 = any(&v365);
													if v367 {
														v386 = clt_r(splat(v366 as u32), v206);
														v387 = and_r(v365, v386);
														v388 = any(&v387);
														if v388 {
															v391 = icfe3920ba766e8f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v387, v78, v139, v142, v145, v148, v207, v151, v106, v201, v366);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v387, v350, v290, splat(v366 as u32), v391);
															v393 = bic_r(v387, v296);
															v394 = any(&v393);
															if v394 {
																v397 = v366.wrapping_add(1u32);
																(v365, v366) = (v393, v397);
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
												v369 = bic_r(v353, v296);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v369, v350, v290, v206, v259);
												v371 = ((-1i64 as i32) as u32);
												v373 = lda_u64(add64(v350, splat64(600u64 as u64)), v369);
												v378 = add64(v350, add64(v373, cat_w(mul_r(splat(4u32 as u32), v290), R([vdupq_n_u32(0); 1]))));
												v379 = (v371 as i32);
												sta_u32(v378, v369, splat(v379 as u32));
												if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v369, v350, v290, splat(v379 as u32));
												v383 = bsl_r(v369, add_r(v290, splat(1u32 as u32)), v290);
												v359 = v383;
												break 'b45;
											}
										} else {
											v359 = v290;
											break 'b45;
										}
									}
									'b60: {
										v361 = lt64s(splat64((0i64 as i64) as u64), v268);
										v362 = and_r(v297, v361);
										v363 = any(&v362);
										if v363 {
											(v404, v405) = (v362, 0u32);
											'l59: loop {
												'b73: {
													v406 = any(&v404);
													if v406 {
														v421 = clt_r(splat(v405 as u32), v206);
														v422 = and_r(v404, v421);
														v423 = any(&v422);
														if v423 {
															v426 = icfe3920ba766e8f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v78, v139, v142, v145, v148, v207, v151, v106, v201, v405);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v350, v359, splat(v405 as u32), v426);
															v428 = bic_r(v422, v296);
															v429 = any(&v428);
															if v429 {
																v432 = v405.wrapping_add(1u32);
																(v404, v405) = (v428, v432);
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
												v408 = bic_r(v362, v296);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, v350, v359, v206, v268);
												v411 = lda_u64(add64(v350, splat64(600u64 as u64)), v408);
												sta_u32(add64(v350, add64(v411, cat_w(mul_r(splat(4u32 as u32), v359), R([vdupq_n_u32(0); 1])))), v408, splat((1i64 as i32) as u32));
												if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v408, v350, v359, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v402 = orr_r(v296, v297);
									v248 = v402;
									break 'b19;
								} else {
									v248 = v296;
									break 'b19;
								}
							} else {
								v248 = v243;
								break 'b19;
							}
						} else {
							v248 = v188;
							break 'b19;
						}
					}
					v249 = bic_r(v189, v248);
					v250 = any(&v249);
					if v250 {
						v436 = ceq_r(v202, splat(268435455u32 as u32));
						v437 = and_r(v249, v436);
						v438 = orr_r(v248, v437);
						v439 = bic_r(v249, v438);
						v440 = any(&v439);
						if v440 {
							'b39: {
								v443 = (((v155 as u64)) as *const u32).read_unaligned();
								v447 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v443 as u32), v106), splat(2u32 as u32))));
								v450 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v439, v447), 1);
								v452 = v450;
								v454 = and_r(v231, splat(if ((v220 != 0u32)) { u32::MAX } else { 0 }));
								v455 = v454;
								v456 = and_r(v439, v455);
								v457 = any(&v456);
								if v457 {
									v460 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v461 = ic6594d6d21b3634b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, v78, v139, v142, v145, v148, v207, v151, v106, v201, v460);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v464 = v452;
								v466 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v467 = and_r(v439, v466);
								v468 = any(&v467);
								if v468 {
									'b61: {
										v470 = (((v208 as u64)) as *const u32).read_unaligned();
										v471 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v78, v470);
										v472 = i5e17777df86aa8fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v78, v139, v142, v145, v148, v207, v151, v106, v201, v176);
										v473 = mul_r(splat(8u32 as u32), v202);
										v476 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(0u32 as u32))));
										{ let i = words1(v476); stj_u32(v467, v176, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(1u32 as u32))));
										{ let i = words1(v482); stj_u32(v467, v472, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(2u32 as u32))));
										{ let i = words1(v488); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(3u32 as u32))));
										{ let i = words1(v494); stj_u32(v467, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(4u32 as u32))));
										v502 = add64(splat64(v471 as u64), cat_w(v500, R([vdupq_n_u32(0); 1])));
										v503 = and_r(v467, v455);
										v504 = bic_r(v467, v455);
										v505 = any(&v503);
										if v505 {
											v512 = mul_r(splat(8u32 as u32), v176);
											v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
											v518 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v503, v515), 1);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v503, v521), 1);
											v525 = sub_r(v524, splat(1u32 as u32));
											v526 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v78 as u64); 16], &v503, 176);
											v528 = i85543aacc8b853a4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v518, v472);
											v529 = fla((cx.fp as u64).wrapping_add(39168), 80);
											ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v528);
											v531 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v503, 80);
											v533 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v529, v472, v525);
											v534 = lo::<1, 2>(v533);
											v537 = v534;
											break 'b61;
										} else {
											v537 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v500); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), v537), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(5u32 as u32))));
										v544 = add64(splat64(v471 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v542); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(6u32 as u32))));
										{ let i = words1(v549); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(7u32 as u32))));
										{ let i = words1(v555); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v505 {
											v560 = (((v211 as u64)) as *const u32).read_unaligned();
											v561 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v78, v560);
											v562 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v564 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ifa2261864f805794(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v78, v148, v207, v561, v177, v562, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v564, add_r(v202, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v570 = orr_r(v438, v467);
									v508 = v570;
									break 'b55;
								} else {
									v508 = v438;
									break 'b55;
								}
							}
							v509 = bic_r(v439, v508);
							v510 = any(&v509);
							if v510 {
								v572 = add_r(splat(5u32 as u32), v177);
								v576 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v509, v572), 4);
								v577 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v78, v576);
								(v580, v581) = (v509, 0u32);
								'l70: loop {
									'b81: {
										v582 = any(&v580);
										if v582 {
											v590 = clt_r(splat(v581 as u32), v206);
											v591 = and_r(v580, v590);
											v592 = any(&v591);
											if v592 {
												v595 = icfe3920ba766e8f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v78, v139, v142, v145, v148, v207, v151, v106, v201, v581);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v577, v202, splat(v581 as u32), v595);
												v597 = bic_r(v591, v508);
												v598 = any(&v597);
												if v598 {
													v601 = v581.wrapping_add(1u32);
													(v580, v581) = (v597, v601);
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
										v584 = v231;
										v585 = and_r(v509, v584);
										v586 = bic_r(v509, v584);
										v587 = any(&v585);
										if v587 {
											v604 = iea0f021105e72bd6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v585, v139, v148, v151, v106, v173, v175);
											v605 = idd7405aa1aedd516(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v585, v78, v139, v142, v145, v148, v207, v151, v154, v106, v201, v604, v173, v175);
											v608 = v605;
											break 'b86;
										} else {
											v608 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v609 = bsl_r(v586, splat(4294967295u32 as u32), v608);
										if v587 {
											v614 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v609), splat(2u32 as u32))));
											v617 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v585, v614), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v585, v577, v202, v206, cat_w(sub_r(splat(4294967295u32 as u32), v617), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v623 = v464;
										v625 = lda_u64(add64(v577, splat64(600u64 as u64)), v509);
										v630 = add64(v577, add64(v625, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 1]))));
										v631 = v623;
										sta_u32(v630, v509, v631);
										if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v509, v577, v202, v631);
										v634 = and_r(v509, v455);
										v635 = any(&v634);
										if v635 {
											v637 = (((v211 as u64)) as *const u32).read_unaligned();
											v638 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, v78, v637);
											v639 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v640 = i5e17777df86aa8fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, v78, v139, v142, v145, v148, v207, v151, v106, v201, v176);
											v641 = cne_r(v640, splat(4294967295u32 as u32));
											v642 = R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ifa2261864f805794(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, v78, v148, v207, v638, v177, v639, v206, v641, orr_r(v642, add_r(v202, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v650 = and_r(v454, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v651 = and_r(v509, v650);
									v652 = any(&v651);
									if v652 {
										v654 = (((v211 as u64)) as *const u32).read_unaligned();
										v655 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, v78, v654);
										v656 = (((v208 as u64)) as *const u32).read_unaligned();
										v657 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, v78, v656);
										v659 = (((v657.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i67226097cea2f6dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, splat64(v655 as u64), splat(v659 as u32), v177, v577, v202);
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

/// `wv_mode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68ac078c6159be8b(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i2995647d6f89e27c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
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
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i2995647d6f89e27c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 1]))));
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
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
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
							v140 = i2995647d6f89e27c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 1]))));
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
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v158);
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

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b3ddff28543154(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68ea4beb83a4aace(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32(add64(v21, cat_w(add_r(v23, splat(4u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v15);
			v29 = ia73a346bc4d24b1b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i5c399de5943d2f1a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), splat(a1 as u32), splat(a2 as u32));
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68f2be8fd6c6fb2f(cx: Cx) {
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
	i9c149c37b320a1d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690c1bacb3838e75(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = ic52a541b0b1835ca(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (cx.fp as u64).wrapping_add(6400);
			ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
			v10 = (cx.fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i43257d5cfa6273bf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6920af7e99f88e69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i692b3504e127026e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i594458d2de275cf7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i3297cc01b6503a67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = ib1bb1fedda376a65(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

