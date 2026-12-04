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
pub(super) unsafe fn ifce5528d383ca9aa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v283: u64;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v335: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v350: u64;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v355: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v182: bool;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v478: bool;
	let mut v530: u64;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v367: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v391: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v548: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v566: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v630: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v655: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v669: bool;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v612: R<1>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v785: bool;
	let mut v695: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v803: R<1>;
	let mut v715: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v858: R<1>;
	let mut v775: R<1>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i68ce97a30c8804fe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i63cc8193cf5ed31f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v12 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v126 = and_r(v116, ceq_r(v123, splat(4294967295u32 as u32)));
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b29: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v135, a0, v123);
									v143 = v140;
									break 'b29;
								} else {
									v143 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v144 = bsl_r(v136, splat(0u32 as u32), v143);
								v145 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v33, v79, v44);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v130, v150);
								v152 = any(&v151);
								if v152 {
									v154 = (((v68 as u64)) as *const u32).read_unaligned();
									v161 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v151, splat(if ((((v161 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v149);
									v167 = v164;
									break 'b41;
								} else {
									v167 = v149;
									break 'b41;
								}
							}
							v168 = fla(cx.fp as u64 + 12288, 368);
							v169 = fla(cx.fp as u64 + 24064, 368);
							iedc581251d5ceedd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, a0, a1, v44, v78);
							v171 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v130, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v130, 368);
							ie8b2a6866d850d92(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, splat64(a0 as u64), v168, v44, v145);
							v175 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v168);
							(v177, v178, v179, v180, v181) = (v130, v175, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b62: {
									v182 = any(&v177);
									if v182 {
										v191 = cne_r(v178, splat(4294967295u32 as u32));
										v192 = and_r(v177, v191);
										v193 = any(&v192);
										if v193 {
											'b81: {
												v196 = and_r(v192, v134);
												v197 = any(&v196);
												if v197 {
													'b87: {
														v200 = cge_r(v178, v144);
														v201 = v200;
														v202 = bic_r(v196, v201);
														v203 = any(&v202);
														if v203 {
															v213 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v202, a0, v123, v178);
															v215 = bsl_r(v202, ceq_r(v213, R([vdupq_n_u32(0); 1])), v200);
															v218 = v215;
															break 'b87;
														} else {
															v218 = v200;
															break 'b87;
														}
													}
													v219 = bsl_r(v196, v218, v116);
													v206 = v219;
													break 'b81;
												} else {
													v206 = v116;
													break 'b81;
												}
											}
											'b98: {
												v207 = v206;
												v208 = and_r(v192, v207);
												v209 = bic_r(v192, v208);
												v210 = bic_r(v209, v179);
												v211 = any(&v210);
												if v211 {
													v221 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, a0, a1, v44, v78, v178);
													v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
													v224 = and_r(v210, v223);
													v225 = orr_r(v208, v224);
													v226 = bic_r(v210, v225);
													v227 = bic_r(v226, v179);
													v228 = any(&v227);
													if v228 {
														'b115: {
															v237 = cne_r(v145, splat(4294967295u32 as u32));
															v238 = v237;
															v239 = and_r(v227, v238);
															v240 = any(&v239);
															if v240 {
																v243 = i4522e4565768779d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v239, a0, v33, v79, v44, v145, v78, v178, v167);
																v245 = bsl_r(v239, ceq_r(v243, R([vdupq_n_u32(0); 1])), v237);
																v248 = v245;
																break 'b115;
															} else {
																v248 = v237;
																break 'b115;
															}
														}
														v249 = v248;
														v250 = and_r(v227, v249);
														v251 = orr_r(v225, v250);
														v252 = bic_r(v227, v251);
														v253 = bic_r(v252, v179);
														v254 = any(&v253);
														if v254 {
															v256 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v253, splat64(a0 as u64), a1, v178, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v180);
															v257 = bsl_r(v253, v256, v180);
															if a2 {
																v260 = bsl_r(v253, v256, v181);
																v261 = orr_r(v179, v253);
																(v231, v232, v233) = (v261, v257, v260);
																break 'b98;
															} else {
																(v231, v232, v233) = (v179, v257, v181);
																break 'b98;
															}
														} else {
															(v231, v232, v233) = (v179, v180, v181);
															break 'b98;
														}
													} else {
														(v231, v232, v233) = (v179, v180, v181);
														break 'b98;
													}
												} else {
													(v231, v232, v233) = (v179, v180, v181);
													break 'b98;
												}
											}
											v234 = bic_r(v192, v231);
											v235 = any(&v234);
											if v235 {
												v264 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v234, v168);
												v265 = bsl_r(v234, v264, v178);
												(v177, v178, v179, v180, v181) = (v234, v265, v231, v232, v233);
												continue 'l47;
											} else {
												(v184, v185, v186) = (v231, v232, v233);
												break 'b62;
											}
										} else {
											(v184, v185, v186) = (v179, v180, v181);
											break 'b62;
										}
									} else {
										(v184, v185, v186) = (v179, v180, v181);
										break 'b62;
									}
								}
								v187 = bic_r(v130, v184);
								v188 = any(&v187);
								if v188 {
									'b90: {
										v269 = cne_r(v145, splat(4294967295u32 as u32));
										v270 = and_r(v187, v269);
										v271 = bic_r(v187, v269);
										v272 = any(&v270);
										if v272 {
											v275 = ie7cd296e8eb23668(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v270, a0, a1, v145, a2, a3, a4, v185);
											v278 = v275;
											break 'b90;
										} else {
											v278 = splat(v12 as u32);
											break 'b90;
										}
									}
									v280 = bsl_r(v187, bsl_r(v271, v185, v278), v186);
									v281 = orr_r(v184, v187);
									(v87, v88, v89) = (v281, v280, v185);
									break 'b8;
								} else {
									(v87, v88, v89) = (v184, v186, v185);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v283 = a0.wrapping_add(208u64);
					v284 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v90, v33, v283, v44);
					v286 = cne_r(v284, splat(4294967295u32 as u32));
					v287 = and_r(v90, v286);
					v288 = any(&v287);
					if v288 {
						v291 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v287, 48);
						v293 = fla(cx.fp as u64 + 36872, 48);
						v294 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v299 = lda_u32(add64(v294, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v284)), R([vdupq_n_u32(0); 1]))), v287);
						v300 = i9dc485016827809b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v287, v283, v284);
						v302 = cge_r(v299, v300);
						v303 = and_r(v287, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v88);
						v305 = orr_r(v87, v303);
						v306 = bic_r(v287, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v283 as u64); 8], &v306, 48);
							v318 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v319 = fla(cx.fp as u64 + 42520, 48);
							v320 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v284), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
							v326 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v299, v305, splat(v28 as u32), v89, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, a0);
												if ((v350 != 0u64)) {
													{ let b = bits(&v346); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v350.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v358 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, splat64(a0 as u64), a1, v326, v330);
												v360 = ceq_r(v358, R([vdupq_n_u32(0); 1]));
												v361 = and_r(v346, v360);
												v362 = bic_r(v346, v361);
												v363 = bic_r(v362, v331);
												v364 = any(&v363);
												if v364 {
													v367 = lda_u64(add64(v326, splat64(600u64 as u64)), v363);
													v373 = lda_u32(add64(v326, add64(v367, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v363);
													v374 = bsl_r(v363, v373, v332);
													v375 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v363, splat64(a0 as u64), a1, v330, v374, splat64(a3 as u64), a4, v333);
													v376 = bsl_r(v363, v375, v333);
													if a2 {
														v386 = bsl_r(v363, v375, v334);
														v387 = orr_r(v331, v363);
														(v379, v380, v381, v382) = (v387, v374, v376, v386);
														break 'b65;
													} else {
														(v379, v380, v381, v382) = (v331, v374, v376, v334);
														break 'b65;
													}
												} else {
													(v379, v380, v381, v382) = (v331, v332, v333, v334);
													break 'b65;
												}
											}
											v383 = bic_r(v346, v379);
											v384 = any(&v383);
											if v384 {
												v391 = bsl_r(v383, add_r(v330, splat(1u32 as u32)), v330);
												(v329, v330, v331, v332, v333, v334) = (v383, v391, v379, v380, v381, v382);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v379, v381, v382);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v89);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v87, v88, v89);
						break 'b23;
					}
				}
				v313 = bic_r(v90, v310);
				v314 = any(&v313);
				if v314 {
					v394 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v313, 48);
					v396 = fla(cx.fp as u64 + 36896, 48);
					v397 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v398 = cle_r(v397, splat(1u32 as u32));
					v399 = v398;
					v400 = bic_r(v313, v399);
					v401 = fla(cx.fp as u64 + 36900, 48);
					v402 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v406 = ceq_r(orr_r(v398, ceq_r(v402, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v407 = and_r(v313, v406);
					v408 = bsl_r(v407, splat(0u32 as u32), v311);
					v409 = orr_r(v310, v407);
					v410 = bic_r(v313, v409);
					v411 = any(&v410);
					if v411 {
						'b46: {
							v414 = mul_r(splat(8u32 as u32), v44);
							v417 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32))));
							v420 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v417), 1);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v423), 1);
							v427 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0, v420);
							v428 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v410, v51), 1);
							v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v433 = bic_r(v410, v432);
							v435 = bsl_r(v433, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v436 = i5e45011100079735(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0);
							v437 = v435;
							v438 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v437, splat(if v436 { u32::MAX } else { 0 }));
							v439 = sub_r(R([vdupq_n_u32(0); 1]), v437);
							v440 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v439, splat(if v436 { u32::MAX } else { 0 }));
							v442 = ceq_r(v426, splat(4294967295u32 as u32));
							v443 = and_r(v410, v442);
							v444 = any(&v443);
							if v444 {
								v447 = ceq_r(v420, splat(4294967295u32 as u32));
								v450 = orr_r(v447, ceq_r(v440, R([vdupq_n_u32(0); 1])));
								v451 = and_r(v443, v450);
								v452 = bsl_r(v451, splat(0u32 as u32), v408);
								v453 = orr_r(v409, v451);
								v454 = bic_r(v443, v453);
								v455 = any(&v454);
								if v455 {
									v464 = fla(cx.fp as u64 + 12544, 368);
									v465 = fla(cx.fp as u64 + 24320, 368);
									ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v420);
									v467 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v454, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v454, 368);
									v470 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v464);
									(v473, v474, v475, v476, v477) = (v454, v470, v453, v312, v452);
									'l49: loop {
										'b68: {
											v478 = any(&v473);
											if v478 {
												v488 = cne_r(v474, splat(4294967295u32 as u32));
												v489 = and_r(v473, v488);
												v490 = any(&v489);
												if v490 {
													'b84: {
														v493 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v489, a0, a1, v44, v420, v474);
														v494 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
														v495 = v494;
														v496 = bic_r(v489, v495);
														v497 = any(&v496);
														if v497 {
															v500 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v496, a0, a1, v44, v474, (-1i64 as i32));
															v502 = bsl_r(v496, ceq_r(v500, R([vdupq_n_u32(0); 1])), v494);
															v505 = v502;
															break 'b84;
														} else {
															v505 = v494;
															break 'b84;
														}
													}
													'b101: {
														v506 = v505;
														v507 = and_r(v489, v506);
														v508 = bic_r(v489, v507);
														v509 = bic_r(v508, v475);
														v510 = any(&v509);
														if v510 {
															v512 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, splat64(a0 as u64), a1, v474, v439, splat64(a3 as u64), a4, v476);
															v513 = bsl_r(v509, v512, v476);
															if a2 {
																v522 = bsl_r(v509, v512, v477);
																v523 = orr_r(v475, v509);
																(v516, v517, v518) = (v523, v513, v522);
																break 'b101;
															} else {
																(v516, v517, v518) = (v475, v513, v477);
																break 'b101;
															}
														} else {
															(v516, v517, v518) = (v475, v476, v477);
															break 'b101;
														}
													}
													v519 = bic_r(v489, v516);
													v520 = any(&v519);
													if v520 {
														v526 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v519, v464);
														v527 = bsl_r(v519, v526, v474);
														(v473, v474, v475, v476, v477) = (v519, v527, v516, v517, v518);
														continue 'l49;
													} else {
														(v480, v481, v482) = (v516, v517, v518);
														break 'b68;
													}
												} else {
													(v480, v481, v482) = (v475, v476, v477);
													break 'b68;
												}
											} else {
												(v480, v481, v482) = (v475, v476, v477);
												break 'b68;
											}
										}
										v483 = bic_r(v454, v480);
										v484 = bsl_r(v483, v481, v482);
										v485 = orr_r(v480, v483);
										(v458, v459, v460) = (v485, v481, v484);
										break 'b46;
									}
								} else {
									(v458, v459, v460) = (v453, v312, v452);
									break 'b46;
								}
							} else {
								(v458, v459, v460) = (v409, v312, v408);
								break 'b46;
							}
						}
						v461 = bic_r(v410, v458);
						v462 = any(&v461);
						if v462 {
							'b69: {
								v530 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v461, a0);
								v531 = v438;
								v532 = and_r(v461, v531);
								v533 = bic_r(v461, v531);
								v534 = any(&v532);
								if v534 {
									v537 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v532, a0, v426);
									v540 = v537;
									break 'b69;
								} else {
									v540 = splat(v12 as u32);
									break 'b69;
								}
							}
							v541 = bsl_r(v533, v427, v540);
							(v543, v544, v545, v546, v547) = (v461, v427, v458, v459, v460);
							'l78: loop {
								'b95: {
									v548 = any(&v543);
									if v548 {
										v557 = clt_r(v544, v541);
										v558 = and_r(v543, v557);
										v559 = any(&v558);
										if v559 {
											'b112: {
												if ((v530 != 0u64)) {
													{ let b = bits(&v558); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v569 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v558, a0, v426, v544);
												v570 = ceq_r(v569, R([vdupq_n_u32(0); 1]));
												v571 = v570;
												v572 = bic_r(v558, v571);
												v573 = any(&v572);
												if v573 {
													v575 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v572, a0, a1, v44, v426, v544);
													v577 = bsl_r(v572, ceq_r(v575, R([vdupq_n_u32(0); 1])), v570);
													v580 = v577;
													break 'b121;
												} else {
													v580 = v570;
													break 'b121;
												}
											}
											'b131: {
												v581 = v580;
												v582 = bic_r(v558, v581);
												v583 = any(&v582);
												if v583 {
													v585 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v582, a0, a1, v44, v544, (1i64 as i32));
													v587 = bsl_r(v582, ceq_r(v585, R([vdupq_n_u32(0); 1])), v580);
													v590 = v587;
													break 'b131;
												} else {
													v590 = v580;
													break 'b131;
												}
											}
											'b140: {
												v591 = v590;
												v592 = and_r(v558, v591);
												v593 = bic_r(v558, v592);
												v594 = bic_r(v593, v545);
												v595 = any(&v594);
												if v595 {
													v597 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v594, splat64(a0 as u64), a1, v544, v437, splat64(a3 as u64), a4, v546);
													v598 = bsl_r(v594, v597, v546);
													if a2 {
														v607 = bsl_r(v594, v597, v547);
														v608 = orr_r(v545, v594);
														(v601, v602, v603) = (v608, v598, v607);
														break 'b140;
													} else {
														(v601, v602, v603) = (v545, v598, v547);
														break 'b140;
													}
												} else {
													(v601, v602, v603) = (v545, v546, v547);
													break 'b140;
												}
											}
											v604 = bic_r(v558, v601);
											v605 = any(&v604);
											if v605 {
												v612 = bsl_r(v604, add_r(v544, splat(1u32 as u32)), v544);
												(v543, v544, v545, v546, v547) = (v604, v612, v601, v602, v603);
												continue 'l78;
											} else {
												(v550, v551, v552) = (v601, v602, v603);
												break 'b95;
											}
										} else {
											(v550, v551, v552) = (v545, v546, v547);
											break 'b95;
										}
									} else {
										(v550, v551, v552) = (v545, v546, v547);
										break 'b95;
									}
								}
								v553 = bic_r(v461, v550);
								v554 = any(&v553);
								if v554 {
									v615 = ceq_r(v420, splat(4294967295u32 as u32));
									v618 = orr_r(v615, ceq_r(v440, R([vdupq_n_u32(0); 1])));
									v619 = and_r(v553, v618);
									v620 = bsl_r(v619, v551, v552);
									v621 = orr_r(v550, v619);
									v622 = bic_r(v553, v621);
									v623 = any(&v622);
									if v623 {
										(v628, v629) = (v622, v426);
										'l118: loop {
											'b130: {
												v630 = any(&v628);
												if v630 {
													v637 = cne_r(v629, splat(4294967295u32 as u32));
													v640 = and_r(v637, cne_r(v629, v420));
													v641 = and_r(v628, v640);
													v642 = any(&v641);
													if v642 {
														v645 = fla(cx.fp as u64 + 13056, 80);
														i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v641, a0, v629);
														v647 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v641, 80);
														v650 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v651 = bsl_r(v641, v650, v629);
														v652 = bic_r(v641, v621);
														(v628, v629) = (v652, v651);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v633 = ceq_r(v629, v420);
												v634 = and_r(v622, v633);
												v635 = any(&v634);
												if v635 {
													v655 = bsl_r(v634, v426, v629);
													(v664, v665, v666, v667, v668) = (v634, v655, v621, v551, v620);
													'l136: loop {
														'b149: {
															v669 = any(&v664);
															if v669 {
																v676 = cne_r(v665, v420);
																v677 = and_r(v664, v676);
																v678 = any(&v677);
																if v678 {
																	v681 = fla(cx.fp as u64 + 13056, 80);
																	v682 = fla(cx.fp as u64 + 15616, 80);
																	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, a0, v665);
																	v684 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v677, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v677, 80);
																	v687 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, v681);
																	(v690, v691, v692, v693, v694) = (v677, splat(0u32 as u32), v666, v667, v668);
																	'l151: loop {
																		'b161: {
																			v695 = any(&v690);
																			if v695 {
																				v706 = clt_r(v691, v687);
																				v707 = and_r(v690, v706);
																				v708 = any(&v707);
																				if v708 {
																					'b167: {
																						if ((v530 != 0u64)) {
																							{ let b = bits(&v707); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v718 = i4eeaf5e46843e7bc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v707, splat64(a0 as u64), v681, v691);
																						v719 = ceq_r(v718, splat(4294967295u32 as u32));
																						v721 = orr_r(v719, cge_r(v718, v427));
																						v722 = v721;
																						v723 = bic_r(v707, v722);
																						v724 = any(&v723);
																						if v724 {
																							v726 = fla(cx.fp as u64 + 13108, 80);
																							v727 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v728 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v723, a0, v727, v718);
																							v730 = bsl_r(v723, ceq_r(v728, R([vdupq_n_u32(0); 1])), v721);
																							v733 = v730;
																							break 'b173;
																						} else {
																							v733 = v721;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v734 = v733;
																						v735 = bic_r(v707, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v735, a0, a1, v44, v420, v718);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 1])), v733);
																							v743 = v740;
																							break 'b179;
																						} else {
																							v743 = v733;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v744 = v743;
																						v745 = bic_r(v707, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v745, a0, a1, v44, v718, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 1])), v743);
																							v753 = v750;
																							break 'b185;
																						} else {
																							v753 = v743;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v754 = v753;
																						v755 = and_r(v707, v754);
																						v756 = bic_r(v707, v755);
																						v757 = bic_r(v756, v692);
																						v758 = any(&v757);
																						if v758 {
																							v760 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v757, splat64(a0 as u64), a1, v718, v439, splat64(a3 as u64), a4, v693);
																							v761 = bsl_r(v757, v760, v693);
																							if a2 {
																								v770 = bsl_r(v757, v760, v694);
																								v771 = orr_r(v692, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b195;
																							} else {
																								(v764, v765, v766) = (v692, v761, v694);
																								break 'b195;
																							}
																						} else {
																							(v764, v765, v766) = (v692, v693, v694);
																							break 'b195;
																						}
																					}
																					v767 = bic_r(v707, v764);
																					v768 = any(&v767);
																					if v768 {
																						v775 = bsl_r(v767, add_r(v691, splat(1u32 as u32)), v691);
																						(v690, v691, v692, v693, v694) = (v767, v775, v764, v765, v766);
																						continue 'l151;
																					} else {
																						(v697, v698, v699) = (v764, v765, v766);
																						break 'b161;
																					}
																				} else {
																					(v697, v698, v699) = (v692, v693, v694);
																					break 'b161;
																				}
																			} else {
																				(v697, v698, v699) = (v692, v693, v694);
																				break 'b161;
																			}
																		}
																		v700 = bic_r(v677, v697);
																		v701 = fla(cx.fp as u64 + 13108, 80);
																		v702 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v703 = bsl_r(v700, v702, v665);
																		(v664, v665, v666, v667, v668) = (v700, v703, v697, v698, v699);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v671 = bic_r(v634, v666);
														v672 = bsl_r(v671, v667, v668);
														v673 = orr_r(v666, v671);
														(v658, v659, v660) = (v673, v667, v672);
														break 'b137;
													}
												} else {
													(v658, v659, v660) = (v621, v551, v620);
													break 'b137;
												}
											}
											v661 = bic_r(v622, v658);
											v662 = any(&v661);
											if v662 {
												(v780, v781, v782, v783, v784) = (v661, splat(0u32 as u32), v658, v659, v660);
												'l150: loop {
													'b158: {
														v785 = any(&v780);
														if v785 {
															v794 = clt_r(v781, v427);
															v795 = and_r(v780, v794);
															v796 = any(&v795);
															if v796 {
																'b166: {
																	if ((v530 != 0u64)) {
																		{ let b = bits(&v795); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v806 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v795, a0, v420, v781);
																	v807 = ceq_r(v806, R([vdupq_n_u32(0); 1]));
																	v808 = v807;
																	v809 = bic_r(v795, v808);
																	v810 = any(&v809);
																	if v810 {
																		v812 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v809, a0, v426, v781);
																		v813 = bsl_r(v809, v812, v807);
																		v816 = v813;
																		break 'b172;
																	} else {
																		v816 = v807;
																		break 'b172;
																	}
																}
																'b178: {
																	v817 = v816;
																	v818 = bic_r(v795, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = i3b79bc6c5222ab3f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v44, v420, v781);
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																		v826 = v823;
																		break 'b178;
																	} else {
																		v826 = v816;
																		break 'b178;
																	}
																}
																'b184: {
																	v827 = v826;
																	v828 = bic_r(v795, v827);
																	v829 = any(&v828);
																	if v829 {
																		v831 = id2ed523e3c9f4f8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v44, v781, (-1i64 as i32));
																		v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 1])), v826);
																		v836 = v833;
																		break 'b184;
																	} else {
																		v836 = v826;
																		break 'b184;
																	}
																}
																'b192: {
																	v837 = v836;
																	v838 = and_r(v795, v837);
																	v839 = bic_r(v795, v838);
																	v840 = bic_r(v839, v782);
																	v841 = any(&v840);
																	if v841 {
																		v843 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, splat64(a0 as u64), a1, v781, v439, splat64(a3 as u64), a4, v783);
																		v844 = bsl_r(v840, v843, v783);
																		if a2 {
																			v853 = bsl_r(v840, v843, v784);
																			v854 = orr_r(v782, v840);
																			(v847, v848, v849) = (v854, v844, v853);
																			break 'b192;
																		} else {
																			(v847, v848, v849) = (v782, v844, v784);
																			break 'b192;
																		}
																	} else {
																		(v847, v848, v849) = (v782, v783, v784);
																		break 'b192;
																	}
																}
																v850 = bic_r(v795, v847);
																v851 = any(&v850);
																if v851 {
																	v858 = bsl_r(v850, add_r(v781, splat(1u32 as u32)), v781);
																	(v780, v781, v782, v783, v784) = (v850, v858, v847, v848, v849);
																	continue 'l150;
																} else {
																	(v787, v788, v789) = (v847, v848, v849);
																	break 'b158;
																}
															} else {
																(v787, v788, v789) = (v782, v783, v784);
																break 'b158;
															}
														} else {
															(v787, v788, v789) = (v782, v783, v784);
															break 'b158;
														}
													}
													v790 = bic_r(v661, v787);
													v791 = bsl_r(v790, v788, v789);
													v63 = v791;
													break 'b5;
												}
											} else {
												v63 = v660;
												break 'b5;
											}
										}
									} else {
										v63 = v620;
										break 'b5;
									}
								} else {
									v63 = v552;
									break 'b5;
								}
							}
						} else {
							v63 = v460;
							break 'b5;
						}
					} else {
						v63 = v408;
						break 'b5;
					}
				} else {
					v63 = v311;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcf1cde10d7adcee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u64;
	let mut v200: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	v10 = k;
	v50 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64 + 7936);
	v62 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64 + 43520);
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
	{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, v61, v146);
				v148 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, splat64(v122 as u64), splat64(v147 as u64), splat64(v125 as u64), v89, v135, 5u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = fla(cx.fp as u64 + 21248, 48);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = fla(cx.fp as u64 + 22784, 48);
						v170 = splat(if ((v160 == v160)) { u32::MAX } else { 0 });
						v171 = bic_r(v153, v170);
						v173 = splat(if ((v163 == v163)) { u32::MAX } else { 0 });
						v174 = bic_r(v153, v173);
						v175 = orr_r(v171, v174);
						v176 = any(&v175);
						if v176 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v75, splat64(v160 as u64), splat64(v163 as u64), 8u32, v165, v167);
							v180 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v153, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
							v184 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 8], &v153, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v153, 48);
						v188 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v122 as u64), splat64(v125 as u64), v89, v135);
						v189 = v188;
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v190, v61, v195);
							v199 = v196;
							break 'b20;
						} else {
							v199 = v50;
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v191, v61, v203);
							v205 = bsl_w(v191, splat64(v204 as u64), splat64(v199 as u64));
							v208 = v205;
							break 'b23;
						} else {
							v208 = splat64(v199 as u64);
							break 'b23;
						}
					}
					v209 = and_r(v134, splat(268435455u32 as u32));
					v210 = v75.wrapping_add(8u64);
					v211 = (((v210 as u64)) as *const u32).read_unaligned();
					v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v211);
					v213 = v75.wrapping_add(12u64);
					v214 = (((v213 as u64)) as *const u32).read_unaligned();
					v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v214);
					v216 = (((v145 as u64)) as *const u32).read_unaligned();
					v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v216);
					v218 = (((v158 as u64)) as *const u32).read_unaligned();
					v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v218);
					v220 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v212 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), v157, splat64(v125 as u64), v89, v148, 5u32);
					v221 = (((v210 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v221);
					v223 = (((v213 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v223);
					v225 = (((v145 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v225);
					v227 = (((v158 as u64)) as *const u32).read_unaligned();
					v228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v227);
					v229 = i46866eddeeec4edb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v222 as u64), splat64(v224 as u64), splat64(v226 as u64), splat64(v228 as u64), v157, splat64(v125 as u64), v89, v148, 5u32, v208, v209);
					v230 = add_r(v209, v229);
					(v232, v233) = (v153, v230);
					'l24: loop {
						v234 = any(&v232);
						if v234 {
							v238 = clt_r(v233, add_r(v209, v220));
							v239 = and_r(v232, v238);
							v240 = any(&v239);
							if v240 {
								i1f0b86cc40d4eab9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v239, v208, v233);
								v244 = bic_r(v239, v152);
								v245 = any(&v244);
								if v245 {
									v249 = bsl_r(v244, add_r(v233, splat(1u32 as u32)), v233);
									(v232, v233) = (v244, v249);
									continue 'l24;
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd23a88e1de045be(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i22c679cb33c7bf7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd3516f133b4a419(cx: Cx) {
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
	ibfef32a86032a9ed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd681692ce707e02(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v18 = fla(cx.fp as u64 + 7680, 80);
	v19 = fla(cx.fp as u64 + 10240, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v15 as u32));
	v21 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, splat(a1 as u32), splat(0u32 as u32), splat(v9 as u32), splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = fla(cx.fp as u64 + 7728, 80);
			v33 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v34 = fla(cx.fp as u64 + 7724, 80);
			v35 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v36 = sub_r(v33, v35);
			v37 = i7cef173fa23c53a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v25, v18);
			v38 = add_r(v36, v37);
			v39 = clt_r(v26, v38);
			v40 = add_r(v27, splat(1u32 as u32));
			v43 = orr_r(v39, ceq_r(v40, splat(v17 as u32)));
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v26, v36))[last(&v44)] != 0) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = fla(cx.fp as u64 + 7696, 80);
						v60 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v61 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v63 = lda_u32(add64(v61, splat64(8u64 as u64)), v44);
						v64 = bsl_r(v44, v63, v28);
						v67 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v44, v60, 0u32, sub_r(add_r(v64, v26), v36), splat(1u32 as u32), 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<1, 2>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v75 = bsl_r(v44, add_r(v73, v26), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v77)[last(&v44)] as u32));
				v81 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v44, 80);
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = bsl_r(v56, sub_r(v26, v38), v26);
				v87 = fla(cx.fp as u64 + 7732, 80);
				v88 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v89 = fla(cx.fp as u64 + 13568, 80);
				i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v56, a0, v88);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v56, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v56, 80);
				v95 = v86;
				break 'b10;
			} else {
				v95 = v26;
				break 'b10;
			}
		}
		if v57 {
			v97 = bsl_r(v56, v40, v27);
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v95, v97, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7f9fdf9bdb6ca6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v180: R<1>;
	v7 = k;
	v28 = (l64(a0)[first(&v7)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v7, v30);
	v32 = (l64(a1)[first(&v7)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v7, v34);
	v36 = orr_r(v31, v35);
	v37 = (l64(a2)[first(&v7)] as u64);
	v39 = eq64(a2, splat64(v37 as u64));
	v40 = bic_r(v7, v39);
	v41 = orr_r(v36, v40);
	v42 = any(&v41);
	if v42 {
		v44 = fla(cx.fp as u64 + 3584, 480);
		cpy(at((cx.fp as u64 + 3584), iota(0), 480), l64(a2), &v7, 480);
		v46 = fla(cx.fp as u64 + 3804, 480);
		v47 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v48 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v47); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v49 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v50 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v49); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v51 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 480);
		v53 = cge_r(v48, v51);
		v54 = and_r(v7, v53);
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			'b9: {
				v60 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v55, a0, v44, v48);
				v61 = lda_u64(a1, v55);
				v66 = lda_u32(add64(v61, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v55);
				v67 = fla(cx.fp as u64 + 3588, 480);
				v68 = ld_u32(((cx.fp as u64 + 3588)) as *const u8, iota(0), 480);
				v70 = cge_r(v48, v68);
				v71 = and_r(v55, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
						v76 = bsl_r(v71, { let w0 = words1(v66); let w1 = words1(v75); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v77 = add_r(v60, splat(40u32 as u32));
						v80 = cat_w(and_r(v77, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v83 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 1]))), v71);
						v87 = lo::<1, 2>(add64(v80, mul64(sx64(v83), splat64((4i64 as i64) as u64))));
						v91 = add64(a0, cat_w(add_r(v87, mul_r(splat(4u32 as u32), v50)), R([vdupq_n_u32(0); 1])));
						v92 = fla(cx.fp as u64 + 3808, 480);
						v93 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 480);
						sta_u32(v91, v71, add_r(v93, v76));
						v96 = add_r(v60, splat(72u32 as u32));
						v100 = lda_u32(add64(a0, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v102 = cne_r(v100, splat(0u32 as u32));
						v103 = and_r(v71, v102);
						v104 = any(&v103);
						if v104 {
							v113 = cat_w(and_r(v96, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v116 = lda_u32(add64(a0, cat_w(v96, R([vdupq_n_u32(0); 1]))), v103);
							v122 = add64(a0, cat_w((lo::<1, 2>(add64(v113, mul64(sx64(v116), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
							v124 = add64(v122, cat_w(v50, R([vdupq_n_u32(0); 1])));
							v125 = add64(v44, splat64(232u64 as u64));
							v126 = add64(v44, splat64(56u64 as u64));
							v127 = cat_w(v48, R([vdupq_n_u32(0); 1]));
							v129 = add64(v126, mul64(v127, splat64(32u64 as u64)));
							v130 = add64(v44, splat64(16u64 as u64));
							v133 = lda_u32(add64(v130, mul64(v127, splat64(4u64 as u64))), v103);
							v134 = ia71d2aa57faab4f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v103, v125, v76, v129, v133);
							sta_u8(v124, v103, and_r(v134, splat(0xff)));
							break 'b10;
						} else {
							break 'b10;
						}
					}
					'b17: {
						v139 = add_r(v60, splat(56u32 as u32));
						v143 = lda_u32(add64(a0, cat_w(add_r(v139, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v144 = cne_r(v143, splat(0u32 as u32));
						v145 = v144;
						v146 = and_r(v71, v145);
						v150 = and_r(v144, ceq_r(and_r(v50, splat(63)), splat(0u32 as u32)));
						v151 = and_r(v71, v150);
						v152 = any(&v151);
						if v152 {
							v156 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v159 = lda_u32(add64(a0, cat_w(v139, R([vdupq_n_u32(0); 1]))), v151);
							v163 = lo::<1, 2>(add64(v156, mul64(sx64(v159), splat64((8i64 as i64) as u64))));
							v168 = add64(a0, cat_w(add_r(v163, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1])));
							v169 = add64(v44, splat64(232u64 as u64));
							v170 = add64(v44, splat64(56u64 as u64));
							v175 = lda_u32(add64(add64(v170, mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v151);
							v176 = ie34ee01af5388633(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v151, v169, v76, v175);
							sta_u64(v168, v151, v176);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v180 = orr_r(v54, v71);
					v107 = v180;
					break 'b9;
				} else {
					v107 = v54;
					break 'b9;
				}
			}
			v108 = bic_r(v55, v107);
			v109 = any(&v108);
			if v109 {
				v182 = fla(cx.fp as u64 + 21760, 480);
				cpy(at((cx.fp as u64 + 21760), iota(0), 480), at((cx.fp as u64 + 3584), iota(0), 480), &v108, 480);
				v184 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v108, a0, v182, v48);
				v188 = lda_u32(add64(a0, cat_w(add_r(v184, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
				v190 = cne_r(v188, splat(0u32 as u32));
				v191 = and_r(v108, v190);
				v192 = orr_r(v107, v191);
				v193 = bic_r(v108, v192);
				v194 = any(&v193);
				if v194 {
					v197 = add_r(v60, splat(40u32 as u32));
					v198 = (!3u32);
					v200 = cat_w(and_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v203 = lda_u32(add64(a0, cat_w(v197, R([vdupq_n_u32(0); 1]))), v193);
					v207 = lo::<1, 2>(add64(v200, mul64(sx64(v203), splat64((4i64 as i64) as u64))));
					v208 = mul_r(splat(4u32 as u32), v50);
					v211 = add64(a0, cat_w(add_r(v207, v208), R([vdupq_n_u32(0); 1])));
					v212 = fla(cx.fp as u64 + 3808, 480);
					v213 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 480);
					v214 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
					sta_u32(v211, v193, add_r(v213, bsl_r(v193, { let w0 = words1(v66); let w1 = words1(v214); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
					v218 = add_r(v60, splat(48u32 as u32));
					v220 = cat_w(and_r(v218, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v223 = lda_u32(add64(a0, cat_w(v218, R([vdupq_n_u32(0); 1]))), v193);
					v230 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v220, mul64(sx64(v223), splat64((4i64 as i64) as u64))))), v208), R([vdupq_n_u32(0); 1])));
					v231 = lda_u64(a1, v193);
					v233 = lda_u32(add64(a1, splat64(20u64 as u64)), v193);
					v238 = lda_u64(add64(v231, cat_w(add_r(v233, mul_r(splat(8u32 as u32), v66)), R([vdupq_n_u32(0); 1]))), v193);
					v240 = lo::<1, 2>(shr64(v238, (32u64 as u32) % 64));
					sta_u32(v230, v193, and_r(v240, splat(((!1u32)) as u32)));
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
		i67cd774c73adebc8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v28, v32, v37, a3, a4);
		return ;
	}
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd941a145decc713(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i5f4716e507afe359(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifda5a7f983da907a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ia9a8a8f77d9da9e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifda608425ba4e50e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdadb66cc1c9e33e(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a3)[first(&v0)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = fla(cx.fp as u64 + 7424, 144);
				v22 = fla(cx.fp as u64 + 12032, 144);
				v23 = any(&v13);
				if v23 {
					i19f38aa96d30bec1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v30 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i775841d21b379631(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v10, a1, a2);
					v34 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v39 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v39 as u32));
			v41 = fla(cx.fp as u64 + 7560, 144);
			v42 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
			v43 = v42;
			v44 = bic_r(v0, v43);
			v45 = bsl_r(v44, splat(1u32 as u32), splat(0u32 as u32));
			v27 = v45;
			break 'b5;
		} else {
			v25 = i90c00888a1e4ac6d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, v14, a4, a5);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbd17aef6d7329f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = cne_r(a1, splat(0u32 as u32));
				v13 = v12;
				v14 = and_r(v0, v13);
				v15 = any(&v14);
				if v15 {
					v21 = add64(a0, splat64(8u64 as u64));
					v22 = lda_u64(v21, v14);
					v23 = add64(a0, splat64(32u64 as u64));
					v24 = lda_u64(v21, v14);
					v25 = id6c49d9ece9749b6(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v14, v22, v23, v24, a1);
					v27 = bsl_r(v14, ceq_r(v25, splat(0u32 as u32)), v12);
					v30 = v27;
					break 'b6;
				} else {
					v30 = v12;
					break 'b6;
				}
			}
			v31 = v30;
			v32 = and_r(v0, v31);
			v33 = any(&v32);
			if v33 {
				v35 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v32, a0, a1);
				v36 = bsl_r(v32, v35, v30);
				v19 = v36;
				break 'b5;
			} else {
				v19 = v30;
				break 'b5;
			}
		} else {
			v17 = ic4941bdd85ee82a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc0233ca18ea43d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v39: u32;
	let mut v45: bool;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	v8 = k;
	v39 = 0u32;
	v45 = false;
	v46 = (l64(a3)[first(&v8)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v8, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7680);
		v53 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37376);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v59 = cne_r(a27, splat(0u32 as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v60);
		v62 = any(&v61);
		if v62 {
			'b9: {
				v66 = lda_u32(a3, v61);
				v68 = ceq_r(v66, splat(0u32 as u32));
				v69 = and_r(v61, v68);
				v70 = any(&v69);
				if v70 {
					v73 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v69, 176);
					v75 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v69, v73);
					v77 = ne64(v75, splat64(0u64 as u64));
					v78 = and_r(v69, v77);
					v79 = any(&v78);
					if v79 {
						sta_u32(add64(v75, splat64(0u64 as u64)), v78, splat(0u32 as u32));
						sta_u32(add64(v75, splat64(4u64 as u64)), v78, splat(0u32 as u32));
						sta_u32(add64(v75, splat64(8u64 as u64)), v78, splat(0u32 as u32));
						(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
						break 'b9;
					} else {
						(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
						break 'b9;
					}
				} else {
					(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v94 = any(&v90);
					if v94 {
						v99 = lda_u32(add64(a3, splat64(8u64 as u64)), v90);
						v101 = clt_r(v91, v99);
						v102 = and_r(v90, v101);
						v103 = any(&v102);
						if v103 {
							'b17: {
								v109 = mul_r(v91, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v111 = mul64(cat_w(v109, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v112 = add64(splat64(a4 as u64), v111);
								v113 = add64(splat64(a5 as u64), v111);
								v114 = lda_u32(a3, v102);
								v119 = lda_u32(add64(v112, mul64(cat_w(add_r(splat(32u32 as u32), v114), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v102);
								v120 = cne_r(v119, splat(0u32 as u32));
								v121 = v120;
								v122 = and_r(v102, v121);
								v123 = any(&v122);
								if v123 {
									v127 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v122, v109), 4);
									v128 = cne_r(v127, splat(0u32 as u32));
									v129 = v128;
									v130 = bic_r(v122, v129);
									v132 = ld_u32(base_on(&v130, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v130, v109), 4);
									v135 = bsl_r(v122, orr_r(v128, cne_r(v132, splat(0u32 as u32))), v92);
									v137 = bsl_r(v122, ceq_r(v135, R([vdupq_n_u32(0); 1])), v120);
									(v140, v141) = (v137, v135);
									break 'b17;
								} else {
									(v140, v141) = (v120, v92);
									break 'b17;
								}
							}
							'b20: {
								v142 = v140;
								v143 = and_r(v102, v142);
								v144 = any(&v143);
								if v144 {
									v146 = lda_u32(a3, v143);
									v150 = add64(v112, mul64(cat_w(add_r(splat(160u32 as u32), v146), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v151 = lda_u32(v150, v143);
									sta_u32(v150, v143, add_r(v151, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v156 = bic_r(v102, v142);
								if v144 {
									v159 = lda_u32(add64(a3, splat64(12u64 as u64)), v143);
									v160 = mul_r(v91, v159);
									v163 = add64(splat64(a1 as u64), mul64(cat_w(v160, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v143, 176);
									v167 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(44u64)) as *const u8, ix_on(v143, v160), 4);
									v168 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v143, v164, v167);
									v170 = lda_u32(add64(v168, splat64(452u64 as u64)), v143);
									v171 = bsl_r(v143, v170, v93);
									v174 = v171;
									break 'b23;
								} else {
									v174 = v93;
									break 'b23;
								}
							}
							v175 = bsl_r(v156, splat(0u32 as u32), v174);
							v176 = (l64(v112)[first(&v102)] as u64);
							v177 = (words1(v175)[first(&v102)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v176, a3, v177);
							v179 = bic_r(v102, v60);
							v180 = any(&v179);
							if v180 {
								v183 = bsl_r(v179, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v179, v183, v141, v175);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i79272a77dcd11a00(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifde6a2c2d230379f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i7284129a04ab8135(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie79dc0c92d3de06f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife05b11b020a3d47(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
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
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 368);
	cpy(at((cx.fp as u64 + 5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla(cx.fp as u64 + 6196, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6200, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6204, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6192, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6208, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6212, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6216, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6220, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6224, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6228, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6240, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6248, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6064, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6184, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6188, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6152, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6160, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6168, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6176, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 17920, 368);
	cpy(at((cx.fp as u64 + 17920), iota(0), 368), at((cx.fp as u64 + 5888), iota(0), 368), &v3, 368);
	return ;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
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
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

