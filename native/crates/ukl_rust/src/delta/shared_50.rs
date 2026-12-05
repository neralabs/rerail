//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
pub(super) unsafe fn id3120695a31390ed(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v338: bool;
	let mut v390: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v363: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v180: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v474: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v387: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v543: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v619: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v644: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v601: R<2>;
	let mut v658: bool;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v673: R<4>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v768: bool;
	let mut v684: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v689: R<2>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v709: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v835: R<2>;
	let mut v758: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v39), 1);
		v43 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v2, v45);
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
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
						v77 = ie43f33c39d1b55f0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, v32, v78, v43);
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
									v104 = i397947ae028db84b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v11 as u32);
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
									v139 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v32, v78, v43);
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
							v167 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v168 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i3985e39fedbb9e15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v129, 352);
							v173 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v167);
							(v175, v176, v177, v178, v179) = (v129, v173, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b64: {
									v180 = any(&v175);
									if v180 {
										v189 = cne_r(v176, splat(4294967295u32 as u32));
										v190 = and_r(v175, v189);
										v191 = any(&v190);
										if v191 {
											'b78: {
												v194 = and_r(v190, v133);
												v195 = any(&v194);
												if v195 {
													'b84: {
														v198 = cge_r(v176, v143);
														v199 = v198;
														v200 = bic_r(v194, v199);
														v201 = any(&v200);
														if v201 {
															v211 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v200, a0, v122, v176);
															v213 = bsl_r(v200, ceq_r(v211, R([vdupq_n_u32(0); 2])), v198);
															v216 = v213;
															break 'b84;
														} else {
															v216 = v198;
															break 'b84;
														}
													}
													v217 = bsl_r(v194, v216, v115);
													v204 = v217;
													break 'b78;
												} else {
													v204 = v115;
													break 'b78;
												}
											}
											'b95: {
												v205 = v204;
												v206 = and_r(v190, v205);
												v207 = bic_r(v190, v206);
												v208 = bic_r(v207, v177);
												v209 = any(&v208);
												if v209 {
													v219 = iaeab673238e8cbe7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v208, a0, a1, v43, v77, v176);
													v221 = ceq_r(v219, R([vdupq_n_u32(0); 2]));
													v222 = and_r(v208, v221);
													v223 = orr_r(v206, v222);
													v224 = bic_r(v208, v223);
													v225 = bic_r(v224, v177);
													v226 = any(&v225);
													if v226 {
														'b112: {
															v235 = cne_r(v144, splat(4294967295u32 as u32));
															v236 = v235;
															v237 = and_r(v225, v236);
															v238 = any(&v237);
															if v238 {
																v241 = icde270dd05a4cfb6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v237, a0, v32, v78, v43, v144, v77, v176, v166);
																v243 = bsl_r(v237, ceq_r(v241, R([vdupq_n_u32(0); 2])), v235);
																v246 = v243;
																break 'b112;
															} else {
																v246 = v235;
																break 'b112;
															}
														}
														v247 = v246;
														v248 = and_r(v225, v247);
														v249 = orr_r(v223, v248);
														v250 = bic_r(v225, v249);
														v251 = bic_r(v250, v177);
														v252 = any(&v251);
														if v252 {
															v254 = id55c6a12f7089641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, a0, a1, v176, (1i64 as i32), a3, a4, v178);
															v255 = bsl_r(v251, v254, v178);
															if a2 {
																v258 = bsl_r(v251, v254, v179);
																v259 = orr_r(v177, v251);
																(v229, v230, v231) = (v259, v255, v258);
																break 'b95;
															} else {
																(v229, v230, v231) = (v177, v255, v179);
																break 'b95;
															}
														} else {
															(v229, v230, v231) = (v177, v178, v179);
															break 'b95;
														}
													} else {
														(v229, v230, v231) = (v177, v178, v179);
														break 'b95;
													}
												} else {
													(v229, v230, v231) = (v177, v178, v179);
													break 'b95;
												}
											}
											v232 = bic_r(v190, v229);
											v233 = any(&v232);
											if v233 {
												v262 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v232, v167);
												v263 = bsl_r(v232, v262, v176);
												(v175, v176, v177, v178, v179) = (v232, v263, v229, v230, v231);
												continue 'l47;
											} else {
												(v182, v183, v184) = (v229, v230, v231);
												break 'b64;
											}
										} else {
											(v182, v183, v184) = (v177, v178, v179);
											break 'b64;
										}
									} else {
										(v182, v183, v184) = (v177, v178, v179);
										break 'b64;
									}
								}
								v185 = bic_r(v129, v182);
								v186 = any(&v185);
								if v186 {
									'b87: {
										v267 = cne_r(v144, splat(4294967295u32 as u32));
										v268 = and_r(v185, v267);
										v269 = bic_r(v185, v267);
										v270 = any(&v268);
										if v270 {
											v273 = i1955816fb18d7c27(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v268, a0, a1, v144, a2, a3, a4, v183);
											v276 = v273;
											break 'b87;
										} else {
											v276 = splat(v11 as u32);
											break 'b87;
										}
									}
									v278 = bsl_r(v185, bsl_r(v269, v183, v276), v184);
									v279 = orr_r(v182, v185);
									(v86, v87, v88) = (v279, v278, v183);
									break 'b8;
								} else {
									(v86, v87, v88) = (v182, v184, v183);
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
					v281 = a0.wrapping_add(208u64);
					v282 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v89, v32, v281, v43);
					v284 = cne_r(v282, splat(4294967295u32 as u32));
					v285 = and_r(v89, v284);
					v286 = any(&v285);
					if v286 {
						v289 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v291 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v292 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v294 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v282));
						v297 = lda_u32(add64(v292, cat_w(v294, R([vdupq_n_u32(0); 2]))), v285);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v299 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v303 = lda_u32(add64(v299, cat_w(add_r(v294, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v285);
						v305 = cge_r(v297, v303);
						v306 = and_r(v285, v305);
						v307 = bsl_r(v306, splat(0u32 as u32), v87);
						v308 = orr_r(v86, v306);
						v309 = bic_r(v285, v308);
						v310 = any(&v309);
						if v310 {
							v319 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), [(v281 as u64); 8], &v309, 48);
							v321 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v322 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v323 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v328 = lda_u32(add64(v321, mul64(cat_w(add_r(v323, v282), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v309);
							v329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v309, a0, v328);
							(v332, v333, v334, v335, v336, v337) = (v309, v297, v308, splat(v27 as u32), v88, v307);
							'l26: loop {
								'b38: {
									v338 = any(&v332);
									if v338 {
										v348 = clt_r(v333, v303);
										v349 = and_r(v332, v348);
										v350 = any(&v349);
										if v350 {
											'b50: {
												v353 = icef4f6a64d0a0cdf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v349, splat64(a0 as u64), a1, v329, v333);
												v355 = ceq_r(v353, R([vdupq_n_u32(0); 2]));
												v356 = and_r(v349, v355);
												v357 = bic_r(v349, v356);
												v358 = bic_r(v357, v334);
												v359 = any(&v358);
												if v359 {
													v363 = lda_u64(add64(v329, splat64(600u64 as u64)), v358);
													v369 = lda_u32(add64(v329, add64(v363, cat_w(mul_r(splat(4u32 as u32), v333), R([vdupq_n_u32(0); 2])))), v358);
													v370 = bsl_r(v358, v369, v335);
													v371 = i0fef901881d33152(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v358, a0, a1, v333, v370, a3, a4, v336);
													v372 = bsl_r(v358, v371, v336);
													if a2 {
														v382 = bsl_r(v358, v371, v337);
														v383 = orr_r(v334, v358);
														(v375, v376, v377, v378) = (v383, v370, v372, v382);
														break 'b50;
													} else {
														(v375, v376, v377, v378) = (v334, v370, v372, v337);
														break 'b50;
													}
												} else {
													(v375, v376, v377, v378) = (v334, v335, v336, v337);
													break 'b50;
												}
											}
											v379 = bic_r(v349, v375);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v333, splat(1u32 as u32)), v333);
												(v332, v333, v334, v335, v336, v337) = (v379, v387, v375, v376, v377, v378);
												continue 'l26;
											} else {
												(v340, v341, v342) = (v375, v377, v378);
												break 'b38;
											}
										} else {
											(v340, v341, v342) = (v334, v336, v337);
											break 'b38;
										}
									} else {
										(v340, v341, v342) = (v334, v336, v337);
										break 'b38;
									}
								}
								v343 = bic_r(v309, v340);
								v344 = bsl_r(v343, v341, v342);
								v345 = orr_r(v340, v343);
								(v313, v314, v315) = (v345, v344, v341);
								break 'b23;
							}
						} else {
							(v313, v314, v315) = (v308, v307, v88);
							break 'b23;
						}
					} else {
						(v313, v314, v315) = (v86, v87, v88);
						break 'b23;
					}
				}
				v316 = bic_r(v89, v313);
				v317 = any(&v316);
				if v317 {
					v390 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v316, 48);
					v392 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v393 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v316, v395);
					v397 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v398 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v403 = and_r(v316, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v314);
					v405 = orr_r(v313, v403);
					v406 = bic_r(v316, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = ic5213d776d3f99a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0);
							v433 = v431;
							v434 = i41541e6f28b899f9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v433, v432);
							v435 = sub_r(R([vdupq_n_u32(0); 2]), v433);
							v436 = i41541e6f28b899f9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v435, v432);
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 2])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v461 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, a0, v416);
									v463 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v450, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v450, 352);
									v466 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v315, v448);
									'l51: loop {
										'b67: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b81: {
														v489 = iaeab673238e8cbe7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 2]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = ic142d59cb081b219(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 2])), v490);
															v501 = v498;
															break 'b81;
														} else {
															v501 = v490;
															break 'b81;
														}
													}
													'b98: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = i0fef901881d33152(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v505, a0, a1, v470, v435, a3, a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b98;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b98;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b98;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l51;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b67;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b67;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b67;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v315, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v315, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b68: {
								v526 = v434;
								v527 = and_r(v457, v526);
								v528 = bic_r(v457, v526);
								v529 = any(&v527);
								if v529 {
									v532 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v527, a0, v422);
									v535 = v532;
									break 'b68;
								} else {
									v535 = splat(v11 as u32);
									break 'b68;
								}
							}
							v536 = bsl_r(v528, v423, v535);
							(v538, v539, v540, v541, v542) = (v457, v423, v454, v455, v456);
							'l75: loop {
								'b92: {
									v543 = any(&v538);
									if v543 {
										v552 = clt_r(v539, v536);
										v553 = and_r(v538, v552);
										v554 = any(&v553);
										if v554 {
											'b109: {
												v557 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, v422, v539);
												v558 = ceq_r(v557, R([vdupq_n_u32(0); 2]));
												v559 = v558;
												v560 = bic_r(v553, v559);
												v561 = any(&v560);
												if v561 {
													v564 = iaeab673238e8cbe7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v560, a0, a1, v43, v422, v539);
													v566 = bsl_r(v560, ceq_r(v564, R([vdupq_n_u32(0); 2])), v558);
													v569 = v566;
													break 'b109;
												} else {
													v569 = v558;
													break 'b109;
												}
											}
											'b118: {
												v570 = v569;
												v571 = bic_r(v553, v570);
												v572 = any(&v571);
												if v572 {
													v574 = ic142d59cb081b219(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, a1, v43, v539, (1i64 as i32));
													v576 = bsl_r(v571, ceq_r(v574, R([vdupq_n_u32(0); 2])), v569);
													v579 = v576;
													break 'b118;
												} else {
													v579 = v569;
													break 'b118;
												}
											}
											'b130: {
												v580 = v579;
												v581 = and_r(v553, v580);
												v582 = bic_r(v553, v581);
												v583 = bic_r(v582, v540);
												v584 = any(&v583);
												if v584 {
													v586 = i0fef901881d33152(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, a1, v539, v433, a3, a4, v541);
													v587 = bsl_r(v583, v586, v541);
													if a2 {
														v596 = bsl_r(v583, v586, v542);
														v597 = orr_r(v540, v583);
														(v590, v591, v592) = (v597, v587, v596);
														break 'b130;
													} else {
														(v590, v591, v592) = (v540, v587, v542);
														break 'b130;
													}
												} else {
													(v590, v591, v592) = (v540, v541, v542);
													break 'b130;
												}
											}
											v593 = bic_r(v553, v590);
											v594 = any(&v593);
											if v594 {
												v601 = bsl_r(v593, add_r(v539, splat(1u32 as u32)), v539);
												(v538, v539, v540, v541, v542) = (v593, v601, v590, v591, v592);
												continue 'l75;
											} else {
												(v545, v546, v547) = (v590, v591, v592);
												break 'b92;
											}
										} else {
											(v545, v546, v547) = (v540, v541, v542);
											break 'b92;
										}
									} else {
										(v545, v546, v547) = (v540, v541, v542);
										break 'b92;
									}
								}
								v548 = bic_r(v457, v545);
								v549 = any(&v548);
								if v549 {
									v604 = ceq_r(v416, splat(4294967295u32 as u32));
									v607 = orr_r(v604, ceq_r(v436, R([vdupq_n_u32(0); 2])));
									v608 = and_r(v548, v607);
									v609 = bsl_r(v608, v546, v547);
									v610 = orr_r(v545, v608);
									v611 = bic_r(v548, v610);
									v612 = any(&v611);
									if v612 {
										(v617, v618) = (v611, v422);
										'l115: loop {
											'b127: {
												v619 = any(&v617);
												if v619 {
													v626 = cne_r(v618, splat(4294967295u32 as u32));
													v629 = and_r(v626, cne_r(v618, v416));
													v630 = and_r(v617, v629);
													v631 = any(&v630);
													if v631 {
														v634 = fla((cx.fp as u64).wrapping_add(12032), 80);
														i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v630, a0, v618);
														v636 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v630, 80);
														v639 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v640 = bsl_r(v630, v639, v618);
														v641 = bic_r(v630, v610);
														(v617, v618) = (v641, v640);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v622 = ceq_r(v618, v416);
												v623 = and_r(v611, v622);
												v624 = any(&v623);
												if v624 {
													v644 = bsl_r(v623, v422, v618);
													(v653, v654, v655, v656, v657) = (v623, v644, v610, v546, v609);
													'l135: loop {
														'b143: {
															v658 = any(&v653);
															if v658 {
																v665 = cne_r(v654, v416);
																v666 = and_r(v653, v665);
																v667 = any(&v666);
																if v667 {
																	v670 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v671 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, a0, v654);
																	v673 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v666, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v666, 80);
																	v676 = i656a630378dcdbc5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, v670);
																	(v679, v680, v681, v682, v683) = (v666, splat(0u32 as u32), v655, v656, v657);
																	'l145: loop {
																		'b155: {
																			v684 = any(&v679);
																			if v684 {
																				v695 = clt_r(v680, v676);
																				v696 = and_r(v679, v695);
																				v697 = any(&v696);
																				if v697 {
																					'b161: {
																						v700 = ibf7e9649c6ebabcc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v696, splat64(a0 as u64), v670, v680);
																						v701 = ceq_r(v700, splat(4294967295u32 as u32));
																						v703 = orr_r(v701, cge_r(v700, v423));
																						v704 = v703;
																						v705 = bic_r(v696, v704);
																						v706 = any(&v705);
																						if v706 {
																							v709 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v710 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v711 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v705, a0, v710, v700);
																							v713 = bsl_r(v705, ceq_r(v711, R([vdupq_n_u32(0); 2])), v703);
																							v716 = v713;
																							break 'b161;
																						} else {
																							v716 = v703;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v717 = v716;
																						v718 = bic_r(v696, v717);
																						v719 = any(&v718);
																						if v719 {
																							v721 = iaeab673238e8cbe7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v718, a0, a1, v43, v416, v700);
																							v723 = bsl_r(v718, ceq_r(v721, R([vdupq_n_u32(0); 2])), v716);
																							v726 = v723;
																							break 'b167;
																						} else {
																							v726 = v716;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v727 = v726;
																						v728 = bic_r(v696, v727);
																						v729 = any(&v728);
																						if v729 {
																							v731 = ic142d59cb081b219(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v728, a0, a1, v43, v700, (-1i64 as i32));
																							v733 = bsl_r(v728, ceq_r(v731, R([vdupq_n_u32(0); 2])), v726);
																							v736 = v733;
																							break 'b173;
																						} else {
																							v736 = v726;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v737 = v736;
																						v738 = and_r(v696, v737);
																						v739 = bic_r(v696, v738);
																						v740 = bic_r(v739, v681);
																						v741 = any(&v740);
																						if v741 {
																							v743 = i0fef901881d33152(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v740, a0, a1, v700, v435, a3, a4, v682);
																							v744 = bsl_r(v740, v743, v682);
																							if a2 {
																								v753 = bsl_r(v740, v743, v683);
																								v754 = orr_r(v681, v740);
																								(v747, v748, v749) = (v754, v744, v753);
																								break 'b183;
																							} else {
																								(v747, v748, v749) = (v681, v744, v683);
																								break 'b183;
																							}
																						} else {
																							(v747, v748, v749) = (v681, v682, v683);
																							break 'b183;
																						}
																					}
																					v750 = bic_r(v696, v747);
																					v751 = any(&v750);
																					if v751 {
																						v758 = bsl_r(v750, add_r(v680, splat(1u32 as u32)), v680);
																						(v679, v680, v681, v682, v683) = (v750, v758, v747, v748, v749);
																						continue 'l145;
																					} else {
																						(v686, v687, v688) = (v747, v748, v749);
																						break 'b155;
																					}
																				} else {
																					(v686, v687, v688) = (v681, v682, v683);
																					break 'b155;
																				}
																			} else {
																				(v686, v687, v688) = (v681, v682, v683);
																				break 'b155;
																			}
																		}
																		v689 = bic_r(v666, v686);
																		v690 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v691 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v692 = bsl_r(v689, v691, v654);
																		(v653, v654, v655, v656, v657) = (v689, v692, v686, v687, v688);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v660 = bic_r(v623, v655);
														v661 = bsl_r(v660, v656, v657);
														v662 = orr_r(v655, v660);
														(v647, v648, v649) = (v662, v656, v661);
														break 'b136;
													}
												} else {
													(v647, v648, v649) = (v610, v546, v609);
													break 'b136;
												}
											}
											v650 = bic_r(v611, v647);
											v651 = any(&v650);
											if v651 {
												(v763, v764, v765, v766, v767) = (v650, splat(0u32 as u32), v647, v648, v649);
												'l144: loop {
													'b152: {
														v768 = any(&v763);
														if v768 {
															v777 = clt_r(v764, v423);
															v778 = and_r(v763, v777);
															v779 = any(&v778);
															if v779 {
																'b160: {
																	v782 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v778, a0, v416, v764);
																	v783 = ceq_r(v782, R([vdupq_n_u32(0); 2]));
																	v784 = v783;
																	v785 = bic_r(v778, v784);
																	v786 = any(&v785);
																	if v786 {
																		v789 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v785, a0, v422, v764);
																		v790 = bsl_r(v785, v789, v783);
																		v793 = v790;
																		break 'b160;
																	} else {
																		v793 = v783;
																		break 'b160;
																	}
																}
																'b166: {
																	v794 = v793;
																	v795 = bic_r(v778, v794);
																	v796 = any(&v795);
																	if v796 {
																		v798 = iaeab673238e8cbe7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v795, a0, a1, v43, v416, v764);
																		v800 = bsl_r(v795, ceq_r(v798, R([vdupq_n_u32(0); 2])), v793);
																		v803 = v800;
																		break 'b166;
																	} else {
																		v803 = v793;
																		break 'b166;
																	}
																}
																'b172: {
																	v804 = v803;
																	v805 = bic_r(v778, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = ic142d59cb081b219(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v805, a0, a1, v43, v764, (-1i64 as i32));
																		v810 = bsl_r(v805, ceq_r(v808, R([vdupq_n_u32(0); 2])), v803);
																		v813 = v810;
																		break 'b172;
																	} else {
																		v813 = v803;
																		break 'b172;
																	}
																}
																'b180: {
																	v814 = v813;
																	v815 = and_r(v778, v814);
																	v816 = bic_r(v778, v815);
																	v817 = bic_r(v816, v765);
																	v818 = any(&v817);
																	if v818 {
																		v820 = i0fef901881d33152(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v817, a0, a1, v764, v435, a3, a4, v766);
																		v821 = bsl_r(v817, v820, v766);
																		if a2 {
																			v830 = bsl_r(v817, v820, v767);
																			v831 = orr_r(v765, v817);
																			(v824, v825, v826) = (v831, v821, v830);
																			break 'b180;
																		} else {
																			(v824, v825, v826) = (v765, v821, v767);
																			break 'b180;
																		}
																	} else {
																		(v824, v825, v826) = (v765, v766, v767);
																		break 'b180;
																	}
																}
																v827 = bic_r(v778, v824);
																v828 = any(&v827);
																if v828 {
																	v835 = bsl_r(v827, add_r(v764, splat(1u32 as u32)), v764);
																	(v763, v764, v765, v766, v767) = (v827, v835, v824, v825, v826);
																	continue 'l144;
																} else {
																	(v770, v771, v772) = (v824, v825, v826);
																	break 'b152;
																}
															} else {
																(v770, v771, v772) = (v765, v766, v767);
																break 'b152;
															}
														} else {
															(v770, v771, v772) = (v765, v766, v767);
															break 'b152;
														}
													}
													v773 = bic_r(v650, v770);
													v774 = bsl_r(v773, v771, v772);
													v62 = v774;
													break 'b5;
												}
											} else {
												v62 = v649;
												break 'b5;
											}
										}
									} else {
										v62 = v609;
										break 'b5;
									}
								} else {
									v62 = v547;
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
					v62 = v314;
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

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe fn id347fffc1707579a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i86762dcae9158ccd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_col`, called.
pub(super) unsafe fn id34828185720a773(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn id3c72dc5080308c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	v1 = k;
	v10 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i6742f808a9883b62(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn id3c9b03e052f8100(cx: Cx) {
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
	i1b59c806a3ff884e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_scan_items_inner`, called.
pub(super) unsafe fn id3d8ef23a6a9bb5d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_width`, called.
pub(super) unsafe fn id3e485e8e09edaad(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `k0_put`, called.
pub(super) unsafe fn id3f6334466f370e1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i51d61f03528b7489(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `wv_cell`, called.
pub(super) unsafe fn id3fef231060c4bf9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: i64;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v214: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v225: R<4>;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v266: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 2])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, a1, a4);
							v84 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 2])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(32u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i29411e8a8db42cd5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(32u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i7eed43a68e454e34(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = i560fb4d4328bcde5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v145, a1, a4);
										v151 = ceq_r(v149, splat(4294967295u32 as u32));
										v152 = bic_r(v145, v151);
										v153 = ((-1i64 as i32) as i64);
										v156 = bsl_w(v145, bsl_w(v152, cat_w(v149, R([vdupq_n_u32(0); 2])), splat64(v153 as u64)), v136);
										v157 = orr_r(v135, v145);
										(v160, v161) = (v157, v156);
										break 'b25;
									} else {
										(v160, v161) = (v135, v136);
										break 'b25;
									}
								}
								v162 = bic_r(v137, v160);
								v163 = any(&v162);
								if v163 {
									'b30: {
										v166 = and_r(v140, v71);
										v167 = and_r(v162, v166);
										v168 = any(&v167);
										if v168 {
											v171 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v167, a1, a4);
											v180 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v171, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 2]))), v167);
											v182 = bsl_w(v167, cat_w(v180, R([vdupq_n_u32(0); 2])), v161);
											v183 = orr_r(v160, v167);
											(v186, v187) = (v183, v182);
											break 'b30;
										} else {
											(v186, v187) = (v160, v161);
											break 'b30;
										}
									}
									v188 = bic_r(v162, v186);
									v189 = any(&v188);
									if v189 {
										'b37: {
											v192 = and_r(v141, v96);
											v193 = and_r(v188, v192);
											v194 = any(&v193);
											if v194 {
												'b38: {
													v197 = i560fb4d4328bcde5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v193, a1, a4);
													v199 = ceq_r(v197, splat(4294967295u32 as u32));
													v200 = bic_r(v193, v199);
													v201 = ((-1i64 as i32) as i64);
													v202 = any(&v200);
													if v202 {
														v210 = ifcdbd5cc501ecf31(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v200, a1, v197, a4);
														v211 = bsl_w(v200, v210, splat64(v201 as u64));
														v214 = v211;
														break 'b38;
													} else {
														v214 = splat64(v201 as u64);
														break 'b38;
													}
												}
												v215 = bsl_w(v193, v214, v187);
												v216 = orr_r(v186, v193);
												(v205, v206) = (v216, v215);
												break 'b37;
											} else {
												(v205, v206) = (v186, v187);
												break 'b37;
											}
										}
										v207 = bic_r(v188, v205);
										v208 = any(&v207);
										if v208 {
											'b43: {
												v220 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v221 = and_r(v207, v220);
												v222 = any(&v221);
												if v222 {
													v225 = lda_u64(v54, v221);
													v230 = lda_u32(add64(v225, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v221);
													v232 = bsl_w(v221, cat_w(v230, R([vdupq_n_u32(0); 2])), v206);
													v233 = orr_r(v205, v221);
													(v236, v237) = (v233, v232);
													break 'b43;
												} else {
													(v236, v237) = (v205, v206);
													break 'b43;
												}
											}
											v238 = bic_r(v207, v236);
											v239 = any(&v238);
											if v239 {
												'b50: {
													v243 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v244 = and_r(v238, v243);
													v245 = any(&v244);
													if v245 {
														v248 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words2(iota(0)); stj_u64(v244, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v250 = i802b15c80616f8c8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v244, a1, a4, v248);
														v251 = v250;
														v252 = and_r(v244, v251);
														v253 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v254 = bsl_w(v252, v253, v237);
														v255 = orr_r(v236, v252);
														v256 = bic_r(v244, v255);
														v257 = any(&v256);
														if v257 {
															v266 = lda_u64(v54, v256);
															v273 = lda_u32(add64(v266, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v256);
															v275 = bsl_w(v256, cat_w(v273, R([vdupq_n_u32(0); 2])), v254);
															v276 = orr_r(v255, v256);
															(v260, v261) = (v276, v275);
															break 'b50;
														} else {
															(v260, v261) = (v255, v254);
															break 'b50;
														}
													} else {
														(v260, v261) = (v236, v237);
														break 'b50;
													}
												}
												v262 = bic_r(v238, v260);
												v264 = bsl_w(v262, cat_w(a4, R([vdupq_n_u32(0); 2])), v261);
												v49 = v264;
												break 'b5;
											} else {
												v49 = v237;
												break 'b5;
											}
										} else {
											v49 = v206;
											break 'b5;
										}
									} else {
										v49 = v187;
										break 'b5;
									}
								} else {
									v49 = v161;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = ib60e431acb9d82cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `one_level`, called.
pub(super) unsafe fn id4334704352f5012(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v68: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v107: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v100: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v151: R<2>;
	let mut v158: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v185: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v15 = false;
	v19 = 0i64;
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v32 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v33 = v32.wrapping_sub(1u32);
	v35 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), a2));
	v38 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v35), 1);
	v39 = add_r(a2, splat(1u32 as u32));
	v40 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v21, v33);
	(v42, v43) = (v3, a2);
	'l1: loop {
		'b6: {
			v44 = any(&v42);
			if v44 {
				'b7: {
					v46 = cgt_r(v43, splat(0u32 as u32));
					v47 = v46;
					v48 = and_r(v42, v47);
					v49 = any(&v48);
					if v49 {
						v54 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), sub_r(v43, splat(1u32 as u32))));
						v57 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v48, v54), 1);
						v58 = i2cd67e03e0507f53(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v48, a0, v40, v33, v57, v38);
						v59 = bsl_r(v48, v58, v46);
						v62 = v59;
						break 'b7;
					} else {
						v62 = v46;
						break 'b7;
					}
				}
				v63 = v62;
				v64 = and_r(v42, v63);
				v65 = any(&v64);
				if v65 {
					v68 = bsl_r(v64, sub_r(v43, splat(1u32 as u32)), v43);
					(v42, v43) = (v64, v68);
					continue 'l1;
				} else {
					(v71, v72, v73) = (v3, v39, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v71, v72, v73) = (v3, v39, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b15: {
						v77 = (((v22.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v78 = bsl_r(v71, splat(v77 as u32), v73);
						v79 = clt_r(v72, v78);
						v80 = v79;
						v81 = and_r(v71, v80);
						v82 = any(&v81);
						if v82 {
							v86 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v72));
							v89 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v81, v86), 1);
							v90 = i2cd67e03e0507f53(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v81, a0, v40, v33, v89, v38);
							v91 = bsl_r(v81, v90, v79);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v79;
							break 'b15;
						}
					}
					v95 = v94;
					v96 = and_r(v71, v95);
					v97 = any(&v96);
					if v97 {
						v100 = bsl_r(v96, add_r(v72, splat(1u32 as u32)), v72);
						(v71, v72, v73) = (v96, v100, v78);
						continue 'l6;
					} else {
						(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v107 = any(&v103);
					if v107 {
						v115 = clt_r(v104, v72);
						v116 = and_r(v103, v115);
						v117 = any(&v116);
						if v117 {
							v120 = cne_r(v104, a2);
							v121 = v120;
							v122 = and_r(v116, v121);
							v124 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), v104));
							v127 = ld_u32(base_on(&v122, 0u64.wrapping_add((v22 as u64))), ix_on(v122, v124), 1);
							v130 = and_r(v120, ceq_r(v127, splat(1u32 as u32)));
							v131 = and_r(v116, v130);
							v132 = bsl_r(v131, splat(if false { u32::MAX } else { 0 }), v105);
							v133 = orr_r(v106, v131);
							v134 = bic_r(v116, v133);
							v135 = any(&v134);
							if v135 {
								v139 = bsl_r(v134, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106) = (v134, v139, v132, v133);
								continue 'l14;
							} else {
								(v109, v110) = (v133, v132);
								break 'b22;
							}
						} else {
							(v109, v110) = (v106, v105);
							break 'b22;
						}
					} else {
						(v109, v110) = (v106, v105);
						break 'b22;
					}
				}
				'b28: {
					v111 = bic_r(v3, v109);
					v112 = any(&v111);
					if v112 {
						v142 = fla((cx.fp as u64).wrapping_add(10240), 352);
						v143 = fla((cx.fp as u64).wrapping_add(21504), 352);
						i9282a0432d95af59(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v111, a0, v28, v30, v38, v40, v33);
						v145 = fla((cx.fp as u64).wrapping_add(64000), 352);
						cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v111, 352);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v111, 352);
						v148 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v111, v142);
						(v153, v154, v155, v156, v157) = (v111, v148, splat64(v19 as u64), v109, v110);
						'l27: loop {
							'b33: {
								v158 = any(&v153);
								if v158 {
									v166 = cne_r(v154, splat(4294967295u32 as u32));
									v167 = and_r(v153, v166);
									v168 = any(&v167);
									if v168 {
										v171 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, a0, v28, v154);
										v172 = fla((cx.fp as u64).wrapping_add(40704), 80);
										i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, a0, v171);
										v174 = fla((cx.fp as u64).wrapping_add(52736), 80);
										cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v167, 80);
										v176 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, v172, v154, splat(v33 as u32));
										v177 = bsl_w(v167, v176, v155);
										(v180, v181, v182) = (v167, v43, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v183 = any(&v180);
												if v183 {
													v195 = clt_r(v181, v72);
													v198 = and_r(v195, ceq_r(v182, R([vdupq_n_u32(0); 2])));
													v199 = and_r(v180, v198);
													v200 = any(&v199);
													if v200 {
														'b44: {
															v203 = mul_r(splat(4u32 as u32), v181);
															v204 = add_r(splat(v26 as u32), v203);
															v207 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v199, v204), 1);
															v208 = cne_r(v207, splat(1u32 as u32));
															v209 = v208;
															v210 = and_r(v199, v209);
															v211 = any(&v210);
															if v211 {
																v214 = add_r(splat(v24 as u32), v203);
																v217 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v210, v214), 1);
																v218 = i1c4be96686446ecd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v210, a0, v217, v33);
																v220 = bsl_r(v210, eq64(v218, v177), v208);
																v223 = v220;
																break 'b44;
															} else {
																v223 = v208;
																break 'b44;
															}
														}
														v224 = bsl_r(v199, v223, v182);
														v225 = bic_r(v199, v156);
														v226 = any(&v225);
														if v226 {
															v229 = bsl_r(v225, add_r(v181, splat(1u32 as u32)), v181);
															(v180, v181, v182) = (v225, v229, v224);
															continue 'l34;
														} else {
															v185 = v224;
															break 'b39;
														}
													} else {
														v185 = v182;
														break 'b39;
													}
												} else {
													v185 = v182;
													break 'b39;
												}
											}
											v186 = bic_r(v167, v156);
											v188 = ceq_r(v185, R([vdupq_n_u32(0); 2]));
											v189 = and_r(v186, v188);
											v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v157);
											v191 = orr_r(v156, v189);
											v192 = bic_r(v167, v191);
											v193 = any(&v192);
											if v193 {
												v232 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v192, v142);
												v233 = bsl_r(v192, v232, v154);
												(v153, v154, v155, v156, v157) = (v192, v233, v177, v191, v190);
												continue 'l27;
											} else {
												(v160, v161) = (v191, v190);
												break 'b33;
											}
										}
									} else {
										(v160, v161) = (v156, v157);
										break 'b33;
									}
								} else {
									(v160, v161) = (v156, v157);
									break 'b33;
								}
							}
							v162 = bic_r(v111, v160);
							v163 = bsl_r(v162, splat(if true { u32::MAX } else { 0 }), v161);
							v151 = v163;
							break 'b28;
						}
					} else {
						v151 = v110;
						break 'b28;
					}
				}
				return v151;
			}
		}
	}
}

/// `layer_get`, called.
pub(super) unsafe fn id4b8dfa2b3569724(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i28ff2ea8e6420e87(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i2c5356ecdaec27c9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8dfd50f46527bf65(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `own_print`, called.
pub(super) unsafe fn id4ba6b251da54a34(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v23);
					v31 = i9848c9df7aece67d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `state_live`, called.
pub(super) unsafe fn id4c89bd7339874c3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i20f1fc8482c67a4a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn id4def53391056301(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_claimant`, called.
pub(super) unsafe fn id5498c5e1158f358(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: u32, a10: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, a9);
			v56 = i6e46420c7f0fca2e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = ib3e0d96ef26749bb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `wv_xemit`, called.
pub(super) unsafe fn id55c6a12f7089641(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			i3bc4e6400df92251(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe fn id59c7ae05c93466d(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn id5c53dbc4a6cccf1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	'b5: {
		v0 = k;
		v12 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v39 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v35)), a4), 1u32);
			v40 = lo::<2, 4>(v39);
			v42 = cne_r(v40, splat(255u32 as u32));
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53, v54) = (v43, v43, splat(v12 as u32));
				'l6: loop {
					v55 = any(&v52);
					if v55 {
						v57 = iota(cx.lid0 % 32);
						v58 = (words2(v57)[first(&v52) & 7] as u32);
						v60 = ceq_r(v57, splat(v58 as u32));
						v61 = and_r(v52, v60);
						v62 = (l64(a0)[first(&v61) & 7] as u64);
						v63 = (l64(a1)[first(&v61) & 7] as u64);
						v64 = (l64(a2)[first(&v61) & 7] as u64);
						v65 = (words2(a7)[first(&v61) & 7] as u32);
						v66 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v61, v62, v63, v64, a6, v65);
						v67 = bsl_r(v61, splat(v66 as u32), v54);
						v68 = bic_r(v52, v61);
						(v52, v53, v54) = (v68, v61, v67);
						continue 'l6;
					} else {
						v70 = bsl_r(v43, v54, v40);
						v48 = v70;
						break 'b5;
					}
				}
			} else {
				v48 = v40;
				break 'b5;
			}
		} else {
			v46 = i6742f808a9883b62(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, a3, a4, a5, a6, a7);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `clif_f17_first_child`, called.
pub(super) unsafe fn id5e4bb44066a5efe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = idae89203200e67b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `wave_head_size_items_inner`, called.
pub(super) unsafe fn id61019ac67587287(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

