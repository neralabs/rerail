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
pub(super) unsafe fn i70c6cacdb91a9e39(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: u32) -> R<1> {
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
		v44 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v33, v43);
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
						v78 = ibc81dab9e75a94d3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, v33, v79, v44);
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
									v105 = icb147e53acca43f7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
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
									v140 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v135, a0, v123);
									v143 = v140;
									break 'b29;
								} else {
									v143 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v144 = bsl_r(v136, splat(0u32 as u32), v143);
								v145 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v33, v79, v44);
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
							i15f513885b63d7df(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, a0, a1, v44, v78);
							v171 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v130, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v130, 368);
							i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, splat64(a0 as u64), v168, v44, v145);
							v175 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v168);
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
															v213 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v202, a0, v123, v178);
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
													v221 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, a0, a1, v44, v78, v178);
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
																v243 = i7367a6d8f30c67c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v239, a0, v33, v79, v44, v145, v78, v178, v167);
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
															v256 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v253, splat64(a0 as u64), a1, v178, splat((1i64 as i32) as u32), splat64(a3 as u64), splat(a4 as u32), v180);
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
												v264 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v234, v168);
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
											v275 = ia7b1ba650ff7558e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v270, a0, a1, v145, a2, a3, a4, v185);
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
					v284 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v90, v33, v283, v44);
					v286 = cne_r(v284, splat(4294967295u32 as u32));
					v287 = and_r(v90, v286);
					v288 = any(&v287);
					if v288 {
						v291 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 16], &v287, 48);
						v293 = fla(cx.fp as u64 + 36872, 48);
						v294 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v299 = lda_u32(add64(v294, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v284)), R([vdupq_n_u32(0); 1]))), v287);
						v300 = i4b9c873d0007d9cd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v287, v283, v284);
						v302 = cge_r(v299, v300);
						v303 = and_r(v287, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v88);
						v305 = orr_r(v87, v303);
						v306 = bic_r(v287, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v283 as u64); 16], &v306, 48);
							v318 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v319 = fla(cx.fp as u64 + 42520, 48);
							v320 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v284), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
							v326 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v306, a0, v325);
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
												v350 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, a0);
												if ((v350 != 0u64)) {
													{ let b = bits(&v346); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v350.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v358 = i407dc66f9060a77c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, splat64(a0 as u64), a1, v326, v330);
												v360 = ceq_r(v358, R([vdupq_n_u32(0); 1]));
												v361 = and_r(v346, v360);
												v362 = bic_r(v346, v361);
												v363 = bic_r(v362, v331);
												v364 = any(&v363);
												if v364 {
													v367 = lda_u64(add64(v326, splat64(600u64 as u64)), v363);
													v373 = lda_u32(add64(v326, add64(v367, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v363);
													v374 = bsl_r(v363, v373, v332);
													v375 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v363, splat64(a0 as u64), a1, v330, v374, splat64(a3 as u64), splat(a4 as u32), v333);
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
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 16], &v313, 48);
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
							v427 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0, v420);
							v428 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v410, v51), 1);
							v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v433 = bic_r(v410, v432);
							v435 = bsl_r(v433, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v436 = if544e18a5841112f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0);
							v437 = v435;
							v438 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v437, splat(if v436 { u32::MAX } else { 0 }));
							v439 = sub_r(R([vdupq_n_u32(0); 1]), v437);
							v440 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v439, splat(if v436 { u32::MAX } else { 0 }));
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
									i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v420);
									v467 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v454, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v454, 368);
									v470 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v464);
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
														v493 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v489, a0, a1, v44, v420, v474);
														v494 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
														v495 = v494;
														v496 = bic_r(v489, v495);
														v497 = any(&v496);
														if v497 {
															v500 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v496, a0, a1, v44, v474, (-1i64 as i32));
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
															v512 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, splat64(a0 as u64), a1, v474, v439, splat64(a3 as u64), splat(a4 as u32), v476);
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
														v526 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v519, v464);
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
								v530 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v461, a0);
								v531 = v438;
								v532 = and_r(v461, v531);
								v533 = bic_r(v461, v531);
								v534 = any(&v532);
								if v534 {
									v537 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v532, a0, v426);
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
												v569 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v558, a0, v426, v544);
												v570 = ceq_r(v569, R([vdupq_n_u32(0); 1]));
												v571 = v570;
												v572 = bic_r(v558, v571);
												v573 = any(&v572);
												if v573 {
													v575 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v572, a0, a1, v44, v426, v544);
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
													v585 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v582, a0, a1, v44, v544, (1i64 as i32));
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
													v597 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v594, splat64(a0 as u64), a1, v544, v437, splat64(a3 as u64), splat(a4 as u32), v546);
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
														i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v641, a0, v629);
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
																	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, a0, v665);
																	v684 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v677, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v677, 80);
																	v687 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, v681);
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
																						v718 = i5ca103bc46c13b46(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v707, splat64(a0 as u64), v681, v691);
																						v719 = ceq_r(v718, splat(4294967295u32 as u32));
																						v721 = orr_r(v719, cge_r(v718, v427));
																						v722 = v721;
																						v723 = bic_r(v707, v722);
																						v724 = any(&v723);
																						if v724 {
																							v726 = fla(cx.fp as u64 + 13108, 80);
																							v727 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v728 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v723, a0, v727, v718);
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
																							v738 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v735, a0, a1, v44, v420, v718);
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
																							v748 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v745, a0, a1, v44, v718, (-1i64 as i32));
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
																							v760 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v757, splat64(a0 as u64), a1, v718, v439, splat64(a3 as u64), splat(a4 as u32), v693);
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
																	v806 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v795, a0, v420, v781);
																	v807 = ceq_r(v806, R([vdupq_n_u32(0); 1]));
																	v808 = v807;
																	v809 = bic_r(v795, v808);
																	v810 = any(&v809);
																	if v810 {
																		v812 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v809, a0, v426, v781);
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
																		v821 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v44, v420, v781);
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
																		v831 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v44, v781, (-1i64 as i32));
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
																		v843 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, splat64(a0 as u64), a1, v781, v439, splat64(a3 as u64), splat(a4 as u32), v783);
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

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70d93c1ebf1c98b4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v54: R<1>;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = ie446eaeac58c4082(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = ie444a3e06210c729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v54 = bsl_r(v49, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v49, v54, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e0705646897fe5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(32u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v17, v22);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v22, v31);
				v33 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = bic_r(v32, v34);
				v36 = add64(a0, splat64(36u64 as u64));
				v37 = lda_u32(v36, v35);
				v39 = orr_r(v33, cne_r(v37, splat(1u32 as u32)));
				v42 = bsl_r(v32, orr_r(v39, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
				v43 = orr_r(v21, v32);
				v44 = bic_r(v22, v43);
				v45 = a2;
				v46 = and_r(v44, v45);
				v47 = lda_u32(v36, v46);
				v49 = and_r(a2, ceq_r(v47, splat(2u32 as u32)));
				v52 = bsl_r(v44, and_r(v49, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v42);
				v27 = v52;
				break 'b5;
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70ee922fbbf982b2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v45: u32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v84: R<2>;
	let mut v91: bool;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v146: R<2>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v121: R<2>;
	let mut v153: bool;
	let mut v147: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v242: R<1>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v197: R<2>;
	let mut v185: R<2>;
	let mut v203: bool;
	let mut v198: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<2>;
	'b5: {
		v4 = k;
		v14 = 0i64;
		v16 = fla(cx.fp as u64 + 1280, 24);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(a0 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v18 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v20 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v22 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v24 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v16);
		v27 = cne_r(v24, splat(1u32 as u32));
		v28 = and_r(v4, v27);
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			'b7: {
				v32 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, v16);
				v33 = v32;
				v34 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, v16);
				if v30 {
					v39 = 0u32;
					'l6: loop {
						v40 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, v16);
						if v30 {
							v45 = v39.wrapping_add(1u32);
							if v30 {
								if ((v45 < 256u32)) {
									v39 = v45;
									continue 'l6;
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
			}
			'b15: {
				if v30 {
					v53 = 0u32;
					'l14: loop {
						v54 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, v16);
						if v30 {
							v67 = v53.wrapping_add(1u32);
							if v30 {
								if ((v67 < 256u32)) {
									v53 = v67;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v56 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, v16);
			v57 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v59 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
			v60 = and_r(v29, v59);
			v61 = orr_r(v28, v60);
			v62 = bic_r(v29, v61);
			v63 = any(&v62);
			if v63 {
				'b29: {
					v76 = ceq_r(v33, splat(0u32 as u32));
					v77 = and_r(v62, v76);
					v78 = bic_r(v62, v76);
					v79 = any(&v77);
					if v79 {
						(v87, v88, v89, v90) = (v77, splat64(0u64 as u64), splat64(v14 as u64), splat64(0u64 as u64));
						'l28: loop {
							v91 = any(&v87);
							if v91 {
								v93 = lt64(v88, v56);
								v94 = v93;
								v95 = and_r(v87, v94);
								v96 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v98 = and_r(v93, v96);
								v99 = and_r(v87, v98);
								v100 = any(&v99);
								if v100 {
									v103 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v99, v16);
									v105 = shr64(v103, (1u64 as u32) % 64);
									v110 = bsl_w(v99, eor_r(v105, sub64(R([vdupq_n_u32(0); 2]), and_r(v103, splat64(1u64 as u64)))), v89);
									v111 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v99, v16);
									v113 = eq64(v110, a3);
									v114 = and_r(v99, v113);
									v115 = bsl_w(v114, v111, v90);
									v116 = bic_r(v99, v61);
									v117 = any(&v116);
									if v117 {
										v121 = bsl_w(v116, add64(v88, splat64(1u64 as u64)), v88);
										(v87, v88, v89, v90) = (v116, v121, v110, v115);
										continue 'l28;
									} else {
										v84 = v115;
										break 'b29;
									}
								} else {
									v84 = v90;
									break 'b29;
								}
							} else {
								v84 = v90;
								break 'b29;
							}
						}
					} else {
						v84 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v85 = any(&v78);
					if v85 {
						'b42: {
							v125 = ceq_r(v33, splat(1u32 as u32));
							v126 = and_r(v78, v125);
							v127 = bic_r(v78, v125);
							v128 = any(&v126);
							if v128 {
								v136 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v126, v16);
								v138 = shr64(v136, (1u64 as u32) % 64);
								v143 = eor_r(v138, sub64(R([vdupq_n_u32(0); 2]), and_r(v136, splat64(1u64 as u64))));
								(v149, v150, v151, v152) = (v126, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v84);
								'l41: loop {
									v153 = any(&v149);
									if v153 {
										v155 = lt64(v150, v56);
										v156 = v155;
										v157 = and_r(v149, v156);
										v158 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v160 = and_r(v155, v158);
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v161, v16);
											v169 = bsl_w(v161, add64(v151, v165), v151);
											v170 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v161, v16);
											v172 = v143;
											v177 = eq64(add64(v172, v169), a3);
											v178 = and_r(v161, v177);
											v179 = bsl_w(v178, v170, v152);
											v180 = bic_r(v161, v61);
											v181 = any(&v180);
											if v181 {
												v185 = bsl_w(v180, add64(v150, splat64(1u64 as u64)), v150);
												(v149, v150, v151, v152) = (v180, v185, v169, v179);
												continue 'l41;
											} else {
												v146 = v179;
												break 'b42;
											}
										} else {
											v146 = v152;
											break 'b42;
										}
									} else {
										v146 = v152;
										break 'b42;
									}
								}
							} else {
								v146 = v84;
								break 'b42;
							}
						}
						v147 = any(&v127);
						if v147 {
							'b58: {
								v189 = ceq_r(v33, splat(2u32 as u32));
								v190 = and_r(v127, v189);
								v191 = bic_r(v127, v189);
								v192 = any(&v190);
								if v192 {
									(v200, v201, v202) = (v190, splat64(0u64 as u64), v146);
									'l57: loop {
										v203 = any(&v200);
										if v203 {
											v205 = lt64(v201, v56);
											v206 = v205;
											v207 = and_r(v200, v206);
											v208 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v210 = and_r(v205, v208);
											v211 = and_r(v200, v210);
											v212 = any(&v211);
											if v212 {
												v215 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v211, v16);
												v216 = v215;
												v217 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v211, v16);
												v221 = eq64(v216, a3);
												v222 = and_r(v211, v221);
												v223 = bsl_w(v222, v217, v202);
												v224 = bic_r(v211, v61);
												v225 = any(&v224);
												if v225 {
													v229 = bsl_w(v224, add64(v201, splat64(1u64 as u64)), v201);
													(v200, v201, v202) = (v224, v229, v223);
													continue 'l57;
												} else {
													v197 = v223;
													break 'b58;
												}
											} else {
												v197 = v202;
												break 'b58;
											}
										} else {
											v197 = v202;
											break 'b58;
										}
									}
								} else {
									v197 = v146;
									break 'b58;
								}
							}
							v198 = orr_r(v61, v191);
							(v131, v132) = (v198, v197);
							break 'b38;
						} else {
							(v131, v132) = (v61, v146);
							break 'b38;
						}
					} else {
						(v131, v132) = (v61, v84);
						break 'b38;
					}
				}
				v133 = bic_r(v62, v131);
				v134 = any(&v133);
				if v134 {
					v232 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
					v235 = and_r(v133, v234);
					v236 = orr_r(v131, v235);
					v237 = bic_r(v133, v236);
					v238 = any(&v237);
					if v238 {
						(((a4 as u64)) as *mut u64).write_unaligned((l64(v132)[last(&v237)] as u64));
						v242 = bsl_r(v237, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v37 = v242;
						break 'b5;
					} else {
						v37 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v37 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v37 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v37 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v37;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i710e603466dcbbb0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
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
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = v115.wrapping_add(352u64);
			v117 = fla(cx.fp as u64 + 20096, 144);
			v118 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
			(((v116 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v95)] as u64));
			v122 = fla(cx.fp as u64 + 20084, 144);
			v123 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
			v124 = (((cx.fp as u64 + 20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v115, v124);
			return ;
		} else {
			return ;
		}
	}
}

