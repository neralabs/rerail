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
pub(super) unsafe fn i96ea396b612af7e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v282: u64;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v333: bool;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v348: u64;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v353: R<1>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v181: bool;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v474: bool;
	let mut v526: u64;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v365: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v387: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v544: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v562: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v626: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v651: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v665: bool;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v608: R<1>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v781: bool;
	let mut v691: bool;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v696: R<1>;
	let mut v697: R<2>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v799: R<1>;
	let mut v711: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v812: R<1>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v822: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v854: R<1>;
	let mut v771: R<1>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v3, v39), 1);
		v43 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = id6ee9e637a67abfd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = i99159d69acd85455(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = i9d34b7a27958717a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v14 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v14 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = i99159d69acd85455(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla(cx.fp as u64 + 12288, 368);
							v168 = fla(cx.fp as u64 + 24064, 368);
							ibd4e19bb254bc060(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v129, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v129, 368);
							i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, splat64(a0 as u64), v167, v43, v144);
							v174 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v167);
							(v176, v177, v178, v179, v180) = (v129, v174, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b62: {
									v181 = any(&v176);
									if v181 {
										v190 = cne_r(v177, splat(4294967295u32 as u32));
										v191 = and_r(v176, v190);
										v192 = any(&v191);
										if v192 {
											'b81: {
												v195 = and_r(v191, v133);
												v196 = any(&v195);
												if v196 {
													'b87: {
														v199 = cge_r(v177, v143);
														v200 = v199;
														v201 = bic_r(v195, v200);
														v202 = any(&v201);
														if v202 {
															v212 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v201, a0, v122, v177);
															v214 = bsl_r(v201, ceq_r(v212, R([vdupq_n_u32(0); 1])), v199);
															v217 = v214;
															break 'b87;
														} else {
															v217 = v199;
															break 'b87;
														}
													}
													v218 = bsl_r(v195, v217, v115);
													v205 = v218;
													break 'b81;
												} else {
													v205 = v115;
													break 'b81;
												}
											}
											'b98: {
												v206 = v205;
												v207 = and_r(v191, v206);
												v208 = bic_r(v191, v207);
												v209 = bic_r(v208, v178);
												v210 = any(&v209);
												if v210 {
													v220 = i8c0dbfe94e57c5ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v209, a0, a1, v43, v77, v177);
													v222 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
													v223 = and_r(v209, v222);
													v224 = orr_r(v207, v223);
													v225 = bic_r(v209, v224);
													v226 = bic_r(v225, v178);
													v227 = any(&v226);
													if v227 {
														'b115: {
															v236 = cne_r(v144, splat(4294967295u32 as u32));
															v237 = v236;
															v238 = and_r(v226, v237);
															v239 = any(&v238);
															if v239 {
																v242 = i289123c4d27c5f10(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v238, a0, v32, v78, v43, v144, v77, v177, v166);
																v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 1])), v236);
																v247 = v244;
																break 'b115;
															} else {
																v247 = v236;
																break 'b115;
															}
														}
														v248 = v247;
														v249 = and_r(v226, v248);
														v250 = orr_r(v224, v249);
														v251 = bic_r(v226, v250);
														v252 = bic_r(v251, v178);
														v253 = any(&v252);
														if v253 {
															v255 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v252, splat64(a0 as u64), a1, v177, splat((1i64 as i32) as u32), splat64(a3 as u64), splat(a4 as u32), v179);
															v256 = bsl_r(v252, v255, v179);
															if a2 {
																v259 = bsl_r(v252, v255, v180);
																v260 = orr_r(v178, v252);
																(v230, v231, v232) = (v260, v256, v259);
																break 'b98;
															} else {
																(v230, v231, v232) = (v178, v256, v180);
																break 'b98;
															}
														} else {
															(v230, v231, v232) = (v178, v179, v180);
															break 'b98;
														}
													} else {
														(v230, v231, v232) = (v178, v179, v180);
														break 'b98;
													}
												} else {
													(v230, v231, v232) = (v178, v179, v180);
													break 'b98;
												}
											}
											v233 = bic_r(v191, v230);
											v234 = any(&v233);
											if v234 {
												v263 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v233, v167);
												v264 = bsl_r(v233, v263, v177);
												(v176, v177, v178, v179, v180) = (v233, v264, v230, v231, v232);
												continue 'l47;
											} else {
												(v183, v184, v185) = (v230, v231, v232);
												break 'b62;
											}
										} else {
											(v183, v184, v185) = (v178, v179, v180);
											break 'b62;
										}
									} else {
										(v183, v184, v185) = (v178, v179, v180);
										break 'b62;
									}
								}
								v186 = bic_r(v129, v183);
								v187 = any(&v186);
								if v187 {
									'b90: {
										v268 = cne_r(v144, splat(4294967295u32 as u32));
										v269 = and_r(v186, v268);
										v270 = bic_r(v186, v268);
										v271 = any(&v269);
										if v271 {
											v274 = i3f5c2e42797bc151(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v269, a0, a1, v144, a2, a3, a4, v184);
											v277 = v274;
											break 'b90;
										} else {
											v277 = splat(v14 as u32);
											break 'b90;
										}
									}
									v279 = bsl_r(v186, bsl_r(v270, v184, v277), v185);
									v280 = orr_r(v183, v186);
									(v86, v87, v88) = (v280, v279, v184);
									break 'b8;
								} else {
									(v86, v87, v88) = (v183, v185, v184);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v282 = a0.wrapping_add(208u64);
					v283 = ic75b357c9a7b31de(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v89, v32, v282, v43);
					v285 = cne_r(v283, splat(4294967295u32 as u32));
					v286 = and_r(v89, v285);
					v287 = any(&v286);
					if v287 {
						v290 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 16], &v286, 48);
						v292 = fla(cx.fp as u64 + 36872, 48);
						v293 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v298 = lda_u32(add64(v293, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v283)), R([vdupq_n_u32(0); 1]))), v286);
						v299 = i4b9c873d0007d9cd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v286, v282, v283);
						v301 = cge_r(v298, v299);
						v302 = and_r(v286, v301);
						v303 = bsl_r(v302, splat(0u32 as u32), v87);
						v304 = orr_r(v86, v302);
						v305 = bic_r(v286, v304);
						v306 = any(&v305);
						if v306 {
							v315 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v282 as u64); 16], &v305, 48);
							v317 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v318 = fla(cx.fp as u64 + 42520, 48);
							v319 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v324 = lda_u32(add64(v317, mul64(cat_w(add_r(v319, v283), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v305);
							v325 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v305, a0, v324);
							(v328, v329, v330, v331, v332) = (v305, v298, v304, v88, v303);
							'l26: loop {
								'b38: {
									v333 = any(&v328);
									if v333 {
										v343 = clt_r(v329, v299);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											'b48: {
												v348 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, a0);
												if ((v348 != 0u64)) {
													{ let b = bits(&v344); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v348.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v356 = i3b4e06a9f38feb98(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, splat64(a0 as u64), a1, v325, v329);
												v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
												v359 = and_r(v344, v358);
												v360 = bic_r(v344, v359);
												v361 = bic_r(v360, v330);
												v362 = any(&v361);
												if v362 {
													v365 = lda_u64(add64(v325, splat64(600u64 as u64)), v361);
													v371 = lda_u32(add64(v325, add64(v365, cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 1])))), v361);
													v372 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v361, splat64(a0 as u64), a1, v329, v371, splat64(a3 as u64), splat(a4 as u32), v331);
													v373 = bsl_r(v361, v372, v331);
													if a2 {
														v382 = bsl_r(v361, v372, v332);
														v383 = orr_r(v330, v361);
														(v376, v377, v378) = (v383, v373, v382);
														break 'b65;
													} else {
														(v376, v377, v378) = (v330, v373, v332);
														break 'b65;
													}
												} else {
													(v376, v377, v378) = (v330, v331, v332);
													break 'b65;
												}
											}
											v379 = bic_r(v344, v376);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329, v330, v331, v332) = (v379, v387, v376, v377, v378);
												continue 'l26;
											} else {
												(v335, v336, v337) = (v376, v377, v378);
												break 'b38;
											}
										} else {
											(v335, v336, v337) = (v330, v331, v332);
											break 'b38;
										}
									} else {
										(v335, v336, v337) = (v330, v331, v332);
										break 'b38;
									}
								}
								v338 = bic_r(v305, v335);
								v339 = bsl_r(v338, v336, v337);
								v340 = orr_r(v335, v338);
								(v309, v310, v311) = (v340, v339, v336);
								break 'b23;
							}
						} else {
							(v309, v310, v311) = (v304, v303, v88);
							break 'b23;
						}
					} else {
						(v309, v310, v311) = (v86, v87, v88);
						break 'b23;
					}
				}
				v312 = bic_r(v89, v309);
				v313 = any(&v312);
				if v313 {
					v390 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 16], &v312, 48);
					v392 = fla(cx.fp as u64 + 36896, 48);
					v393 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v312, v395);
					v397 = fla(cx.fp as u64 + 36900, 48);
					v398 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v403 = and_r(v312, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v310);
					v405 = orr_r(v309, v403);
					v406 = bic_r(v312, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = i57caa57c11580bd9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0);
							v433 = v431;
							v434 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 1]), v433);
							v436 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v435, splat(if v432 { u32::MAX } else { 0 }));
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 1])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla(cx.fp as u64 + 12544, 368);
									v461 = fla(cx.fp as u64 + 24320, 368);
									i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v416);
									v463 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v450, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v450, 368);
									v466 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v311, v448);
									'l49: loop {
										'b68: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b84: {
														v489 = i8c0dbfe94e57c5ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 1]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = if88017e91c645348(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 1])), v490);
															v501 = v498;
															break 'b84;
														} else {
															v501 = v490;
															break 'b84;
														}
													}
													'b101: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), splat(a4 as u32), v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b101;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b101;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b101;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l49;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b68;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b68;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b68;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v311, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v311, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b69: {
								v526 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v457, a0);
								v527 = v434;
								v528 = and_r(v457, v527);
								v529 = bic_r(v457, v527);
								v530 = any(&v528);
								if v530 {
									v533 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v528, a0, v422);
									v536 = v533;
									break 'b69;
								} else {
									v536 = splat(v14 as u32);
									break 'b69;
								}
							}
							v537 = bsl_r(v529, v423, v536);
							(v539, v540, v541, v542, v543) = (v457, v423, v454, v455, v456);
							'l78: loop {
								'b95: {
									v544 = any(&v539);
									if v544 {
										v553 = clt_r(v540, v537);
										v554 = and_r(v539, v553);
										v555 = any(&v554);
										if v555 {
											'b112: {
												if ((v526 != 0u64)) {
													{ let b = bits(&v554); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v565 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v554, a0, v422, v540);
												v566 = ceq_r(v565, R([vdupq_n_u32(0); 1]));
												v567 = v566;
												v568 = bic_r(v554, v567);
												v569 = any(&v568);
												if v569 {
													v571 = i8c0dbfe94e57c5ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v43, v422, v540);
													v573 = bsl_r(v568, ceq_r(v571, R([vdupq_n_u32(0); 1])), v566);
													v576 = v573;
													break 'b121;
												} else {
													v576 = v566;
													break 'b121;
												}
											}
											'b131: {
												v577 = v576;
												v578 = bic_r(v554, v577);
												v579 = any(&v578);
												if v579 {
													v581 = if88017e91c645348(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, a0, a1, v43, v540, (1i64 as i32));
													v583 = bsl_r(v578, ceq_r(v581, R([vdupq_n_u32(0); 1])), v576);
													v586 = v583;
													break 'b131;
												} else {
													v586 = v576;
													break 'b131;
												}
											}
											'b140: {
												v587 = v586;
												v588 = and_r(v554, v587);
												v589 = bic_r(v554, v588);
												v590 = bic_r(v589, v541);
												v591 = any(&v590);
												if v591 {
													v593 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v590, splat64(a0 as u64), a1, v540, v433, splat64(a3 as u64), splat(a4 as u32), v542);
													v594 = bsl_r(v590, v593, v542);
													if a2 {
														v603 = bsl_r(v590, v593, v543);
														v604 = orr_r(v541, v590);
														(v597, v598, v599) = (v604, v594, v603);
														break 'b140;
													} else {
														(v597, v598, v599) = (v541, v594, v543);
														break 'b140;
													}
												} else {
													(v597, v598, v599) = (v541, v542, v543);
													break 'b140;
												}
											}
											v600 = bic_r(v554, v597);
											v601 = any(&v600);
											if v601 {
												v608 = bsl_r(v600, add_r(v540, splat(1u32 as u32)), v540);
												(v539, v540, v541, v542, v543) = (v600, v608, v597, v598, v599);
												continue 'l78;
											} else {
												(v546, v547, v548) = (v597, v598, v599);
												break 'b95;
											}
										} else {
											(v546, v547, v548) = (v541, v542, v543);
											break 'b95;
										}
									} else {
										(v546, v547, v548) = (v541, v542, v543);
										break 'b95;
									}
								}
								v549 = bic_r(v457, v546);
								v550 = any(&v549);
								if v550 {
									v611 = ceq_r(v416, splat(4294967295u32 as u32));
									v614 = orr_r(v611, ceq_r(v436, R([vdupq_n_u32(0); 1])));
									v615 = and_r(v549, v614);
									v616 = bsl_r(v615, v547, v548);
									v617 = orr_r(v546, v615);
									v618 = bic_r(v549, v617);
									v619 = any(&v618);
									if v619 {
										(v624, v625) = (v618, v422);
										'l118: loop {
											'b130: {
												v626 = any(&v624);
												if v626 {
													v633 = cne_r(v625, splat(4294967295u32 as u32));
													v636 = and_r(v633, cne_r(v625, v416));
													v637 = and_r(v624, v636);
													v638 = any(&v637);
													if v638 {
														v641 = fla(cx.fp as u64 + 13056, 80);
														ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v637, a0, v625);
														v643 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v637, 80);
														v646 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v647 = bsl_r(v637, v646, v625);
														v648 = bic_r(v637, v617);
														(v624, v625) = (v648, v647);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v629 = ceq_r(v625, v416);
												v630 = and_r(v618, v629);
												v631 = any(&v630);
												if v631 {
													v651 = bsl_r(v630, v422, v625);
													(v660, v661, v662, v663, v664) = (v630, v651, v617, v547, v616);
													'l136: loop {
														'b149: {
															v665 = any(&v660);
															if v665 {
																v672 = cne_r(v661, v416);
																v673 = and_r(v660, v672);
																v674 = any(&v673);
																if v674 {
																	v677 = fla(cx.fp as u64 + 13056, 80);
																	v678 = fla(cx.fp as u64 + 15616, 80);
																	ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, a0, v661);
																	v680 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v673, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v673, 80);
																	v683 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, v677);
																	(v686, v687, v688, v689, v690) = (v673, splat(0u32 as u32), v662, v663, v664);
																	'l151: loop {
																		'b161: {
																			v691 = any(&v686);
																			if v691 {
																				v702 = clt_r(v687, v683);
																				v703 = and_r(v686, v702);
																				v704 = any(&v703);
																				if v704 {
																					'b167: {
																						if ((v526 != 0u64)) {
																							{ let b = bits(&v703); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v714 = i176a078bf40e09d2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, splat64(a0 as u64), v677, v687);
																						v715 = ceq_r(v714, splat(4294967295u32 as u32));
																						v717 = orr_r(v715, cge_r(v714, v423));
																						v718 = v717;
																						v719 = bic_r(v703, v718);
																						v720 = any(&v719);
																						if v720 {
																							v722 = fla(cx.fp as u64 + 13108, 80);
																							v723 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v724 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v719, a0, v723, v714);
																							v726 = bsl_r(v719, ceq_r(v724, R([vdupq_n_u32(0); 1])), v717);
																							v729 = v726;
																							break 'b173;
																						} else {
																							v729 = v717;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v730 = v729;
																						v731 = bic_r(v703, v730);
																						v732 = any(&v731);
																						if v732 {
																							v734 = i8c0dbfe94e57c5ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v731, a0, a1, v43, v416, v714);
																							v736 = bsl_r(v731, ceq_r(v734, R([vdupq_n_u32(0); 1])), v729);
																							v739 = v736;
																							break 'b179;
																						} else {
																							v739 = v729;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v740 = v739;
																						v741 = bic_r(v703, v740);
																						v742 = any(&v741);
																						if v742 {
																							v744 = if88017e91c645348(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v741, a0, a1, v43, v714, (-1i64 as i32));
																							v746 = bsl_r(v741, ceq_r(v744, R([vdupq_n_u32(0); 1])), v739);
																							v749 = v746;
																							break 'b185;
																						} else {
																							v749 = v739;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v750 = v749;
																						v751 = and_r(v703, v750);
																						v752 = bic_r(v703, v751);
																						v753 = bic_r(v752, v688);
																						v754 = any(&v753);
																						if v754 {
																							v756 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v753, splat64(a0 as u64), a1, v714, v435, splat64(a3 as u64), splat(a4 as u32), v689);
																							v757 = bsl_r(v753, v756, v689);
																							if a2 {
																								v766 = bsl_r(v753, v756, v690);
																								v767 = orr_r(v688, v753);
																								(v760, v761, v762) = (v767, v757, v766);
																								break 'b195;
																							} else {
																								(v760, v761, v762) = (v688, v757, v690);
																								break 'b195;
																							}
																						} else {
																							(v760, v761, v762) = (v688, v689, v690);
																							break 'b195;
																						}
																					}
																					v763 = bic_r(v703, v760);
																					v764 = any(&v763);
																					if v764 {
																						v771 = bsl_r(v763, add_r(v687, splat(1u32 as u32)), v687);
																						(v686, v687, v688, v689, v690) = (v763, v771, v760, v761, v762);
																						continue 'l151;
																					} else {
																						(v693, v694, v695) = (v760, v761, v762);
																						break 'b161;
																					}
																				} else {
																					(v693, v694, v695) = (v688, v689, v690);
																					break 'b161;
																				}
																			} else {
																				(v693, v694, v695) = (v688, v689, v690);
																				break 'b161;
																			}
																		}
																		v696 = bic_r(v673, v693);
																		v697 = fla(cx.fp as u64 + 13108, 80);
																		v698 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v699 = bsl_r(v696, v698, v661);
																		(v660, v661, v662, v663, v664) = (v696, v699, v693, v694, v695);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v667 = bic_r(v630, v662);
														v668 = bsl_r(v667, v663, v664);
														v669 = orr_r(v662, v667);
														(v654, v655, v656) = (v669, v663, v668);
														break 'b137;
													}
												} else {
													(v654, v655, v656) = (v617, v547, v616);
													break 'b137;
												}
											}
											v657 = bic_r(v618, v654);
											v658 = any(&v657);
											if v658 {
												(v776, v777, v778, v779, v780) = (v657, splat(0u32 as u32), v654, v655, v656);
												'l150: loop {
													'b158: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(v777, v423);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b166: {
																	if ((v526 != 0u64)) {
																		{ let b = bits(&v791); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v802 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v416, v777);
																	v803 = ceq_r(v802, R([vdupq_n_u32(0); 1]));
																	v804 = v803;
																	v805 = bic_r(v791, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v805, a0, v422, v777);
																		v809 = bsl_r(v805, v808, v803);
																		v812 = v809;
																		break 'b172;
																	} else {
																		v812 = v803;
																		break 'b172;
																	}
																}
																'b178: {
																	v813 = v812;
																	v814 = bic_r(v791, v813);
																	v815 = any(&v814);
																	if v815 {
																		v817 = i8c0dbfe94e57c5ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v814, a0, a1, v43, v416, v777);
																		v819 = bsl_r(v814, ceq_r(v817, R([vdupq_n_u32(0); 1])), v812);
																		v822 = v819;
																		break 'b178;
																	} else {
																		v822 = v812;
																		break 'b178;
																	}
																}
																'b184: {
																	v823 = v822;
																	v824 = bic_r(v791, v823);
																	v825 = any(&v824);
																	if v825 {
																		v827 = if88017e91c645348(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v824, a0, a1, v43, v777, (-1i64 as i32));
																		v829 = bsl_r(v824, ceq_r(v827, R([vdupq_n_u32(0); 1])), v822);
																		v832 = v829;
																		break 'b184;
																	} else {
																		v832 = v822;
																		break 'b184;
																	}
																}
																'b192: {
																	v833 = v832;
																	v834 = and_r(v791, v833);
																	v835 = bic_r(v791, v834);
																	v836 = bic_r(v835, v778);
																	v837 = any(&v836);
																	if v837 {
																		v839 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v836, splat64(a0 as u64), a1, v777, v435, splat64(a3 as u64), splat(a4 as u32), v779);
																		v840 = bsl_r(v836, v839, v779);
																		if a2 {
																			v849 = bsl_r(v836, v839, v780);
																			v850 = orr_r(v778, v836);
																			(v843, v844, v845) = (v850, v840, v849);
																			break 'b192;
																		} else {
																			(v843, v844, v845) = (v778, v840, v780);
																			break 'b192;
																		}
																	} else {
																		(v843, v844, v845) = (v778, v779, v780);
																		break 'b192;
																	}
																}
																v846 = bic_r(v791, v843);
																v847 = any(&v846);
																if v847 {
																	v854 = bsl_r(v846, add_r(v777, splat(1u32 as u32)), v777);
																	(v776, v777, v778, v779, v780) = (v846, v854, v843, v844, v845);
																	continue 'l150;
																} else {
																	(v783, v784, v785) = (v843, v844, v845);
																	break 'b158;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b158;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b158;
														}
													}
													v786 = bic_r(v657, v783);
													v787 = bsl_r(v786, v784, v785);
													v62 = v787;
													break 'b5;
												}
											} else {
												v62 = v656;
												break 'b5;
											}
										}
									} else {
										v62 = v616;
										break 'b5;
									}
								} else {
									v62 = v548;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v310;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9726c03ee3736692(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v60: R<1>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v13 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v13 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 1])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9734ebffe5d37c9f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v59: R<1>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
							v47 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a3, v46);
							v48 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = iac0cbfc76b3b9f11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9755596a7e7e6949(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: u32;
	let mut v52: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v71: u32;
	let mut v78: u32;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	'b3: {
		v4 = k;
		v27 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(4u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v34), 1);
		v38 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v27, v37);
		v39 = ceq_r(v38, splat(4294967295u32 as u32));
		v40 = v39;
		v41 = bic_r(v4, v40);
		v42 = any(&v41);
		if v42 {
			v45 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v52 = (((v31.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v45.wrapping_mul(v33).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v59 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v52).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = bsl_r(v41, cne_r(splat(v59 as u32), v38), v39);
			v64 = v61;
			break 'b3;
		} else {
			v64 = v39;
			break 'b3;
		}
	}
	'b6: {
		v65 = v64;
		v66 = bic_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			v69 = a0.wrapping_add(208u64);
			v71 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v78 = (((v31.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v71.wrapping_mul(v33).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v79 = i9048035516816b84(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v66, v69, v78);
			v81 = bsl_r(v66, splat(if ((!v79)) { u32::MAX } else { 0 }), v64);
			v84 = v81;
			break 'b6;
		} else {
			v84 = v64;
			break 'b6;
		}
	}
	'b11: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = bic_r(v4, v86);
		v88 = any(&v87);
		if v88 {
			v93 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32))));
			v96 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v87, v93), 1);
			v98 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v31.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v98.wrapping_mul(v33).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v107 = ceq_r(v96, splat(4294967295u32 as u32));
			v108 = and_r(v87, v107);
			v109 = orr_r(v86, v108);
			v110 = bic_r(v87, v109);
			v111 = any(&v110);
			if v111 {
				(v118, v119, v120, v121) = (v110, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v109);
				'l12: loop {
					'b17: {
						v122 = any(&v118);
						if v122 {
							v129 = add_r(a2, splat(8u32 as u32));
							v132 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v118, v129), 1);
							v134 = clt_r(v119, v132);
							v135 = and_r(v118, v134);
							v136 = any(&v135);
							if v136 {
								'b20: {
									v142 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v119))));
									v145 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v135, v142), 1);
									v146 = ceq_r(v145, splat(3u32 as u32));
									v147 = v146;
									v148 = and_r(v135, v147);
									v149 = any(&v148);
									if v149 {
										v152 = ie2919a737bf48287(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v148, a0, v27, v38, v96, v105, v119);
										v153 = add_r(v142, splat(4u32 as u32));
										v156 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v148, v153), 1);
										v159 = ie2919a737bf48287(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v148, a0, v27, v38, v96, v105, and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v161 = bsl_r(v148, ne64(v152, v159), v146);
										v164 = v161;
										break 'b20;
									} else {
										v164 = v146;
										break 'b20;
									}
								}
								'b25: {
									v165 = v164;
									v166 = and_r(v135, v165);
									v167 = bsl_r(v166, splat(if false { u32::MAX } else { 0 }), v120);
									v168 = orr_r(v121, v166);
									v169 = bic_r(v135, v168);
									v170 = any(&v169);
									if v170 {
										'b26: {
											v172 = ceq_r(v145, splat(4u32 as u32));
											v174 = orr_r(v172, ceq_r(v145, splat(5u32 as u32)));
											v175 = v174;
											v176 = and_r(v169, v175);
											v177 = any(&v176);
											if v177 {
												v185 = ie2919a737bf48287(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v176, a0, v27, v38, v96, v105, v119);
												v186 = add_r(v142, splat(8u32 as u32));
												v189 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v176, v186), 1);
												v190 = cat_w(v189, R([vdupq_n_u32(0); 1]));
												v191 = add_r(v142, splat(12u32 as u32));
												v194 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v176, v191), 1);
												v200 = bsl_r(v176, ne64(v185, orr_r(v190, shl64(cat_w(v194, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v174);
												v203 = v200;
												break 'b26;
											} else {
												v203 = v174;
												break 'b26;
											}
										}
										v204 = v203;
										v205 = and_r(v169, v204);
										v206 = bsl_r(v205, splat(if false { u32::MAX } else { 0 }), v167);
										v207 = orr_r(v168, v205);
										(v180, v181) = (v207, v206);
										break 'b25;
									} else {
										(v180, v181) = (v168, v167);
										break 'b25;
									}
								}
								v182 = bic_r(v135, v180);
								v183 = any(&v182);
								if v183 {
									v210 = bsl_r(v182, add_r(v119, splat(1u32 as u32)), v119);
									(v118, v119, v120, v121) = (v182, v210, v181, v180);
									continue 'l12;
								} else {
									(v124, v125) = (v180, v181);
									break 'b17;
								}
							} else {
								(v124, v125) = (v121, v120);
								break 'b17;
							}
						} else {
							(v124, v125) = (v121, v120);
							break 'b17;
						}
					}
					v126 = bic_r(v110, v124);
					v127 = bsl_r(v126, splat(if true { u32::MAX } else { 0 }), v125);
					v114 = v127;
					break 'b11;
				}
			} else {
				v114 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v114 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v114;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i975bd4cd15a67115(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1)] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					ife74c4ef975b5ccb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i975c224a6663113a(cx: Cx) {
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
	ia4c3f0077a53da30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i976338bd80ecea72(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = (l64(a1)[first(&v1)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla(cx.fp as u64 + 9216, 4);
			v19 = fla(cx.fp as u64 + 9472, 4);
			v20 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, splat(a2 as u32), v18, v19);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(16 * r))));
					v33 = cne_r(v31, splat(4294967295u32 as u32));
					v34 = and_r(v24, v33);
					v35 = bic_r(v24, v33);
					v36 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(16 * r))));
					v37 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9216)) as *const u32).add(16 * r))));
					v38 = bsl_r(v35, v37, v36);
					v40 = ceq_r(v38, splat(4294967295u32 as u32));
					v41 = bic_r(v24, v40);
					v42 = any(&v41);
					if v42 {
						v45 = i43efed88dc229c2b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a0, v38, splat64(0u64 as u64), splat(0u32 as u32));
						v46 = bsl_w(v41, v45, splat64(0u64 as u64));
						v49 = v46;
						break 'b8;
					} else {
						v49 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v50 = bsl_w(v24, v49, splat64(0u64 as u64));
				v29 = v50;
				break 'b5;
			} else {
				v29 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v27 = i37811205f363106b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, v11, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97853730c3efdf28(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 368);
	v7 = fla(cx.fp as u64 + 18176, 368);
	i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 59904, 368);
	cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 59904), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
	v12 = fla(cx.fp as u64 + 6704, 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 30208, 368);
	cpy(at((cx.fp as u64 + 30208), iota(0), 368), at((cx.fp as u64 + 6400), iota(0), 368), &v0, 368);
	return ;
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97965c07250a4063(cx: Cx) {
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
	i3580e37a40dbc290(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d2d83280f3a599(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i77a379eb0d6585e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97dae970aa8c10a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v182: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v188: u64;
	let mut v190: u32;
	let mut v237: bool;
	let mut v195: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v202: u32;
	let mut v212: u32;
	let mut v220: u32;
	let mut v229: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (cx.fp as u64 + 7936);
	v69 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v71 = (cx.fp as u64 + 39424);
	{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v69 as u64) as *mut u8, 176); }
	{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v68 as u64) as *mut u8, 176); }
	v74 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v78 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v66) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v96 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v101 = (((v92.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v96, splat(v101 as u32));
			v103 = v102;
			v104 = bic_r(v18, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v108 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v109 = (v108 != 0u32);
					if v109 {
						v124 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v122 = bsl_r(v104, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
						v124 = v122;
						break 'b8;
					}
				}
				v125 = bsl_r(v104, v124, v102);
				v112 = v125;
				break 'b7;
			} else {
				v112 = v102;
				break 'b7;
			}
		}
		v113 = v112;
		v114 = and_r(v18, v113);
		v115 = bic_r(v18, v114);
		v116 = any(&v115);
		if v116 {
			'b15: {
				v128 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v128);
				v131 = (((v85.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v131 != 0u32)) {
					'b16: {
						(((v129.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						v147 = v129.wrapping_add(352u64);
						v149 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						if ((v149 != 0u32)) {
							v182 = 1u32;
							break 'b16;
						} else {
							v182 = 0u32;
							break 'b16;
						}
					}
					'b23: {
						(((v147 as u64)) as *mut u32).write_unaligned(v182);
						(((v129.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = v129.wrapping_add(364u64);
						v190 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v190 == 1u32)) {
							v195 = 0u32;
							break 'b23;
						} else {
							v195 = 1u32;
							break 'b23;
						}
					}
					'b29: {
						(((v188 as u64)) as *mut u32).write_unaligned(v195);
						(((v129.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						if v116 {
							v202 = 0u32;
							'l28: loop {
								(((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v116 {
									v212 = v202.wrapping_add(1u32);
									if v116 {
										if ((v212 < 16u32)) {
											v202 = v212;
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
					if v116 {
						v220 = 0u32;
						'l36: loop {
							(((v129.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v220)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v116 {
								v229 = v220.wrapping_add(1u32);
								if v116 {
									if ((v229 < 8u32)) {
										v220 = v229;
										continue 'l36;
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
				} else {
					break 'b15;
				}
			}
			v154 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v154);
			v157 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v159);
			v162 = (((v82.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v162);
			v164 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v155, v160, v129, v163, v157);
			v166 = (((v155.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v167 = 4u32.wrapping_add(v166);
			v172 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v93, 2u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v167).wrapping_mul(v164)) as u64)) as u64));
			v174 = ceq_r(v172, R([vdupq_n_u32(0); 1]));
			v175 = and_r(v115, v174);
			v176 = orr_r(v114, v175);
			v177 = bic_r(v115, v176);
			v178 = any(&v177);
			if v178 {
				v237 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v93, 4u32, 384u64);
				if ((!v237)) {
					return ;
				} else {
					if v178 {
						v244 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v68, v244);
						v247 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v248 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v68, v247);
						(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v164);
						(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v167);
						(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v167);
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
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e950eb01a85238(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = fla(cx.fp as u64 + 20736, 368);
			i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v25 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v45 = v44;
							v46 = and_r(v38, v45);
							v47 = any(&v46);
							if v47 {
								v50 = lt64s(a4, v42);
								v51 = eq64(a4, v42);
								v56 = bsl_r(v46, ceq_r(orr_r(v50, and_r(v51, lt64s(a5, v43))), R([vdupq_n_u32(0); 1])), v44);
								v59 = v56;
								break 'b11;
							} else {
								v59 = v44;
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v38, v60);
							v62 = bic_r(v38, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v31, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v42, v32);
										v76 = eq64(v42, v32);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v43, v33))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v30, v31);
								v87 = bsl_w(v85, v42, v32);
								v88 = bsl_w(v85, v43, v33);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v90 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v91 = bsl_r(v38, v90, v30);
							(v29, v30, v31, v32, v33) = (v38, v91, v71, v72, v73);
							continue 'l4;
						} else {
							v27 = v71;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97ef0027ffda4034(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v6: R<1>;
	let mut v19: i64;
	let mut v32: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: i64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v165: bool;
	let mut v158: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v167: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v192: bool;
	let mut v335: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v354: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v289: R<2>;
	let mut v293: u64;
	let mut v330: R<1>;
	let mut v417: R<1>;
	let mut v297: R<2>;
	let mut v298: u64;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	v6 = k;
	v19 = 0i64;
	v32 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v36 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v37 = a0.wrapping_add(248u64);
	v38 = (((v37 as u64)) as *const u64).read_unaligned();
	v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v41 = i46fe6515e24ae508(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v37, v34, v39);
	v43 = ceq_r(v41, splat(0u32 as u32));
	v44 = and_r(v6, v43);
	v45 = bic_r(v6, v44);
	v46 = any(&v45);
	if v46 {
		'b5: {
			v48 = fla(cx.fp as u64 + 12544, 32);
			if ((v36 == 2u32)) {
				v53 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v40, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v56 = v53;
				break 'b5;
			} else {
				v56 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v57 = fla(cx.fp as u64 + 13568, 32);
			i2c9c1b01c7db8c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, v37, v39, 0u32, v56);
			v59 = fla(cx.fp as u64 + 42496, 32);
			cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v45, 32);
			cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v45, 32);
			v62 = mul_r(v40, splat(128u32 as u32));
			v63 = fla(cx.fp as u64 + 12560, 32);
			v64 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
			v65 = sub_r(v62, v64);
			v66 = fla(cx.fp as u64 + 12564, 32);
			v67 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v68 = add_r(v65, splat(128u32 as u32));
			v70 = clt_r(v67, v68);
			v71 = bic_r(v45, v70);
			v72 = bsl_r(v71, v68, v67);
			v73 = ceq_r(v41, splat(6u32 as u32));
			v74 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, splat(0u32 as u32));
			v75 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, splat(0u32 as u32), v73);
			v76 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v78 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, sub_r(v76, splat(1u32 as u32)));
			v79 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v81 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v45, splat64(a0 as u64), v48, sub_r(v79, splat(1u32 as u32)), v73);
			v82 = cgt_r(v65, splat(0u32 as u32));
			v83 = v82;
			v84 = and_r(v45, v83);
			v85 = bic_r(v45, v83);
			v86 = any(&v84);
			if v86 {
				v89 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v84, splat64(a0 as u64), v48, sub_r(v65, splat(1u32 as u32)));
				v92 = v89;
				break 'b8;
			} else {
				v92 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v93 = bsl_w(v85, splat64((0i64 as i64) as u64), v92);
			if v86 {
				v96 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v84, splat64(a0 as u64), v48, sub_r(v65, splat(1u32 as u32)), v73);
				v99 = v96;
				break 'b11;
			} else {
				v99 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v100 = bsl_w(v85, splat64((0i64 as i64) as u64), v99);
		(v102, v103) = (v45, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v104 = any(&v102);
				if v104 {
					v107 = clt_r(v103, v41);
					v108 = and_r(v102, v107);
					v109 = any(&v108);
					if v109 {
						v112 = fla(cx.fp as u64 + 15360, 48);
						v113 = cat_w(v103, R([vdupq_n_u32(0); 1]));
						v114 = mul64(v113, splat64(8u64 as u64));
						v115 = add64(v112, v114);
						v116 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v74, v75);
						sta_u64(v115, v108, v116);
						v118 = fla(cx.fp as u64 + 16896, 48);
						v119 = add64(v118, v114);
						v120 = lda_u64(v115, v108);
						v121 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v78, v81);
						v122 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
						v123 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v120, v121, v122);
						sta_u64(v119, v108, v123);
						v125 = fla(cx.fp as u64 + 18432, 48);
						sta_u64(add64(v125, v114), v108, splat64((9223372036854775807i64 as i64) as u64));
						v128 = fla(cx.fp as u64 + 19968, 48);
						v129 = add64(v128, v114);
						v130 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v129, v108, splat64(v130 as u64));
						v132 = fla(cx.fp as u64 + 21504, 48);
						v133 = add64(v132, v114);
						v134 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v103, v93, v100);
						sta_u64(v133, v108, v134);
						v136 = fla(cx.fp as u64 + 23040, 48);
						v137 = add64(v136, v114);
						sta_u64(v137, v108, splat64(((!0u64)) as u64));
						v140 = fla(cx.fp as u64 + 26112, 48);
						sta_u64(add64(v140, v114), v108, splat64((9223372036854775807i64 as i64) as u64));
						v143 = fla(cx.fp as u64 + 24576, 48);
						sta_u64(add64(v143, v114), v108, splat64(0u64 as u64));
						v146 = fla(cx.fp as u64 + 27648, 48);
						sta_u64(add64(v146, v114), v108, splat64(v130 as u64));
						v149 = fla(cx.fp as u64 + 29184, 24);
						sta_u32(add64(v149, mul64(v113, splat64(4u64 as u64))), v108, splat(0u32 as u32));
						v153 = bic_r(v108, v44);
						v154 = any(&v153);
						if v154 {
							v158 = bsl_r(v153, add_r(v103, splat(1u32 as u32)), v103);
							(v102, v103) = (v153, v158);
							continue 'l12;
						} else {
							(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
							break 'b17;
						}
					} else {
						(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
						break 'b17;
					}
				} else {
					(v161, v162, v163, v164) = (v45, v65, splat(if false { u32::MAX } else { 0 }), v82);
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v165 = any(&v161);
					if v165 {
						v170 = clt_r(v162, v72);
						v171 = and_r(v161, v170);
						v172 = any(&v171);
						if v172 {
							v175 = ifdd478f651b72477(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v171, splat64(a0 as u64), v48, v162);
							v176 = i43f0ec5c758bdc26(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v171, splat64(a0 as u64), v48, v162, v73);
							v177 = v175;
							v180 = sub64(v177, v176);
							v181 = eor_r(v175, v176);
							v187 = bsl_r(v171, orr_r(v163, and_r(v73, lt64s(and_r(v181, eor_r(v175, v180)), splat64((0i64 as i64) as u64)))), v163);
							(v190, v191) = (v171, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v192 = any(&v190);
									if v192 {
										v199 = clt_r(v191, v41);
										v200 = and_r(v190, v199);
										v201 = any(&v200);
										if v201 {
											'b42: {
												v204 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v191, v175, v176);
												v205 = fla(cx.fp as u64 + 18432, 48);
												v206 = cat_w(v191, R([vdupq_n_u32(0); 1]));
												v207 = mul64(v206, splat64(8u64 as u64));
												v208 = add64(v205, v207);
												v209 = lda_u64(v208, v200);
												v211 = lt64s(v204, v209);
												v212 = bic_r(v200, v211);
												v213 = lda_u64(v208, v212);
												sta_u64(v208, v200, bsl_w(v212, v213, v204));
												v216 = fla(cx.fp as u64 + 19968, 48);
												v217 = add64(v216, v207);
												v218 = lda_u64(v217, v200);
												v220 = lt64s(v218, v204);
												v221 = bic_r(v200, v220);
												v222 = lda_u64(v217, v221);
												sta_u64(v217, v200, bsl_w(v221, v222, v204));
												v225 = fla(cx.fp as u64 + 29184, 24);
												v227 = add64(v225, mul64(v206, splat64(4u64 as u64)));
												v228 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
												v229 = v228;
												v230 = bic_r(v200, v229);
												v231 = fla(cx.fp as u64 + 21504, 48);
												v232 = add64(v231, v207);
												v233 = lda_u64(v232, v230);
												v236 = orr_r(v228, ne64(v204, v233));
												v237 = bic_r(v200, v236);
												v238 = bsl_r(v237, splat(0u32 as u32), splat(1u32 as u32));
												v239 = lda_u32(v227, v200);
												sta_u32(v227, v200, add_r(v239, v238));
												sta_u64(v232, v200, v204);
												v243 = fla(cx.fp as u64 + 33536, 16);
												v244 = fla(cx.fp as u64 + 15360, 48);
												v246 = lda_u64(add64(v244, v207), v200);
												v247 = fla(cx.fp as u64 + 16896, 48);
												v249 = lda_u64(add64(v247, v207), v200);
												v250 = fla(cx.fp as u64 + 34048, 16);
												i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v204, v246, v162, v249);
												v252 = fla(cx.fp as u64 + 41984, 16);
												cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v200, 16);
												cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v200, 16);
												v255 = fla(cx.fp as u64 + 34560, 16);
												v256 = fla(cx.fp as u64 + 23040, 48);
												v257 = add64(v256, v207);
												v258 = lda_u64(v257, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v258, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v260 = fla(cx.fp as u64 + 34568, 16);
												v261 = fla(cx.fp as u64 + 26112, 48);
												v262 = add64(v261, v207);
												v263 = lda_u64(v262, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v263, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v265 = fla(cx.fp as u64 + 35072, 16);
												v266 = fla(cx.fp as u64 + 24576, 48);
												v267 = add64(v266, v207);
												v268 = lda_u64(v267, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v268, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v270 = fla(cx.fp as u64 + 35080, 16);
												v271 = fla(cx.fp as u64 + 27648, 48);
												v272 = add64(v271, v207);
												v273 = lda_u64(v272, v200);
												{ let i = words1(iota(0)); stj_u64(v200, v273, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v275 = fla(cx.fp as u64 + 35584, 16);
												v276 = (l64(v255)[first(&v200)] as u64);
												v278 = eq64(v255, splat64(v276 as u64));
												v279 = bic_r(v200, v278);
												v280 = (l64(v243)[first(&v200)] as u64);
												v282 = eq64(v243, splat64(v280 as u64));
												v283 = bic_r(v200, v282);
												v284 = orr_r(v279, v283);
												v285 = any(&v284);
												if v285 {
													ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v255, v243);
													v289 = fla(cx.fp as u64 + 38912, 16);
													cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v200, 16);
													break 'b42;
												} else {
													i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v276, v280);
													v293 = (cx.fp as u64 + 38912);
													cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v293 as u64); 16], &v200, 16);
													break 'b42;
												}
											}
											'b45: {
												cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v200, 16);
												v297 = fla(cx.fp as u64 + 36096, 16);
												v298 = (l64(v265)[first(&v200)] as u64);
												v300 = eq64(v265, splat64(v298 as u64));
												v301 = bic_r(v200, v300);
												v302 = orr_r(v301, v283);
												v303 = any(&v302);
												if v303 {
													i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v265, v243);
													v306 = fla(cx.fp as u64 + 38912, 16);
													cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v200, 16);
													break 'b45;
												} else {
													iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v298, v280);
													v310 = (cx.fp as u64 + 38912);
													cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v310 as u64); 16], &v200, 16);
													break 'b45;
												}
											}
											cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v200, 16);
											v314 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
											sta_u64(v257, v200, v314);
											v316 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
											sta_u64(v262, v200, v316);
											v318 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
											sta_u64(v267, v200, v318);
											v320 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
											sta_u64(v272, v200, v320);
											v322 = bic_r(v200, v44);
											v323 = any(&v322);
											if v323 {
												v326 = bsl_r(v322, add_r(v191, splat(1u32 as u32)), v191);
												(v190, v191) = (v322, v326);
												continue 'l25;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
								v194 = bic_r(v171, v44);
								v195 = bsl_r(v194, splat(if true { u32::MAX } else { 0 }), v164);
								v196 = any(&v194);
								if v196 {
									v330 = bsl_r(v194, add_r(v162, splat(1u32 as u32)), v162);
									(v161, v162, v163, v164) = (v194, v330, v187, v195);
									continue 'l17;
								} else {
									v167 = v187;
									break 'b24;
								}
							}
						} else {
							v167 = v163;
							break 'b24;
						}
					} else {
						v167 = v163;
						break 'b24;
					}
				}
				(v333, v334) = (v45, splat(0u32 as u32));
				'l26: loop {
					v335 = any(&v333);
					if v335 {
						v338 = clt_r(v334, v41);
						v339 = and_r(v333, v338);
						v340 = any(&v339);
						if v340 {
							v343 = fla(cx.fp as u64 + 37376, 104);
							cpy(at((cx.fp as u64 + 37376), iota(0), 104), [(v37 as u64); 16], &v339, 104);
							v345 = fla(cx.fp as u64 + 37412, 104);
							v346 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
							v347 = fla(cx.fp as u64 + 37464, 104);
							v348 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
							v354 = add_r(v346, mul_r(add_r(mul_r(add_r(mul_r(v39, v348), v40), splat(6u32 as u32)), v334), splat(64u32 as u32)));
							v356 = add64(splat64(v38 as u64), cat_w(v354, R([vdupq_n_u32(0); 1])));
							v357 = fla(cx.fp as u64 + 18432, 48);
							v358 = cat_w(v334, R([vdupq_n_u32(0); 1]));
							v359 = mul64(v358, splat64(8u64 as u64));
							v361 = lda_u64(add64(v357, v359), v339);
							{ let i = words1(v354); stj_u64(v339, v361, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v363 = add_r(v354, splat(8u32 as u32));
							v365 = add64(splat64(v38 as u64), cat_w(v363, R([vdupq_n_u32(0); 1])));
							v366 = fla(cx.fp as u64 + 19968, 48);
							v368 = lda_u64(add64(v366, v359), v339);
							{ let i = words1(v363); stj_u64(v339, v368, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v370 = add_r(v354, splat(16u32 as u32));
							v372 = add64(splat64(v38 as u64), cat_w(v370, R([vdupq_n_u32(0); 1])));
							v373 = fla(cx.fp as u64 + 23040, 48);
							v375 = lda_u64(add64(v373, v359), v339);
							{ let i = words1(v370); stj_u64(v339, v375, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v377 = add_r(v354, splat(24u32 as u32));
							v379 = add64(splat64(v38 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
							v380 = fla(cx.fp as u64 + 26112, 48);
							v382 = lda_u64(add64(v380, v359), v339);
							{ let i = words1(v377); stj_u64(v339, v382, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v384 = add_r(v354, splat(32u32 as u32));
							v386 = add64(splat64(v38 as u64), cat_w(v384, R([vdupq_n_u32(0); 1])));
							v387 = fla(cx.fp as u64 + 24576, 48);
							v389 = lda_u64(add64(v387, v359), v339);
							{ let i = words1(v384); stj_u64(v339, v389, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v391 = add_r(v354, splat(40u32 as u32));
							v393 = add64(splat64(v38 as u64), cat_w(v391, R([vdupq_n_u32(0); 1])));
							v394 = fla(cx.fp as u64 + 27648, 48);
							v396 = lda_u64(add64(v394, v359), v339);
							{ let i = words1(v391); stj_u64(v339, v396, |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v398 = add_r(v354, splat(56u32 as u32));
							v400 = add64(splat64(v38 as u64), cat_w(v398, R([vdupq_n_u32(0); 1])));
							v401 = fla(cx.fp as u64 + 29184, 24);
							v404 = lda_u32(add64(v401, mul64(v358, splat64(4u64 as u64))), v339);
							v407 = and_r(ceq_r(v334, splat(0u32 as u32)), v167);
							v408 = bic_r(v339, v407);
							{ let i = words1(v398); stj_u32(v339, orr_r(v404, bsl_r(v408, splat(0u32 as u32), splat(65536u32 as u32))), |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v412 = bic_r(v339, v44);
							v413 = any(&v412);
							if v413 {
								v417 = bsl_r(v412, add_r(v334, splat(1u32 as u32)), v334);
								(v333, v334) = (v412, v417);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

