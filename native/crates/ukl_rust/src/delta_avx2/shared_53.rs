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
pub(super) unsafe fn ie5e88454f85c5aeb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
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
	let mut v483: u64;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v195: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v404: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v506: bool;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v575: bool;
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
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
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
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v651: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v675: R<2>;
	let mut v679: R<2>;
	let mut v687: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v633: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v701: bool;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v822: bool;
	let mut v723: R<2>;
	let mut v727: R<2>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v738: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v889: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v812: R<1>;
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
									v109 = i13b59e2274281aa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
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
									v147 = ifabf223aec1377e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v142, a0, v130);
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
							i494bc9ff17925f2e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
							v185 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v188 = i54e80325574f494a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v182);
							(v190, v191, v192, v193, v194) = (v137, v188, v136, splat(0u32 as u32), v135);
							'l47: loop {
								'b64: {
									v195 = any(&v190);
									if v195 {
										v204 = cne_r(v191, splat(4294967295u32 as u32));
										v205 = and_r(v190, v204);
										v206 = any(&v205);
										if v206 {
											'b76: {
												v209 = and_r(v205, v141);
												v210 = any(&v209);
												if v210 {
													'b84: {
														v213 = cge_r(v191, v151);
														v214 = v213;
														v215 = bic_r(v209, v214);
														v216 = any(&v215);
														if v216 {
															v226 = i71b4b4281fedf12e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v215, a0, v130, v191);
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
													break 'b76;
												} else {
													v219 = v122;
													break 'b76;
												}
											}
											'b95: {
												v220 = v219;
												v221 = and_r(v205, v220);
												v222 = bic_r(v205, v221);
												v223 = bic_r(v222, v192);
												v224 = any(&v223);
												if v224 {
													v234 = ia808fe95ab3fbbe9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, a1, v39, v81, v191);
													v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
													v237 = and_r(v223, v236);
													v238 = orr_r(v221, v237);
													v239 = bic_r(v223, v238);
													v240 = bic_r(v239, v192);
													v241 = any(&v240);
													if v241 {
														'b110: {
															v250 = cne_r(v153, splat(4294967295u32 as u32));
															v251 = v250;
															v252 = and_r(v240, v251);
															v253 = any(&v252);
															if v253 {
																v256 = lda_u64(v31, v252);
																v257 = idd78abf38574ac03(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v256, v83, v39, v153, v81, v191, v181);
																v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
																v262 = v259;
																break 'b110;
															} else {
																v262 = v250;
																break 'b110;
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
												v278 = i54e80325574f494a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, v182);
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
											v289 = i13b59e2274281aa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v284, a0, a1, v153, a2, a3, a4, v198);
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
							v346 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v326, a0, v345);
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
												v370 = i815801685fa4e007(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v366, a0, a1, v346, v350);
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
							v442 = ifabf223aec1377e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, a0, v434);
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
									'b59: {
										v481 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v482 = fla((cx.fp as u64).wrapping_add(23040), 352);
										v483 = (l64(a0)[first(&v471) & 7] as u64);
										v485 = eq64(a0, splat64(v483 as u64));
										v486 = bic_r(v471, v485);
										v487 = any(&v486);
										if v487 {
											i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, a0, v434);
											v491 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v471, 352);
											break 'b59;
										} else {
											i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, v483, v434);
											v495 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v471, 352);
											break 'b59;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v471, 352);
									v499 = i54e80325574f494a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, v481);
									(v501, v502, v503, v504, v505) = (v471, v499, v470, v332, v469);
									'l65: loop {
										'b81: {
											v506 = any(&v501);
											if v506 {
												v516 = cne_r(v502, splat(4294967295u32 as u32));
												v517 = and_r(v501, v516);
												v518 = any(&v517);
												if v518 {
													'b96: {
														v521 = ia808fe95ab3fbbe9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v517, a0, a1, v39, v434, v502);
														v522 = ceq_r(v521, R([vdupq_n_u32(0); 1]));
														v523 = v522;
														v524 = bic_r(v517, v523);
														v525 = any(&v524);
														if v525 {
															v528 = i6c9a209516d4aaac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v524, a0, a1, v39, v502, (-1i64 as i32));
															v530 = bsl_r(v524, ceq_r(v528, R([vdupq_n_u32(0); 1])), v522);
															v533 = v530;
															break 'b96;
														} else {
															v533 = v522;
															break 'b96;
														}
													}
													'b113: {
														v534 = v533;
														v535 = and_r(v517, v534);
														v536 = bic_r(v517, v535);
														v537 = bic_r(v536, v503);
														v538 = any(&v537);
														if v538 {
															v540 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v537, a0, a1, v502, v456, a3, a4, v504);
															v541 = bsl_r(v537, v540, v504);
															if a2 {
																v550 = bsl_r(v537, v540, v505);
																v551 = orr_r(v503, v537);
																(v544, v545, v546) = (v551, v541, v550);
																break 'b113;
															} else {
																(v544, v545, v546) = (v503, v541, v505);
																break 'b113;
															}
														} else {
															(v544, v545, v546) = (v503, v504, v505);
															break 'b113;
														}
													}
													v547 = bic_r(v517, v544);
													v548 = any(&v547);
													if v548 {
														v554 = i54e80325574f494a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v547, v481);
														v555 = bsl_r(v547, v554, v502);
														(v501, v502, v503, v504, v505) = (v547, v555, v544, v545, v546);
														continue 'l65;
													} else {
														(v508, v509, v510) = (v544, v545, v546);
														break 'b81;
													}
												} else {
													(v508, v509, v510) = (v503, v504, v505);
													break 'b81;
												}
											} else {
												(v508, v509, v510) = (v503, v504, v505);
												break 'b81;
											}
										}
										v511 = bic_r(v471, v508);
										v512 = bsl_r(v511, v509, v510);
										v513 = orr_r(v508, v511);
										(v475, v476, v477) = (v513, v509, v512);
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
							'b66: {
								v558 = v455;
								v559 = and_r(v478, v558);
								v560 = bic_r(v478, v558);
								v561 = any(&v559);
								if v561 {
									v564 = ifabf223aec1377e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v559, a0, v441);
									v567 = v564;
									break 'b66;
								} else {
									v567 = splat(v11 as u32);
									break 'b66;
								}
							}
							v568 = bsl_r(v560, v442, v567);
							(v570, v571, v572, v573, v574) = (v478, v442, v475, v476, v477);
							'l73: loop {
								'b92: {
									v575 = any(&v570);
									if v575 {
										v584 = clt_r(v571, v568);
										v585 = and_r(v570, v584);
										v586 = any(&v585);
										if v586 {
											'b107: {
												v589 = i71b4b4281fedf12e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v585, a0, v441, v571);
												v590 = ceq_r(v589, R([vdupq_n_u32(0); 1]));
												v591 = v590;
												v592 = bic_r(v585, v591);
												v593 = any(&v592);
												if v593 {
													v596 = ia808fe95ab3fbbe9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v592, a0, a1, v39, v441, v571);
													v598 = bsl_r(v592, ceq_r(v596, R([vdupq_n_u32(0); 1])), v590);
													v601 = v598;
													break 'b107;
												} else {
													v601 = v590;
													break 'b107;
												}
											}
											'b121: {
												v602 = v601;
												v603 = bic_r(v585, v602);
												v604 = any(&v603);
												if v604 {
													v606 = i6c9a209516d4aaac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v603, a0, a1, v39, v571, (1i64 as i32));
													v608 = bsl_r(v603, ceq_r(v606, R([vdupq_n_u32(0); 1])), v601);
													v611 = v608;
													break 'b121;
												} else {
													v611 = v601;
													break 'b121;
												}
											}
											'b133: {
												v612 = v611;
												v613 = and_r(v585, v612);
												v614 = bic_r(v585, v613);
												v615 = bic_r(v614, v572);
												v616 = any(&v615);
												if v616 {
													v618 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v615, a0, a1, v571, v454, a3, a4, v573);
													v619 = bsl_r(v615, v618, v573);
													if a2 {
														v628 = bsl_r(v615, v618, v574);
														v629 = orr_r(v572, v615);
														(v622, v623, v624) = (v629, v619, v628);
														break 'b133;
													} else {
														(v622, v623, v624) = (v572, v619, v574);
														break 'b133;
													}
												} else {
													(v622, v623, v624) = (v572, v573, v574);
													break 'b133;
												}
											}
											v625 = bic_r(v585, v622);
											v626 = any(&v625);
											if v626 {
												v633 = bsl_r(v625, add_r(v571, splat(1u32 as u32)), v571);
												(v570, v571, v572, v573, v574) = (v625, v633, v622, v623, v624);
												continue 'l73;
											} else {
												(v577, v578, v579) = (v622, v623, v624);
												break 'b92;
											}
										} else {
											(v577, v578, v579) = (v572, v573, v574);
											break 'b92;
										}
									} else {
										(v577, v578, v579) = (v572, v573, v574);
										break 'b92;
									}
								}
								v580 = bic_r(v478, v577);
								v581 = any(&v580);
								if v581 {
									v636 = ceq_r(v434, splat(4294967295u32 as u32));
									v639 = orr_r(v636, ceq_r(v457, R([vdupq_n_u32(0); 1])));
									v640 = and_r(v580, v639);
									v641 = bsl_r(v640, v578, v579);
									v642 = orr_r(v577, v640);
									v643 = bic_r(v580, v642);
									v644 = any(&v643);
									if v644 {
										(v649, v650) = (v643, v441);
										'l116: loop {
											'b130: {
												v651 = any(&v649);
												if v651 {
													v658 = cne_r(v650, splat(4294967295u32 as u32));
													v661 = and_r(v658, cne_r(v650, v434));
													v662 = and_r(v649, v661);
													v663 = any(&v662);
													if v663 {
														'b140: {
															v666 = fla((cx.fp as u64).wrapping_add(12032), 80);
															v667 = (l64(a0)[first(&v662) & 7] as u64);
															v669 = eq64(a0, splat64(v667 as u64));
															v670 = bic_r(v662, v669);
															v671 = any(&v670);
															if v671 {
																i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v662, a0, v650);
																v675 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v662, 80);
																break 'b140;
															} else {
																i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v662, v667, v650);
																v679 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v662, 80);
																break 'b140;
															}
														}
														v683 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v684 = bsl_r(v662, v683, v650);
														v685 = bic_r(v662, v642);
														(v649, v650) = (v685, v684);
														continue 'l116;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b142: {
												v654 = ceq_r(v650, v434);
												v655 = and_r(v643, v654);
												v656 = any(&v655);
												if v656 {
													v687 = bsl_r(v655, v441, v650);
													(v696, v697, v698, v699, v700) = (v655, v687, v642, v578, v641);
													'l141: loop {
														'b149: {
															v701 = any(&v696);
															if v701 {
																v708 = cne_r(v697, v434);
																v709 = and_r(v696, v708);
																v710 = any(&v709);
																if v710 {
																	'b155: {
																		v713 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v714 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		v715 = (l64(a0)[first(&v709) & 7] as u64);
																		v717 = eq64(a0, splat64(v715 as u64));
																		v718 = bic_r(v709, v717);
																		v719 = any(&v718);
																		if v719 {
																			i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v709, a0, v697);
																			v723 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v709, 80);
																			break 'b155;
																		} else {
																			i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v709, v715, v697);
																			v727 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v709, 80);
																			break 'b155;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v709, 80);
																	v731 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v709, v713);
																	(v733, v734, v735, v736, v737) = (v709, splat(0u32 as u32), v698, v699, v700);
																	'l159: loop {
																		'b167: {
																			v738 = any(&v733);
																			if v738 {
																				v749 = clt_r(v734, v731);
																				v750 = and_r(v733, v749);
																				v751 = any(&v750);
																				if v751 {
																					'b173: {
																						v754 = i7c1e28ca974fae1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v750, a0, v713, v734);
																						v755 = ceq_r(v754, splat(4294967295u32 as u32));
																						v757 = orr_r(v755, cge_r(v754, v442));
																						v758 = v757;
																						v759 = bic_r(v750, v758);
																						v760 = any(&v759);
																						if v760 {
																							v763 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v764 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v765 = i71b4b4281fedf12e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v759, a0, v764, v754);
																							v767 = bsl_r(v759, ceq_r(v765, R([vdupq_n_u32(0); 1])), v757);
																							v770 = v767;
																							break 'b173;
																						} else {
																							v770 = v757;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v771 = v770;
																						v772 = bic_r(v750, v771);
																						v773 = any(&v772);
																						if v773 {
																							v775 = ia808fe95ab3fbbe9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v772, a0, a1, v39, v434, v754);
																							v777 = bsl_r(v772, ceq_r(v775, R([vdupq_n_u32(0); 1])), v770);
																							v780 = v777;
																							break 'b179;
																						} else {
																							v780 = v770;
																							break 'b179;
																						}
																					}
																					'b187: {
																						v781 = v780;
																						v782 = bic_r(v750, v781);
																						v783 = any(&v782);
																						if v783 {
																							v785 = i6c9a209516d4aaac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, a0, a1, v39, v754, (-1i64 as i32));
																							v787 = bsl_r(v782, ceq_r(v785, R([vdupq_n_u32(0); 1])), v780);
																							v790 = v787;
																							break 'b187;
																						} else {
																							v790 = v780;
																							break 'b187;
																						}
																					}
																					'b194: {
																						v791 = v790;
																						v792 = and_r(v750, v791);
																						v793 = bic_r(v750, v792);
																						v794 = bic_r(v793, v735);
																						v795 = any(&v794);
																						if v795 {
																							v797 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v794, a0, a1, v754, v456, a3, a4, v736);
																							v798 = bsl_r(v794, v797, v736);
																							if a2 {
																								v807 = bsl_r(v794, v797, v737);
																								v808 = orr_r(v735, v794);
																								(v801, v802, v803) = (v808, v798, v807);
																								break 'b194;
																							} else {
																								(v801, v802, v803) = (v735, v798, v737);
																								break 'b194;
																							}
																						} else {
																							(v801, v802, v803) = (v735, v736, v737);
																							break 'b194;
																						}
																					}
																					v804 = bic_r(v750, v801);
																					v805 = any(&v804);
																					if v805 {
																						v812 = bsl_r(v804, add_r(v734, splat(1u32 as u32)), v734);
																						(v733, v734, v735, v736, v737) = (v804, v812, v801, v802, v803);
																						continue 'l159;
																					} else {
																						(v740, v741, v742) = (v801, v802, v803);
																						break 'b167;
																					}
																				} else {
																					(v740, v741, v742) = (v735, v736, v737);
																					break 'b167;
																				}
																			} else {
																				(v740, v741, v742) = (v735, v736, v737);
																				break 'b167;
																			}
																		}
																		v743 = bic_r(v709, v740);
																		v744 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v745 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v746 = bsl_r(v743, v745, v697);
																		(v696, v697, v698, v699, v700) = (v743, v746, v740, v741, v742);
																		continue 'l141;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v703 = bic_r(v655, v698);
														v704 = bsl_r(v703, v699, v700);
														v705 = orr_r(v698, v703);
														(v690, v691, v692) = (v705, v699, v704);
														break 'b142;
													}
												} else {
													(v690, v691, v692) = (v642, v578, v641);
													break 'b142;
												}
											}
											v693 = bic_r(v643, v690);
											v694 = any(&v693);
											if v694 {
												(v817, v818, v819, v820, v821) = (v693, splat(0u32 as u32), v690, v691, v692);
												'l150: loop {
													'b158: {
														v822 = any(&v817);
														if v822 {
															v831 = clt_r(v818, v442);
															v832 = and_r(v817, v831);
															v833 = any(&v832);
															if v833 {
																'b164: {
																	v836 = i71b4b4281fedf12e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v832, a0, v434, v818);
																	v837 = ceq_r(v836, R([vdupq_n_u32(0); 1]));
																	v838 = v837;
																	v839 = bic_r(v832, v838);
																	v840 = any(&v839);
																	if v840 {
																		v843 = i71b4b4281fedf12e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v839, a0, v441, v818);
																		v844 = bsl_r(v839, v843, v837);
																		v847 = v844;
																		break 'b164;
																	} else {
																		v847 = v837;
																		break 'b164;
																	}
																}
																'b172: {
																	v848 = v847;
																	v849 = bic_r(v832, v848);
																	v850 = any(&v849);
																	if v850 {
																		v852 = ia808fe95ab3fbbe9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v849, a0, a1, v39, v434, v818);
																		v854 = bsl_r(v849, ceq_r(v852, R([vdupq_n_u32(0); 1])), v847);
																		v857 = v854;
																		break 'b172;
																	} else {
																		v857 = v847;
																		break 'b172;
																	}
																}
																'b178: {
																	v858 = v857;
																	v859 = bic_r(v832, v858);
																	v860 = any(&v859);
																	if v860 {
																		v862 = i6c9a209516d4aaac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v859, a0, a1, v39, v818, (-1i64 as i32));
																		v864 = bsl_r(v859, ceq_r(v862, R([vdupq_n_u32(0); 1])), v857);
																		v867 = v864;
																		break 'b178;
																	} else {
																		v867 = v857;
																		break 'b178;
																	}
																}
																'b186: {
																	v868 = v867;
																	v869 = and_r(v832, v868);
																	v870 = bic_r(v832, v869);
																	v871 = bic_r(v870, v819);
																	v872 = any(&v871);
																	if v872 {
																		v874 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v871, a0, a1, v818, v456, a3, a4, v820);
																		v875 = bsl_r(v871, v874, v820);
																		if a2 {
																			v884 = bsl_r(v871, v874, v821);
																			v885 = orr_r(v819, v871);
																			(v878, v879, v880) = (v885, v875, v884);
																			break 'b186;
																		} else {
																			(v878, v879, v880) = (v819, v875, v821);
																			break 'b186;
																		}
																	} else {
																		(v878, v879, v880) = (v819, v820, v821);
																		break 'b186;
																	}
																}
																v881 = bic_r(v832, v878);
																v882 = any(&v881);
																if v882 {
																	v889 = bsl_r(v881, add_r(v818, splat(1u32 as u32)), v818);
																	(v817, v818, v819, v820, v821) = (v881, v889, v878, v879, v880);
																	continue 'l150;
																} else {
																	(v824, v825, v826) = (v878, v879, v880);
																	break 'b158;
																}
															} else {
																(v824, v825, v826) = (v819, v820, v821);
																break 'b158;
															}
														} else {
															(v824, v825, v826) = (v819, v820, v821);
															break 'b158;
														}
													}
													v827 = bic_r(v693, v824);
													v828 = bsl_r(v827, v825, v826);
													v59 = v828;
													break 'b5;
												}
											} else {
												v59 = v692;
												break 'b5;
											}
										}
									} else {
										v59 = v641;
										break 'b5;
									}
								} else {
									v59 = v579;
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

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6096ae4ad0b0da5(cx: Cx) {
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
	i87e45765ed7a33fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64cf146254730ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v35: u64;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(20748);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6792968442ec9ff(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v16: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v44: R<1>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(v12, a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v40 = bsl_w(v31, orr_r(v13, shlv64(v35, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v32 {
						v44 = bsl_r(v31, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v31, v44, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 7] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				iac5b4383e2424b67(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v48 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			} else {
				i8b69ee7fb546ed2b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v52 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			}
		}
		v55 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6aecee6f11296cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v59: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(25088);
			i1b42547e9d6676bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v8, v26);
			v37 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 280);
			v39 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 280);
			v41 = (cx.fp as u64).wrapping_add(34828);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (cx.fp as u64).wrapping_add(34840);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = v42.wrapping_mul(v44);
			v46 = (cx.fp as u64).wrapping_add(34832);
			v47 = (((v46 as u64)) as *const u32).read_unaligned();
			v48 = (cx.fp as u64).wrapping_add(34844);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v47.wrapping_mul(v49));
			v52 = (cx.fp as u64).wrapping_add(34836);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(34848);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v57 = v51.wrapping_add(v53.wrapping_mul(v55));
			v59 = v57;
			break 'b3;
		}
	}
	return v59;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6b1c7663f0e9c04(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v162: R<1>;
	v7 = k;
	v28 = fla((cx.fp as u64).wrapping_add(3584), 472);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v7, 472);
	v30 = fla((cx.fp as u64).wrapping_add(3804), 472);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v32 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v33 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v34 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v39);
			v49 = fla((cx.fp as u64).wrapping_add(3588), 472);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 472);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
					v58 = bsl_r(v53, { let w0 = words1(v48); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v65 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v59), 1);
					v69 = lo::<1, 2>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v71 = add_r(v69, mul_r(splat(4u32 as u32), v34));
					v73 = add64(splat64(a0 as u64), cat_w(v71, R([vdupq_n_u32(0); 1])));
					v74 = fla((cx.fp as u64).wrapping_add(3808), 472);
					v75 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
					{ let i = words1(v71); stj_u32(v53, add_r(v75, v58), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v78 = add_r(v42, splat(72u32 as u32));
					v79 = add_r(v78, splat(4u32 as u32));
					v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v79), 1);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v85, v78), 1);
						v104 = add64(splat64(a0 as u64), cat_w((lo::<1, 2>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 1])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 1]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = ied751d704483ef97(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v122 = add_r(v121, splat(4u32 as u32));
					v125 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v122), 1);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v141 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v133, v121), 1);
						v145 = lo::<1, 2>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v148 = add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6))))));
						v150 = add64(splat64(a0 as u64), cat_w(v148, R([vdupq_n_u32(0); 1])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = ieed2305f0b673ef0(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v133, v151, v58, v157);
						{ let i = words1(v148); stj_u64(v133, v158, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((cx.fp as u64).wrapping_add(21248), 472);
			cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(3584), &v90, 472);
			v166 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v164, v32);
			v167 = add_r(v166, splat(4u32 as u32));
			v170 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v167), 1);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v185 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v179), 1);
				v189 = lo::<1, 2>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v191 = add_r(v189, v190);
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = fla((cx.fp as u64).wrapping_add(3808), 472);
				v195 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
				v196 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
				{ let i = words1(v191); stj_u32(v175, add_r(v195, bsl_r(v175, { let w0 = words1(v48); let w1 = words1(v196); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v205 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v200), 1);
				v210 = add_r((lo::<1, 2>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190);
				v212 = add64(splat64(a0 as u64), cat_w(v210, R([vdupq_n_u32(0); 1])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 1]))), v175);
				v222 = lo::<1, 2>(shr64(v220, (32u64 as u32) % 64));
				{ let i = words1(v210); stj_u32(v175, and_r(v222, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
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

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie744c8365dc9d714(cx: Cx) {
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
	iad1ecc13648ed004(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie758fe2f07e1490c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v43: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v113: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = i06a683d19d4d7ab9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<1, 2>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v51); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							v88 = and_r(clt_r(v77, splat(v19 as u32)), v78);
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v94 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, v20, sub_r(v60, splat(1u32 as u32)), v77);
								v95 = i8913795e711bb474(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, a1, a2, v77);
								v97 = bsl_r(v89, eq64(v94, v95), v78);
								v98 = bic_r(v89, v65);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78) = (v98, v103, v97);
									continue 'l14;
								} else {
									v81 = v97;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v106 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v107 = bsl_r(v83, v106, v64);
						v108 = orr_r(v65, v83);
						(v71, v72) = (v108, v107);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v113 = bsl_r(v73, and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32)), v52);
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v113, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7782a4c60a56732(cx: Cx) {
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
	i34a007fdbfcf49c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7afee009dbfb293(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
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
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7cdf49ead116a37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i3b23b8233d50ec74(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i34f41e073d7fbb5f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8171306aa4b8b4e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: u32;
	'b5: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i992161e2b8aa0bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
				v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
				v28 = (l64(a0)[first(&v23) & 7] as u64);
				v30 = eq64(a0, splat64(v28 as u64));
				v31 = bic_r(v23, v30);
				v32 = any(&v31);
				if v32 {
					i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
					v41 = fla((cx.fp as u64).wrapping_add(27648), 80);
					cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
					break 'b6;
				} else {
					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v28, v26);
					v45 = fla((cx.fp as u64).wrapping_add(27648), 80);
					cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
					break 'b6;
				}
			}
			v48 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, a4, v20);
			(v35, v36) = (v23, v48);
			break 'b5;
		} else {
			(v35, v36) = (v9, splat64(v10 as u64));
			break 'b5;
		}
	}
	'b11: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			'b13: {
				if v38 {
					(v54, v55) = (0u32, splat64(v10 as u64));
					'l12: loop {
						'b18: {
							v56 = fla((cx.fp as u64).wrapping_add(7168), 32);
							v58 = ((v54 as u64)).wrapping_mul(8u64);
							v59 = add64(v56, splat64(v58 as u64));
							v60 = 11u32.wrapping_add(v54);
							v61 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, a0, a3, a4);
							v62 = fla((cx.fp as u64).wrapping_add(15616), 80);
							v63 = (l64(a0)[first(&v37) & 7] as u64);
							v65 = eq64(a0, splat64(v63 as u64));
							v66 = bic_r(v37, v65);
							v67 = any(&v66);
							if v67 {
								i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, a0, v61);
								v90 = fla((cx.fp as u64).wrapping_add(27648), 80);
								cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v37, 80);
								break 'b18;
							} else {
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, v63, v61);
								v94 = fla((cx.fp as u64).wrapping_add(27648), 80);
								cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v37, 80);
								break 'b18;
							}
						}
						v97 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, v62, a4, splat(v60 as u32));
						v98 = bsl_w(v37, v97, v55);
						{ let i = words1(iota(0)); stj_u64(v37, v98, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v38 {
							v101 = v54.wrapping_add(1u32);
							if v38 {
								if ((v101 < 4u32)) {
									(v54, v55) = (v101, v98);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			v75 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v76 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v77 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v78 = iea7ec0832ca2b4a2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v37, a0, v75, v76, v77);
			v80 = ceq_r(v78, R([vdupq_n_u32(0); 1]));
			v81 = and_r(v37, v80);
			v82 = bsl_w(v81, splat64((0i64 as i64) as u64), v36);
			v83 = orr_r(v35, v81);
			v84 = bic_r(v37, v83);
			v85 = any(&v84);
			if v85 {
				v109 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v110 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v84, a0, v109);
				v111 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v112 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v116 = lda_u32(add64(v110, cat_w(add_r(v112, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v84);
				v118 = bsl_w(v84, cat_w(v116, R([vdupq_n_u32(0); 1])), v82);
				v52 = v118;
				break 'b11;
			} else {
				v52 = v82;
				break 'b11;
			}
		} else {
			v52 = v36;
			break 'b11;
		}
	}
	return v52;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82015b56718b263(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v23: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v58: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v257: u64;
	let mut v260: u64;
	let mut v263: u64;
	let mut v268: u32;
	let mut v276: u32;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v300: u32;
	let mut v308: u32;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v322: u64;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v328: R<1>;
	let mut v330: R<1>;
	v14 = k;
	v23 = 0u32;
	v41 = add64(a0, splat64(184u64 as u64));
	v42 = lda_u64(v41, v14);
	v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v14);
	v45 = lda_u64(a1, v14);
	v47 = lda_u32(add64(v45, splat64(0u64 as u64)), v14);
	v48 = lda_u64(a1, v14);
	v50 = lda_u32(add64(v48, splat64(4u64 as u64)), v14);
	v51 = sub_r(v47, v50);
	(v53, v54, v55) = (v14, splat(0u32 as u32), splat(v23 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v53);
			if v56 {
				v100 = clt_r(v54, v44);
				v101 = and_r(v53, v100);
				v102 = any(&v101);
				if v102 {
					v105 = fla((cx.fp as u64).wrapping_add(13824), 64);
					v108 = add64(v105, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v109 = lda_u64(v41, v101);
					v113 = lda_u8(add64(v109, cat_w(add_r(splat(32u32 as u32), v54), R([vdupq_n_u32(0); 1]))), v101);
					v116 = ceq_r(v113, splat(1u32 as u32));
					v117 = and_r(v101, v116);
					v118 = bic_r(v101, v116);
					v120 = bsl_r(v118, splat(65540u32 as u32), bsl_r(v117, splat(8u32 as u32), v55));
					sta_u32(v108, v101, v120);
					if v102 {
						v125 = bsl_r(v101, add_r(v54, splat(1u32 as u32)), v54);
						(v53, v54, v55) = (v101, v125, v120);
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
		v58 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::write_bytes((v58 as u64) as *mut u8, 0, 24);
		(((v58 as u64)) as *mut u32).write_unaligned(65540u32);
		v61 = (cx.fp as u64).wrapping_add(15876);
		(((v61 as u64)) as *mut u32).write_unaligned(8u32);
		v63 = (cx.fp as u64).wrapping_add(15880);
		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
		v65 = (cx.fp as u64).wrapping_add(15884);
		(((v65 as u64)) as *mut u32).write_unaligned(4u32);
		v67 = (cx.fp as u64).wrapping_add(15888);
		(((v67 as u64)) as *mut u32).write_unaligned(4u32);
		v69 = (cx.fp as u64).wrapping_add(15892);
		(((v69 as u64)) as *mut u32).write_unaligned(4u32);
		v71 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::write_bytes((v71 as u64) as *mut u8, 0, 8);
		(((v71 as u64)) as *mut u32).write_unaligned(65540u32);
		v74 = (cx.fp as u64).wrapping_add(16644);
		(((v74 as u64)) as *mut u32).write_unaligned(4u32);
		v76 = fla((cx.fp as u64).wrapping_add(13824), 64);
		v77 = lda_u64(v41, v14);
		v79 = lda_u8(add64(v77, splat64(48u64 as u64)), v14);
		v80 = v79;
		v81 = (words1(v44)[first(&v14) & 7] as u32);
		v82 = (words1(v80)[first(&v14) & 7] as u32);
		v83 = (words1(v50)[first(&v14) & 7] as u32);
		v84 = i74edd53f0bf1079e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v76, v81, v82, v83);
		v85 = (words1(v47)[first(&v14) & 7] as u32);
		v86 = i98758556fbc81794(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v58, 6u32, 0u32, v85);
		v87 = (words1(v51)[first(&v14) & 7] as u32);
		v88 = i98758556fbc81794(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v71, 2u32, 0u32, v87);
		v89 = ceq_r(v84, splat(4294967295u32 as u32));
		v91 = orr_r(v89, ceq_r(v86, splat(4294967295u32 as u32)));
		v94 = orr_r(v91, ceq_r(v88, splat(4294967295u32 as u32)));
		v95 = and_r(v14, v94);
		v96 = bic_r(v14, v95);
		v97 = any(&v96);
		if v97 {
			'b15: {
				v128 = add64(a0, splat64(200u64 as u64));
				v129 = lda_u32(v128, v96);
				v131 = cne_r(v129, splat(4294967295u32 as u32));
				v132 = and_r(v96, v131);
				v133 = any(&v132);
				if v133 {
					'b16: {
						v136 = fla((cx.fp as u64).wrapping_add(17664), 80);
						v137 = lda_u32(v128, v132);
						v138 = fla((cx.fp as u64).wrapping_add(20224), 80);
						v139 = (l64(a0)[first(&v132) & 7] as u64);
						v141 = eq64(a0, splat64(v139 as u64));
						v142 = bic_r(v132, v141);
						v143 = any(&v142);
						if v143 {
							i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v132, a0, v137);
							v159 = fla((cx.fp as u64).wrapping_add(34304), 80);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v132, 80);
							break 'b16;
						} else {
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v132, v139, v137);
							v163 = fla((cx.fp as u64).wrapping_add(34304), 80);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v132, 80);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(20224), &v132, 80);
					v167 = lda_u32(v128, v132);
					v168 = lda_u32(v128, v132);
					v169 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v132, a0, v168);
					v171 = lda_u64(add64(v169, splat64(336u64 as u64)), v132);
					v172 = lo::<1, 2>(v171);
					v173 = fla((cx.fp as u64).wrapping_add(17712), 80);
					v174 = ld_u32(((cx.fp as u64).wrapping_add(17712)) as *const u8, iota(0), 80);
					v175 = add_r(v84, splat(8u32 as u32));
					{ let i = words1(v175); stj_u32(v132, v174, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v179 = add_r(v84, splat(208u32 as u32));
					{ let i = words1(v179); stj_u32(v132, v167, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v183 = add_r(v84, splat(144u32 as u32));
					v185 = add64(splat64(a2 as u64), cat_w(v183, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v183); stj_u64(v132, cat_w(v172, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v188 = add_r(v84, splat(4u32 as u32));
					v190 = add64(splat64(a2 as u64), cat_w(v188, R([vdupq_n_u32(0); 1])));
					v191 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v132, v188), 1);
					{ let i = words1(v188); stj_u32(v132, orr_r(v191, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v146 = fla((cx.fp as u64).wrapping_add(17664), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a0);
				v148 = fla((cx.fp as u64).wrapping_add(40960), 216);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(40960), &v96, 216);
				v150 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 216);
				v151 = (((cx.fp as u64).wrapping_add(17664).wrapping_add(first(&v96) as u64 * 216)) as *const u32).read_unaligned();
				v152 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a2, a5, 1u32, v84, v151, true);
				v153 = ceq_r(v152, R([vdupq_n_u32(0); 1]));
				v154 = v153;
				v155 = bic_r(v96, v154);
				v156 = any(&v155);
				if v156 {
					v195 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v155, a2, a5, 1u32, v86, 0u32, false);
					v197 = bsl_r(v155, ceq_r(v195, R([vdupq_n_u32(0); 1])), v153);
					v200 = v197;
					break 'b19;
				} else {
					v200 = v153;
					break 'b19;
				}
			}
			'b22: {
				v201 = v200;
				v202 = bic_r(v96, v201);
				v203 = any(&v202);
				if v203 {
					v205 = ib48b9aef8a6e4c15(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v202, a2, a5, 1u32, v88, 0u32, false);
					v207 = bsl_r(v202, ceq_r(v205, R([vdupq_n_u32(0); 1])), v200);
					v210 = v207;
					break 'b22;
				} else {
					v210 = v200;
					break 'b22;
				}
			}
			v211 = v210;
			v212 = and_r(v96, v211);
			v213 = orr_r(v95, v212);
			v214 = bic_r(v96, v213);
			v215 = any(&v214);
			if v215 {
				'b27: {
					v217 = lda_u64(v41, v214);
					v219 = lda_u32(add64(v217, splat64(12u64 as u64)), v214);
					v220 = cne_r(v219, splat(0u32 as u32));
					v221 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
					v222 = v221;
					v223 = and_r(v214, v222);
					v224 = any(&v223);
					if v224 {
						v227 = (words1(v50)[first(&v223) & 7] as u32);
						v228 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v223, a2, a5, 1u32, v84, v227);
						v230 = bsl_r(v223, ceq_r(v228, R([vdupq_n_u32(0); 1])), v221);
						v233 = v230;
						break 'b27;
					} else {
						v233 = v221;
						break 'b27;
					}
				}
				'b30: {
					v234 = v233;
					v235 = bic_r(v214, v234);
					v236 = any(&v235);
					if v236 {
						v238 = (words1(v51)[first(&v235) & 7] as u32);
						v239 = i227da738488c83bd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v235, a2, a5, 1u32, v88, v238);
						v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 1])), v233);
						v244 = v241;
						break 'b30;
					} else {
						v244 = v233;
						break 'b30;
					}
				}
				v245 = v244;
				v246 = and_r(v214, v245);
				v247 = orr_r(v213, v246);
				v248 = bic_r(v214, v247);
				v249 = any(&v248);
				if v249 {
					'b36: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v257 = a2.wrapping_add(336u64);
						(((v257 as u64)) as *mut u64).write_unaligned((l64(cat_w(v84, R([vdupq_n_u32(0); 1])))[last(&v248)] as u64));
						v260 = a2.wrapping_add(344u64);
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v86, R([vdupq_n_u32(0); 1])))[last(&v248)] as u64));
						v263 = a2.wrapping_add(352u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v88, R([vdupq_n_u32(0); 1])))[last(&v248)] as u64));
						if v249 {
							v268 = 360u32;
							'l35: loop {
								(((a2.wrapping_add(((v268 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v249 {
									v276 = v268.wrapping_add(4u32);
									if v249 {
										if ((v276 < 432u32)) {
											v268 = v276;
											continue 'l35;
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
						} else {
							break 'b36;
						}
					}
					'b44: {
						if v249 {
							v284 = 0u32;
							'l43: loop {
								v287 = a2.wrapping_add(((432u32.wrapping_add(v284) as u64)));
								v288 = lda_u64(v41, v248);
								v291 = lda_u32(add64(v288, splat64(((v284 as u64)) as u64)), v248);
								(((v287 as u64)) as *mut u32).write_unaligned((words1(v291)[last(&v248)] as u32));
								if v249 {
									v300 = v284.wrapping_add(4u32);
									if v249 {
										if ((v300 < 128u32)) {
											v284 = v300;
											continue 'l43;
										} else {
											break 'b44;
										}
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
						} else {
							break 'b44;
						}
					}
					'b55: {
						v294 = v220;
						v295 = and_r(v248, v294);
						v296 = any(&v295);
						if v296 {
							v308 = (words1(v50)[first(&v295) & 7] as u32);
							v309 = i727fe1b97709c62b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v295, a0, a2, v308, a5);
							v311 = ceq_r(v309, splat(4294967295u32 as u32));
							v312 = and_r(v295, v311);
							v313 = orr_r(v247, v312);
							v314 = bic_r(v295, v313);
							v315 = any(&v314);
							if v315 {
								v322 = a2.wrapping_add(392u64);
								(((v322 as u64)) as *mut u64).write_unaligned((l64(cat_w(v309, R([vdupq_n_u32(0); 1])))[last(&v314)] as u64));
								v318 = v313;
								break 'b55;
							} else {
								v318 = v313;
								break 'b55;
							}
						} else {
							v318 = v247;
							break 'b55;
						}
					}
					v319 = bic_r(v248, v318);
					v320 = any(&v319);
					if v320 {
						v328 = lda_u32(add64(a3, splat64(32u64 as u64)), v319);
						v330 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v319, a5, a4, cat_w(v328, R([vdupq_n_u32(0); 1])));
						return ;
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

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8342db9f1b12f36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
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
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			ic2a0b31d51abf091(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v142, v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			i9a8b699c8f07f9d8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v120, v126, v139, v77, a30, a31, a28);
			return ;
		}
	}
}

