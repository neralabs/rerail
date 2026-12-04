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
pub(super) unsafe fn i900578b46e577160(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: u32) -> R<1> {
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
		v43 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v32, v42);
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
						v77 = i00af629eb83a7464(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = ic255666fa239d544(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, v32, v78, v43);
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
									v104 = i5e12bb3b6b5be8ae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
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
									v139 = i807e6571f048755a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v14 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = ic255666fa239d544(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v32, v78, v43);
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
							id8eb236d508028b2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v129, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v129, 368);
							ie8b2a6866d850d92(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, splat64(a0 as u64), v167, v43, v144);
							v174 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v167);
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
															v212 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v201, a0, v122, v177);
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
													v220 = iddf100f6defb407b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v209, a0, a1, v43, v77, v177);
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
																v242 = ia4df3e331d750019(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v238, a0, v32, v78, v43, v144, v77, v177, v166);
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
															v255 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v252, splat64(a0 as u64), a1, v177, splat((1i64 as i32) as u32), splat64(a3 as u64), splat(a4 as u32), v179);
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
												v263 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v233, v167);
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
											v274 = if0cc43bf023cf5d5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v269, a0, a1, v144, a2, a3, a4, v184);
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
					v283 = i4a97e3440db9c17e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v89, v32, v282, v43);
					v285 = cne_r(v283, splat(4294967295u32 as u32));
					v286 = and_r(v89, v285);
					v287 = any(&v286);
					if v287 {
						v290 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 8], &v286, 48);
						v292 = fla(cx.fp as u64 + 36872, 48);
						v293 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v298 = lda_u32(add64(v293, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v283)), R([vdupq_n_u32(0); 1]))), v286);
						v299 = i9dc485016827809b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v286, v282, v283);
						v301 = cge_r(v298, v299);
						v302 = and_r(v286, v301);
						v303 = bsl_r(v302, splat(0u32 as u32), v87);
						v304 = orr_r(v86, v302);
						v305 = bic_r(v286, v304);
						v306 = any(&v305);
						if v306 {
							v315 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v282 as u64); 8], &v305, 48);
							v317 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v318 = fla(cx.fp as u64 + 42520, 48);
							v319 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v324 = lda_u32(add64(v317, mul64(cat_w(add_r(v319, v283), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v305);
							v325 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v305, a0, v324);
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
												v348 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, a0);
												if ((v348 != 0u64)) {
													{ let b = bits(&v344); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v348.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v356 = i38634180e88395b6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, splat64(a0 as u64), a1, v325, v329);
												v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
												v359 = and_r(v344, v358);
												v360 = bic_r(v344, v359);
												v361 = bic_r(v360, v330);
												v362 = any(&v361);
												if v362 {
													v365 = lda_u64(add64(v325, splat64(600u64 as u64)), v361);
													v371 = lda_u32(add64(v325, add64(v365, cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 1])))), v361);
													v372 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v361, splat64(a0 as u64), a1, v329, v371, splat64(a3 as u64), splat(a4 as u32), v331);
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
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 8], &v312, 48);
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
							v423 = i807e6571f048755a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = i5b070f759bc91f4d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0);
							v433 = v431;
							v434 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 1]), v433);
							v436 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v435, splat(if v432 { u32::MAX } else { 0 }));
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
									ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v416);
									v463 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v450, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v450, 368);
									v466 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v460);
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
														v489 = iddf100f6defb407b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 1]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = i5cb596211b8d260e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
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
															v508 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), splat(a4 as u32), v472);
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
														v522 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v515, v460);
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
								v526 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v457, a0);
								v527 = v434;
								v528 = and_r(v457, v527);
								v529 = bic_r(v457, v527);
								v530 = any(&v528);
								if v530 {
									v533 = i807e6571f048755a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v528, a0, v422);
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
												v565 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v554, a0, v422, v540);
												v566 = ceq_r(v565, R([vdupq_n_u32(0); 1]));
												v567 = v566;
												v568 = bic_r(v554, v567);
												v569 = any(&v568);
												if v569 {
													v571 = iddf100f6defb407b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v43, v422, v540);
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
													v581 = i5cb596211b8d260e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, a0, a1, v43, v540, (1i64 as i32));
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
													v593 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v590, splat64(a0 as u64), a1, v540, v433, splat64(a3 as u64), splat(a4 as u32), v542);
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
														if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v637, a0, v625);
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
																	if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, a0, v661);
																	v680 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v673, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v673, 80);
																	v683 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, v677);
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
																						v714 = i85264d9bb10e4ae8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, splat64(a0 as u64), v677, v687);
																						v715 = ceq_r(v714, splat(4294967295u32 as u32));
																						v717 = orr_r(v715, cge_r(v714, v423));
																						v718 = v717;
																						v719 = bic_r(v703, v718);
																						v720 = any(&v719);
																						if v720 {
																							v722 = fla(cx.fp as u64 + 13108, 80);
																							v723 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v724 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v719, a0, v723, v714);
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
																							v734 = iddf100f6defb407b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v731, a0, a1, v43, v416, v714);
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
																							v744 = i5cb596211b8d260e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v741, a0, a1, v43, v714, (-1i64 as i32));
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
																							v756 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v753, splat64(a0 as u64), a1, v714, v435, splat64(a3 as u64), splat(a4 as u32), v689);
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
																	v802 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v416, v777);
																	v803 = ceq_r(v802, R([vdupq_n_u32(0); 1]));
																	v804 = v803;
																	v805 = bic_r(v791, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v805, a0, v422, v777);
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
																		v817 = iddf100f6defb407b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v814, a0, a1, v43, v416, v777);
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
																		v827 = i5cb596211b8d260e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v824, a0, a1, v43, v777, (-1i64 as i32));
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
																		v839 = i4823e615822deb1b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v836, splat64(a0 as u64), a1, v777, v435, splat64(a3 as u64), splat(a4 as u32), v779);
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

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9006433d3ff736fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = icaad5011058a5048(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i4b4ee00be19b4882(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `po_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9017afc2bc26339f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
			v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
			v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
			v25 = i03d07e7231effe0c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
			v26 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v20, v25, splat(4u32 as u32));
			v30 = v26;
			break 'b3;
		} else {
			v28 = i0baa9cefb09ac45c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90bb4dd6dc3ef564(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v26: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v133: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v134: R<1>;
	let mut v186: bool;
	let mut v151: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v188: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v236: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v26 = 0u32;
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v38 = ceq_r(v37, splat(6u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(8u32 as u32)));
		v42 = and_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			if ((a11 != 0u64)) {
				i3c480c4b694b081b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v48, v49) = (v42, 1u32);
				break 'b5;
			} else {
				(v48, v49) = (v42, 1u32);
				break 'b5;
			}
		} else {
			(v48, v49) = (v19, v26);
			break 'b5;
		}
	}
	'b10: {
		v50 = bic_r(v5, v48);
		v51 = any(&v50);
		if v51 {
			'b11: {
				v56 = a7.wrapping_add(324u64);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a8), splat(0u32 as u32))));
				v64 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v50, v61), 1);
				v65 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a1, v64);
				v67 = cne_r(v65, splat(0u32 as u32));
				v68 = and_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					v74 = fla(cx.fp as u64 + 9984, 280);
					i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, a1, a4, a7, a8, a6);
					v76 = fla(cx.fp as u64 + 49664, 280);
					cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v68, 280);
					v78 = ic3fa06bb13f81fb8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, v74, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v79 = bsl_r(v68, v78, splat(v49 as u32));
					v80 = orr_r(v48, v68);
					(v83, v84) = (v80, v79);
					break 'b11;
				} else {
					(v83, v84) = (v48, splat(v49 as u32));
					break 'b11;
				}
			}
			v85 = bic_r(v50, v83);
			v86 = any(&v85);
			if v86 {
				'b16: {
					v88 = (((v56 as u64)) as *const u32).read_unaligned();
					v92 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v88 as u32), a8), splat(1u32 as u32))));
					v95 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v85, v92), 1);
					v96 = fla(cx.fp as u64 + 19200, 168);
					v97 = fla(cx.fp as u64 + 24576, 168);
					i57b911f0981acc7d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, a0, a2, v95, a3);
					v99 = fla(cx.fp as u64 + 44032, 168);
					cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v85, 168);
					cpy(at((cx.fp as u64 + 19200), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v85, 168);
					v105 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(0u32 as u32))));
					v108 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v85, v105), 1);
					v109 = v108;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v86 {
								'b30: {
									if ((a10 == 3u32)) {
										v169 = i23d80e3fc3906343(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v170 = lo::<1, 2>(v169);
										v172 = lo::<1, 2>(shr64(v169, (32u64 as u32) % 64));
										v173 = i504c2812794b531d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v172, v170);
										(v182, v183, v184, v185) = (v85, v173, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v186 = any(&v182);
												if v186 {
													v191 = cne_r(v183, splat(4294967295u32 as u32));
													v192 = and_r(v182, v191);
													v193 = any(&v192);
													if v193 {
														v196 = i85ab7ce3712b9f15(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v192, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v183);
														v197 = v196;
														v198 = and_r(v192, v197);
														v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v184);
														v200 = orr_r(v185, v198);
														v201 = bic_r(v192, v200);
														v202 = bic_r(v201, v83);
														v203 = any(&v202);
														if v203 {
															v206 = i5e4cef9e28762aba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v202, v96, v172, v170, v183);
															v207 = bsl_r(v202, v206, v183);
															(v182, v183, v184, v185) = (v202, v207, v199, v200);
															continue 'l29;
														} else {
															v188 = v199;
															break 'b42;
														}
													} else {
														v188 = v184;
														break 'b42;
													}
												} else {
													v188 = v184;
													break 'b42;
												}
											}
											if v86 {
												v210 = and_r(v188, splat(1));
												v211 = add_r(a9, splat(12u32 as u32));
												v214 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v211), 1);
												v220 = cne_r(v210, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v214.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v221 = bic_r(v85, v220);
												v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
												v180 = v222;
												break 'b30;
											} else {
												v180 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v175 = i3be6ef10b9c2e09d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v176 = v175;
										v177 = bic_r(v85, v176);
										v178 = bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32));
										v180 = v178;
										break 'b30;
									}
								}
								if v86 {
									'b52: {
										v225 = ceq_r(v180, splat(1u32 as u32));
										v228 = and_r(v225, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v229 = and_r(v85, v228);
										v230 = any(&v229);
										if v230 {
											i3c480c4b694b081b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v236 = bsl_r(v85, v180, v84);
									v72 = v236;
									break 'b10;
								} else {
									v72 = v84;
									break 'b10;
								}
							} else {
								v72 = v84;
								break 'b10;
							}
						}
					}
				}
				v113 = add_r(a9, splat(24u32 as u32));
				v116 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v113), 1);
				v117 = i23d80e3fc3906343(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
				v118 = lo::<1, 2>(v117);
				v120 = lo::<1, 2>(shr64(v117, (32u64 as u32) % 64));
				v121 = i504c2812794b531d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v120, v118);
				(v128, v129, v130) = (v85, v121, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b39: {
									v142 = i85ab7ce3712b9f15(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v129);
									v143 = v142;
									v144 = and_r(v138, v143);
									v145 = any(&v144);
									if v145 {
										'b45: {
											if ((a11 != 0u64)) {
												i3c87d1ae80a018de(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v144, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(splat(a12 as u32), v130), splat((1i64 as i32) as u32), v116, v129);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v160 = bsl_r(v144, add_r(v130, splat(1u32 as u32)), v130);
										v151 = v160;
										break 'b39;
									} else {
										v151 = v130;
										break 'b39;
									}
								}
								v152 = bic_r(v138, v83);
								v153 = any(&v152);
								if v153 {
									v162 = i5e4cef9e28762aba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v152, v96, v120, v118, v129);
									v163 = bsl_r(v152, v162, v129);
									(v128, v129, v130) = (v152, v163, v151);
									continue 'l19;
								} else {
									v133 = v151;
									break 'b28;
								}
							} else {
								v133 = v130;
								break 'b28;
							}
						} else {
							v133 = v130;
							break 'b28;
						}
					}
					v134 = bsl_r(v85, v133, v84);
					v72 = v134;
					break 'b10;
				}
			} else {
				v72 = v84;
				break 'b10;
			}
		} else {
			v72 = splat(v49 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cf8c651967c395(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91276bd085fb11fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = i865ad42d55e66f2b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9136e0b9ec5ed93e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91467244a3ac41fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v62: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v63: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(180u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla(cx.fp as u64 + 8960, 368);
					v33 = lda_u32(v20, v25);
					v34 = fla(cx.fp as u64 + 20736, 368);
					v35 = (l64(a0)[first(&v25)] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v25, v37);
					v39 = any(&v38);
					if v39 {
						v42 = (words1(v33)[first(&v25)] as u32);
						ifcdee67b45af4554(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, a0, v42, 0u32, a1, 1u32, a2);
						v44 = fla(cx.fp as u64 + 64512, 368);
						cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v25, 368);
						break 'b8;
					} else {
						v47 = (words1(v33)[first(&v25)] as u32);
						i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, v35, v47, 0u32, a1, 1u32, a2);
						v49 = fla(cx.fp as u64 + 64512, 368);
						cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v25, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v25, 368);
				v53 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, v32);
				(v55, v56, v57, v58, v59) = (v25, v53, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v60 = any(&v55);
						if v60 {
							v66 = cne_r(v56, splat(4294967295u32 as u32));
							v67 = and_r(v55, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v71 = lda_u32(v20, v67);
									v72 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v67, a0, v71, v56, splat(2u32 as u32));
									v73 = lda_u32(v20, v67);
									v74 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v67, a0, v73, v56, splat(3u32 as u32));
									v75 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v76 = v75;
									v77 = and_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lt64s(a4, v72);
										v82 = eq64(a4, v72);
										v87 = bsl_r(v77, ceq_r(orr_r(v81, and_r(v82, lt64s(a5, v74))), R([vdupq_n_u32(0); 1])), v75);
										v90 = v87;
										break 'b17;
									} else {
										v90 = v75;
										break 'b17;
									}
								}
								'b22: {
									v91 = v90;
									v92 = and_r(v67, v91);
									v93 = bic_r(v67, v92);
									v94 = bic_r(v93, v24);
									v95 = any(&v94);
									if v95 {
										'b23: {
											v97 = ceq_r(v57, splat(4294967295u32 as u32));
											v98 = v97;
											v99 = bic_r(v94, v98);
											v100 = any(&v99);
											if v100 {
												v109 = lt64s(v72, v58);
												v110 = eq64(v72, v58);
												v114 = bsl_r(v99, orr_r(v109, and_r(v110, lt64s(v74, v59))), v97);
												v117 = v114;
												break 'b23;
											} else {
												v117 = v97;
												break 'b23;
											}
										}
										v118 = v117;
										v119 = and_r(v94, v118);
										v120 = bsl_r(v119, v56, v57);
										v121 = bsl_w(v119, v72, v58);
										v122 = bsl_w(v119, v74, v59);
										(v103, v104, v105) = (v120, v121, v122);
										break 'b22;
									} else {
										(v103, v104, v105) = (v57, v58, v59);
										break 'b22;
									}
								}
								v106 = bic_r(v67, v24);
								v107 = any(&v106);
								if v107 {
									v124 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v106, v32);
									v125 = bsl_r(v106, v124, v56);
									(v55, v56, v57, v58, v59) = (v106, v125, v103, v104, v105);
									continue 'l9;
								} else {
									v62 = v103;
									break 'b14;
								}
							} else {
								v62 = v57;
								break 'b14;
							}
						} else {
							v62 = v57;
							break 'b14;
						}
					}
					v63 = bsl_r(v25, v62, splat(4294967295u32 as u32));
					v30 = v63;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ia3fd6ddd1ba5577c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9189bcc82701588e(cx: Cx) {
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
	i713a071ac48836e8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91ae4f8eb0721734(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v65: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v164: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: u64;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v400: u32;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: u32;
	let mut v406: u32;
	let mut v408: u32;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v413: u32;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v419: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v223: u32;
	let mut v225: u32;
	let mut v231: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v264: u32;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v279: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v300: u32;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: u64;
	let mut v337: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v348: u64;
	let mut v346: bool;
	let mut v353: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v365: R<1>;
	let mut v371: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v382: R<1>;
	let mut v383: u64;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v394: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v65 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 40960);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v19, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v19, v121);
		v123 = bic_r(v19, v122);
		v124 = any(&v123);
		if v124 {
			'b23: {
				'b18: {
					'b13: {
						v136 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v93 as u64)) as *const u32).read_unaligned();
						if ((v137 == 4u32)) {
							break 'b13;
						} else {
							if ((v137 == 3u32)) {
								break 'b13;
							} else {
								(v162, v163) = (v123, v50);
								break 'b18;
							}
						}
					}
					v142 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v123, v76, v142);
					v145 = (((v143.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v149 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v123, v101, 10u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v145)) as u64)) as u64));
					v151 = ceq_r(v149, R([vdupq_n_u32(0); 1]));
					v152 = and_r(v123, v151);
					v153 = bic_r(v123, v152);
					v154 = bic_r(v153, v122);
					v155 = any(&v154);
					if v155 {
						v167 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v154, v76, v167);
						(((v168.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						if ((v137 == 3u32)) {
							break 'b23;
						} else {
							(v162, v163) = (v154, v152);
							break 'b18;
						}
					} else {
						(v162, v163) = (v154, v152);
						break 'b18;
					}
				}
				v164 = any(&v162);
				if v164 {
					v178 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v162, v76, v178);
					v181 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v162, v76, v181);
					v183 = v182.wrapping_add(352u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = (v184 == 0u32);
					v186 = splat(if v185 { u32::MAX } else { 0 });
					v187 = bic_r(v162, v186);
					v188 = v182.wrapping_add(356u64);
					v189 = (((base_on(&v187, (v188 as u64)) as u64)) as *const u32).read_unaligned();
					v192 = splat(if ((v185 | ((v189 != 0u32)))) { u32::MAX } else { 0 });
					v193 = and_r(v162, v192);
					v194 = orr_r(v163, v193);
					v195 = bic_r(v162, v194);
					v196 = bic_r(v195, v122);
					v197 = any(&v196);
					if v197 {
						'b32: {
							v200 = v182.wrapping_add(324u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v203 = splat(if ((v201 != 0u32)) { u32::MAX } else { 0 });
							v204 = and_r(v196, v203);
							v205 = any(&v204);
							if v205 {
								(((v188 as u64)) as *mut u32).write_unaligned(1u32);
								v209 = orr_r(v194, v204);
								v212 = v209;
								break 'b32;
							} else {
								v212 = v194;
								break 'b32;
							}
						}
						v213 = bic_r(v196, v212);
						v214 = bic_r(v213, v122);
						v215 = any(&v214);
						if v215 {
							'b38: {
								if v215 {
									(v219, v220, v221) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l37: loop {
										'b45: {
											v223 = v136.wrapping_mul(8u32).wrapping_add(v219);
											v225 = (((v179.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v231 = (((v179.wrapping_add(((v225.wrapping_add(128u32.wrapping_mul(v223)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v234 = splat(if ((!((v231 != 0u32)))) { u32::MAX } else { 0 });
											v235 = and_r(v214, v234);
											v236 = bic_r(v214, v235);
											v237 = bic_r(v236, v122);
											v238 = any(&v237);
											if v238 {
												'b48: {
													v249 = (((v90.wrapping_add((((2u32.wrapping_add(v219) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v237, v76, v249);
													v252 = (((v250.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													v254 = splat(if ((v252 == 810440018u32)) { u32::MAX } else { 0 });
													v255 = and_r(v237, v254);
													v256 = bic_r(v237, v254);
													v257 = any(&v255);
													if v257 {
														v264 = (((v250.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v266 = (((v250.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v268 = splat(if ((v264 < v266)) { u32::MAX } else { 0 });
														v269 = bic_r(v255, v268);
														v270 = bsl_r(v269, splat(v266 as u32), splat(v264 as u32));
														v273 = v270;
														break 'b48;
													} else {
														v273 = splat(v65 as u32);
														break 'b48;
													}
												}
												v274 = bsl_r(v256, splat(0u32 as u32), v273);
												v276 = (((base_on(&v255, (v250.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v277 = bsl_r(v256, splat(0u32 as u32), splat(v276 as u32));
												v279 = 384u32.wrapping_add(8u32.wrapping_mul(v219));
												v282 = v182.wrapping_add(((v279.wrapping_add(4u32) as u64)));
												v283 = (((v282 as u64)) as *const u32).read_unaligned();
												v285 = cgt_r(v277, splat(0u32 as u32));
												v286 = and_r(v237, v285);
												v287 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v220);
												v289 = cgt_r(v274, splat(v283 as u32));
												v290 = and_r(v237, v289);
												v291 = bsl_r(v290, splat(if true { u32::MAX } else { 0 }), v221);
												if ((v137 == 2u32)) {
													(((v182.wrapping_add(((v279 as u64))) as u64)) as *mut u32).write_unaligned(v283);
													(((v282 as u64)) as *mut u32).write_unaligned((words1(v274)[last(&v237)] as u32));
													(v260, v261) = (v287, v291);
													break 'b45;
												} else {
													(v260, v261) = (v287, v291);
													break 'b45;
												}
											} else {
												(v260, v261) = (v220, v221);
												break 'b45;
											}
										}
										if v215 {
											v300 = v219.wrapping_add(1u32);
											if v215 {
												if ((v300 < 8u32)) {
													(v219, v220, v221) = (v300, v260, v261);
													continue 'l37;
												} else {
													(v240, v241) = (v260, v261);
													break 'b38;
												}
											} else {
												(v240, v241) = (v260, v261);
												break 'b38;
											}
										} else {
											(v240, v241) = (v260, v261);
											break 'b38;
										}
									}
								} else {
									(v240, v241) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									break 'b38;
								}
							}
							if v215 {
								if ((v137 == 2u32)) {
									break 'b23;
								} else {
									if v215 {
										'b61: {
											v313 = v240;
											v314 = and_r(v214, v313);
											v315 = any(&v314);
											if v315 {
												(((v188 as u64)) as *mut u32).write_unaligned(2u32);
												v319 = orr_r(v212, v314);
												v322 = v319;
												break 'b61;
											} else {
												v322 = v212;
												break 'b61;
											}
										}
										v323 = bic_r(v214, v322);
										v324 = bic_r(v323, v122);
										v325 = any(&v324);
										if v325 {
											'b68: {
												v327 = v182.wrapping_add(364u64);
												v328 = (((v327 as u64)) as *const u32).read_unaligned();
												v330 = splat(if ((v328 == 1u32)) { u32::MAX } else { 0 });
												v331 = and_r(v324, v330);
												v332 = bic_r(v324, v330);
												v333 = any(&v331);
												if v333 {
													'b69: {
														v336 = v182.wrapping_add(372u64);
														v337 = (((v336 as u64)) as *const u32).read_unaligned();
														(((v336 as u64)) as *mut u32).write_unaligned(0u32);
														v340 = splat(if ((v337 != 0u32)) { u32::MAX } else { 0 });
														v341 = and_r(v331, v340);
														v342 = bic_r(v331, v340);
														v343 = any(&v341);
														if v343 {
															v348 = v182.wrapping_add(368u64);
															(((v348 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v337));
															break 'b69;
														} else {
															break 'b69;
														}
													}
													v353 = any(&v342);
													if v353 {
														(((v327 as u64)) as *mut u32).write_unaligned(2u32);
														break 'b68;
													} else {
														break 'b68;
													}
												} else {
													break 'b68;
												}
											}
											'b76: {
												v346 = any(&v332);
												if v346 {
													(((v327 as u64)) as *mut u32).write_unaligned(0u32);
													v360 = ceq_r(v241, R([vdupq_n_u32(0); 1]));
													v361 = and_r(v332, v360);
													v362 = any(&v361);
													if v362 {
														(((v188 as u64)) as *mut u32).write_unaligned(1u32);
														v371 = orr_r(v322, v361);
														v365 = v371;
														break 'b76;
													} else {
														v365 = v322;
														break 'b76;
													}
												} else {
													v365 = v322;
													break 'b76;
												}
											}
											v366 = bic_r(v324, v365);
											v367 = bic_r(v366, v122);
											v368 = any(&v367);
											if v368 {
												'b81: {
													v374 = (((v183 as u64)) as *const u32).read_unaligned();
													v376 = splat(if ((v374 >= 1024u32)) { u32::MAX } else { 0 });
													v377 = and_r(v367, v376);
													v378 = any(&v377);
													if v378 {
														(((v188 as u64)) as *mut u32).write_unaligned(1u32);
														{ let a = [(v200 as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v377); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
														v383 = v101.wrapping_add(360u64);
														(((v383 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
														v386 = orr_r(v365, v377);
														v389 = v386;
														break 'b81;
													} else {
														v389 = v365;
														break 'b81;
													}
												}
												v390 = bic_r(v367, v389);
												v391 = bic_r(v390, v122);
												v392 = any(&v391);
												if v392 {
													v394 = (((v183 as u64)) as *const u32).read_unaligned();
													(((v183 as u64)) as *mut u32).write_unaligned(v394.wrapping_add(1u32));
													break 'b23;
												} else {
													break 'b23;
												}
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			if v124 {
				v400 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v401 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v123, v76, v400);
				v403 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v405 = 320u32.wrapping_add(4u32.wrapping_mul(v403));
				v406 = v405.wrapping_add(4u32);
				v408 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				if ((v406 <= v408)) {
					v413 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v414 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v123, v76, v413);
					v416 = v414.wrapping_add(((v405 as u64)));
					v418 = (((v401.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
					v419 = (v418 != 0u32);
					v420 = splat(if v419 { u32::MAX } else { 0 });
					v421 = and_r(v123, v420);
					v423 = (((base_on(&v421, (v401.wrapping_add(356u64) as u64)) as u64)) as *const u32).read_unaligned();
					v426 = splat(if ((v419 & ((v423 == 0u32)))) { u32::MAX } else { 0 });
					v427 = bic_r(v123, v426);
					(((v416 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v427, splat(0u32 as u32), splat(1u32 as u32)))[last(&v123)] as u32));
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
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d3d634c8e5dfaf(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v15: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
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

/// `po_admitted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9219595984fa69d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: i32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v137: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	'b5: {
		v4 = k;
		v18 = 0i32;
		v19 = (l64(a0)[first(&v4)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(208u64 as u64));
				v31 = lda_u32(v30, v4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v34, a0, a1, a2);
					v43 = bsl_r(v34, ceq_r(v41, R([vdupq_n_u32(0); 1])), v32);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v32;
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v4, v47);
			v49 = bic_r(v4, v48);
			v50 = any(&v49);
			if v50 {
				'b11: {
					v52 = i17ba69fe83fbec5b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, a0, a1, a2);
					v53 = lda_u64(a1, v49);
					v55 = lda_u32(add64(v53, splat64(408u64 as u64)), v49);
					v56 = cat_w(v55, R([vdupq_n_u32(0); 1]));
					v57 = lda_u64(a1, v49);
					v59 = lda_u32(add64(v57, splat64(412u64 as u64)), v49);
					v60 = cat_w(v59, R([vdupq_n_u32(0); 1]));
					v61 = fla(cx.fp as u64 + 10240, 368);
					v62 = lda_u32(v30, v49);
					v64 = lda_u64(add64(a1, splat64(24u64 as u64)), v49);
					v66 = lda_u64(add64(a1, splat64(40u64 as u64)), v49);
					v67 = fla(cx.fp as u64 + 22016, 368);
					v68 = (l64(a0)[first(&v49)] as u64);
					v70 = eq64(a0, splat64(v68 as u64));
					v71 = bic_r(v49, v70);
					v72 = any(&v71);
					if v72 {
						v75 = (words1(v62)[first(&v49)] as u32);
						ifcdee67b45af4554(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, a0, v75, 0u32, v64, 1u32, v66);
						v77 = fla(cx.fp as u64 + 66560, 368);
						cpy(at((cx.fp as u64 + 22016), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v49, 368);
						break 'b11;
					} else {
						v80 = (words1(v62)[first(&v49)] as u32);
						i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v68, v80, 0u32, v64, 1u32, v66);
						v82 = fla(cx.fp as u64 + 66560, 368);
						cpy(at((cx.fp as u64 + 22016), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v49, 368);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v49, 368);
				v86 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v61);
				(v88, v89, v90, v91) = (v49, v86, v48, splat(if true { u32::MAX } else { 0 }));
				'l12: loop {
					'b17: {
						v92 = any(&v88);
						if v92 {
							v100 = cne_r(v89, splat(4294967295u32 as u32));
							v101 = and_r(v88, v100);
							v102 = any(&v101);
							if v102 {
								'b22: {
									v105 = lda_u32(v30, v101);
									v106 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v101, a0, v105, v89, splat(2u32 as u32));
									v108 = ne64(v106, v52);
									v109 = and_r(v101, v108);
									v110 = bic_r(v101, v109);
									v111 = bic_r(v110, v90);
									v112 = any(&v111);
									if v112 {
										'b23: {
											v115 = lda_u32(v30, v111);
											v116 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v111, a0, v115, v89, splat(3u32 as u32));
											v117 = lda_u32(v30, v111);
											v118 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v111, a0, v117, v89, splat(4u32 as u32));
											v119 = eq64(v116, v56);
											v120 = eq64(v116, v60);
											v121 = v120;
											v122 = and_r(v111, v121);
											v123 = bic_r(v111, v121);
											v124 = any(&v122);
											if v124 {
												v132 = i4f4adf8a3dc864a3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, a0, a1, v118, a3);
												v133 = and_r(v132, splat(1));
												v136 = v133;
												break 'b23;
											} else {
												v136 = splat(v18 as u32);
												break 'b23;
											}
										}
										'b28: {
											v137 = any(&v123);
											if v137 {
												v139 = i69262221e5092f57(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v123, a0, a1, a2, a3, true, v119, v118);
												v141 = bsl_r(v123, and_r(v139, splat(1)), v136);
												v144 = v141;
												break 'b28;
											} else {
												v144 = v136;
												break 'b28;
											}
										}
										v145 = cne_r(v144, R([vdupq_n_u32(0); 1]));
										v146 = i69262221e5092f57(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v111, a0, a1, a2, a3, false, v119, v118);
										v148 = orr_r(v146, and_r(v120, v145));
										v151 = and_r(ceq_r(v145, R([vdupq_n_u32(0); 1])), v148);
										v152 = and_r(v111, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v91);
										v154 = orr_r(v90, v152);
										(v127, v128) = (v154, v153);
										break 'b22;
									} else {
										(v127, v128) = (v90, v91);
										break 'b22;
									}
								}
								v129 = bic_r(v101, v127);
								v130 = any(&v129);
								if v130 {
									v156 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v129, v61);
									v157 = bsl_r(v129, v156, v89);
									(v88, v89, v90, v91) = (v129, v157, v127, v128);
									continue 'l12;
								} else {
									(v94, v95) = (v127, v128);
									break 'b17;
								}
							} else {
								(v94, v95) = (v90, v91);
								break 'b17;
							}
						} else {
							(v94, v95) = (v90, v91);
							break 'b17;
						}
					}
					v96 = bic_r(v49, v94);
					v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v95);
					v39 = v97;
					break 'b5;
				}
			} else {
				v39 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v37 = if1219f987f4bf0cf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9250befefa4140fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i926e260cb5310ba6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

