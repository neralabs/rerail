//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i894aeb9c97127901(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v412: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v359: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v364: R<2>;
	let mut v415: R<2>;
	let mut v193: bool;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v376: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v437: R<4>;
	let mut v439: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v397: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v484: R<4>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v495: bool;
	let mut v546: u64;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v275: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v560: R<4>;
	let mut v562: R<4>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v558: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v574: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v592: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v543: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v654: bool;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v661: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v669: R<4>;
	let mut v671: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v679: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v694: bool;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v803: R<2>;
	let mut v804: u32;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v637: R<2>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<4>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: u32;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v808: bool;
	let mut v723: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v826: R<2>;
	let mut v741: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v839: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v757: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v777: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v880: u32;
	let mut v798: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = ib9c49b678a185de4(cx, fp.wrapping_add(37376), v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i17a3d264abc8cb3d(cx, fp.wrapping_add(37376), v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = if00f545094da7add(cx, fp.wrapping_add(37376), v59, v33, v79, v44);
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
									v105 = i7417764e98d10662(cx, fp.wrapping_add(37376), v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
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
						v116 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43264), 80);
										ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v141, a0, v123);
										v158 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = if00f545094da7add(cx, fp.wrapping_add(37376), v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 368);
							v180 = fla((fp as u64).wrapping_add(24320), 368);
							i26438e3c933ec487(cx, fp.wrapping_add(37376), v130, a0, a1, v44, v78);
							v182 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v130, 368);
							ib080e8fb83dc90d1(cx, fp.wrapping_add(37376), v130, splat64(a0 as u64), v179, v44, v147);
							v186 = iecdf7baaf11d5b2b(cx, fp.wrapping_add(37376), v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b80: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = i3851d4f0db10cda9(cx, fp.wrapping_add(37376), v213, a0, v123, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 2])), v211);
															v229 = v226;
															break 'b80;
														} else {
															v229 = v211;
															break 'b80;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b89: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i43ab5a2549018a1b(cx, fp.wrapping_add(37376), v221, a0, a1, v44, v78, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 2]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b104: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i1f9d9a47eaad5730(cx, fp.wrapping_add(37376), v250, a0, v33, v79, v44, v147, v78, v189, v178);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 2])), v248);
																v259 = v256;
																break 'b104;
															} else {
																v259 = v248;
																break 'b104;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v264, splat64(a0 as u64), a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b89;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b89;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b89;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b89;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b89;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = iecdf7baaf11d5b2b(cx, fp.wrapping_add(37376), v245, v179);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b83: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = i82b001f5846bebe6(cx, fp.wrapping_add(37376), v280, a0, a1, v147, a2, a3, a4, v196);
											v288 = v285;
											break 'b83;
										} else {
											v288 = splat(v14 as u32);
											break 'b83;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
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
					v293 = a0.wrapping_add(208u64);
					v294 = i982e8219f6a9b79f(cx, fp.wrapping_add(37376), v90, v33, v293, v44);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37384);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = ia2a2cc97e7eb1a01(cx, fp.wrapping_add(37376), v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43040);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = ldg_u32_o((0u64.wrapping_add((v328 as u64))) as *const u8, ix_on(v316, v331), 4);
							v336 = i84933b8803f657d7(cx, fp.wrapping_add(45568), v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i378cb669db7213b0(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 2]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 2])))), v372);
													v383 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v372, splat64(a0 as u64), a1, v340, v382, a3, a4, v342);
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b62;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b62;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b62;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					'b41: {
						v400 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v400 as u64) as *mut u8, 56);
						v402 = (fp as u64).wrapping_add(37416);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = (v403 <= 1u32);
						if v404 {
							v412 = v404;
							break 'b41;
						} else {
							v408 = (fp as u64).wrapping_add(37420);
							v409 = (((v408 as u64)) as *const u32).read_unaligned();
							v410 = (v409 == 2u32);
							v412 = v410;
							break 'b41;
						}
					}
					if ((!v412)) {
						v415 = bsl_r(v323, splat(0u32 as u32), v321);
						v63 = v415;
						break 'b5;
					} else {
						if v324 {
							'b63: {
								v418 = mul_r(splat(8u32 as u32), v44);
								v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(2u32 as u32))));
								v424 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v421), 1);
								v427 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(3u32 as u32))));
								v430 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v427), 1);
								v431 = ceq_r(v424, splat(4294967295u32 as u32));
								v432 = v431;
								v433 = bic_r(v323, v432);
								v434 = any(&v433);
								if v434 {
									v437 = fla((fp as u64).wrapping_add(43264), 80);
									ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v433, a0, v424);
									v439 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v433, 80);
									v442 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v443 = bsl_r(v433, v442, splat(0u32 as u32));
									v446 = v443;
									break 'b63;
								} else {
									v446 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v447 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v323, v51), 1);
								v451 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v447.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v452 = bic_r(v323, v451);
								v454 = bsl_r(v452, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v455 = i17b48177308671bf(cx, fp.wrapping_add(37376), v323, a0);
								v456 = v454;
								v457 = icd0480d311f7ef6c(cx, fp.wrapping_add(37376), v323, v293, v456, v455);
								v458 = sub_r(R([vdupq_n_u32(0); 2]), v456);
								v459 = icd0480d311f7ef6c(cx, fp.wrapping_add(37376), v323, v293, v458, v455);
								v461 = ceq_r(v430, splat(4294967295u32 as u32));
								v462 = and_r(v323, v461);
								v463 = any(&v462);
								if v463 {
									v467 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 2])));
									v468 = and_r(v462, v467);
									v469 = bsl_r(v468, splat(0u32 as u32), v321);
									v470 = orr_r(v320, v468);
									v471 = bic_r(v462, v470);
									v472 = any(&v471);
									if v472 {
										v481 = fla((fp as u64).wrapping_add(12800), 368);
										v482 = fla((fp as u64).wrapping_add(24576), 368);
										ic7fee0b885b36bd7(cx, fp.wrapping_add(37376), v471, a0, v424);
										v484 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v471, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v471, 368);
										v487 = iecdf7baaf11d5b2b(cx, fp.wrapping_add(37376), v471, v481);
										(v490, v491, v492, v493, v494) = (v471, v487, v470, v322, v469);
										'l84: loop {
											'b100: {
												v495 = any(&v490);
												if v495 {
													v505 = cne_r(v491, splat(4294967295u32 as u32));
													v506 = and_r(v490, v505);
													v507 = any(&v506);
													if v507 {
														'b110: {
															v510 = i43ab5a2549018a1b(cx, fp.wrapping_add(37376), v506, a0, a1, v44, v424, v491);
															v511 = ceq_r(v510, R([vdupq_n_u32(0); 2]));
															v512 = v511;
															v513 = bic_r(v506, v512);
															v514 = any(&v513);
															if v514 {
																v517 = i3b42f74da423caf4(cx, fp.wrapping_add(37376), v513, a0, a1, v44, v491, (-1i64 as i32));
																v519 = bsl_r(v513, ceq_r(v517, R([vdupq_n_u32(0); 2])), v511);
																v522 = v519;
																break 'b110;
															} else {
																v522 = v511;
																break 'b110;
															}
														}
														'b122: {
															v523 = v522;
															v524 = and_r(v506, v523);
															v525 = bic_r(v506, v524);
															v526 = bic_r(v525, v492);
															v527 = any(&v526);
															if v527 {
																v529 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v526, splat64(a0 as u64), a1, v491, v458, a3, a4, v493);
																v530 = bsl_r(v526, v529, v493);
																if a2 {
																	v539 = bsl_r(v526, v529, v494);
																	v540 = orr_r(v492, v526);
																	(v533, v534, v535) = (v540, v530, v539);
																	break 'b122;
																} else {
																	(v533, v534, v535) = (v492, v530, v494);
																	break 'b122;
																}
															} else {
																(v533, v534, v535) = (v492, v493, v494);
																break 'b122;
															}
														}
														v536 = bic_r(v506, v533);
														v537 = any(&v536);
														if v537 {
															v543 = iecdf7baaf11d5b2b(cx, fp.wrapping_add(37376), v536, v481);
															(v490, v491, v492, v493, v494) = (v536, v543, v533, v534, v535);
															continue 'l84;
														} else {
															(v497, v498, v499) = (v533, v534, v535);
															break 'b100;
														}
													} else {
														(v497, v498, v499) = (v492, v493, v494);
														break 'b100;
													}
												} else {
													(v497, v498, v499) = (v492, v493, v494);
													break 'b100;
												}
											}
											v500 = bic_r(v471, v497);
											v501 = bsl_r(v500, v498, v499);
											v502 = orr_r(v497, v500);
											(v475, v476, v477) = (v502, v498, v501);
											break 'b79;
										}
									} else {
										(v475, v476, v477) = (v470, v322, v469);
										break 'b79;
									}
								} else {
									(v475, v476, v477) = (v320, v322, v321);
									break 'b79;
								}
							}
							v478 = bic_r(v323, v475);
							v479 = any(&v478);
							if v479 {
								'b103: {
									v546 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v478, a0);
									v547 = v457;
									v548 = and_r(v478, v547);
									v549 = bic_r(v478, v547);
									v550 = any(&v548);
									if v550 {
										v553 = bic_r(v548, v461);
										v554 = any(&v553);
										if v554 {
											v560 = fla((fp as u64).wrapping_add(43264), 80);
											ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v553, a0, v430);
											v562 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v553, 80);
											v565 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v566 = bsl_r(v553, v565, splat(0u32 as u32));
											v557 = v566;
											break 'b103;
										} else {
											v557 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v557 = splat(v14 as u32);
										break 'b103;
									}
								}
								v558 = bsl_r(v549, v446, v557);
								(v569, v570, v571, v572, v573) = (v478, v446, v475, v476, v477);
								'l107: loop {
									'b119: {
										v574 = any(&v569);
										if v574 {
											v583 = clt_r(v570, v558);
											v584 = and_r(v569, v583);
											v585 = any(&v584);
											if v585 {
												'b129: {
													if ((v546 != 0u64)) {
														{ let b = bits(&v584); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v595 = i3851d4f0db10cda9(cx, fp.wrapping_add(37376), v584, a0, v430, v570);
													v596 = ceq_r(v595, R([vdupq_n_u32(0); 2]));
													v597 = v596;
													v598 = bic_r(v584, v597);
													v599 = any(&v598);
													if v599 {
														v601 = i43ab5a2549018a1b(cx, fp.wrapping_add(37376), v598, a0, a1, v44, v430, v570);
														v603 = bsl_r(v598, ceq_r(v601, R([vdupq_n_u32(0); 2])), v596);
														v606 = v603;
														break 'b135;
													} else {
														v606 = v596;
														break 'b135;
													}
												}
												'b143: {
													v607 = v606;
													v608 = bic_r(v584, v607);
													v609 = any(&v608);
													if v609 {
														v611 = i3b42f74da423caf4(cx, fp.wrapping_add(37376), v608, a0, a1, v44, v570, (1i64 as i32));
														v613 = bsl_r(v608, ceq_r(v611, R([vdupq_n_u32(0); 2])), v606);
														v616 = v613;
														break 'b143;
													} else {
														v616 = v606;
														break 'b143;
													}
												}
												'b152: {
													v617 = v616;
													v618 = and_r(v584, v617);
													v619 = bic_r(v584, v618);
													v620 = bic_r(v619, v571);
													v621 = any(&v620);
													if v621 {
														v623 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v620, splat64(a0 as u64), a1, v570, v456, a3, a4, v572);
														v624 = bsl_r(v620, v623, v572);
														if a2 {
															v633 = bsl_r(v620, v623, v573);
															v634 = orr_r(v571, v620);
															(v627, v628, v629) = (v634, v624, v633);
															break 'b152;
														} else {
															(v627, v628, v629) = (v571, v624, v573);
															break 'b152;
														}
													} else {
														(v627, v628, v629) = (v571, v572, v573);
														break 'b152;
													}
												}
												v630 = bic_r(v584, v627);
												v631 = any(&v630);
												if v631 {
													v637 = add_r(v570, splat(1u32 as u32));
													(v569, v570, v571, v572, v573) = (v630, v637, v627, v628, v629);
													continue 'l107;
												} else {
													(v576, v577, v578) = (v627, v628, v629);
													break 'b119;
												}
											} else {
												(v576, v577, v578) = (v571, v572, v573);
												break 'b119;
											}
										} else {
											(v576, v577, v578) = (v571, v572, v573);
											break 'b119;
										}
									}
									v579 = bic_r(v478, v576);
									v580 = any(&v579);
									if v580 {
										v642 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 2])));
										v643 = and_r(v579, v642);
										v644 = bsl_r(v643, v577, v578);
										v645 = orr_r(v576, v643);
										v646 = bic_r(v579, v645);
										v647 = any(&v646);
										if v647 {
											(v652, v653) = (v646, v430);
											'l134: loop {
												'b142: {
													v654 = any(&v652);
													if v654 {
														v661 = cne_r(v653, splat(4294967295u32 as u32));
														v664 = and_r(v661, cne_r(v653, v424));
														v665 = and_r(v652, v664);
														v666 = any(&v665);
														if v666 {
															v669 = fla((fp as u64).wrapping_add(13312), 80);
															ie57d6f7279e52dbe(cx, fp.wrapping_add(37376), v665, a0, v653);
															v671 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v665, 80);
															v674 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v675 = bsl_r(v665, v674, v653);
															v676 = bic_r(v665, v645);
															(v652, v653) = (v676, v675);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v657 = ceq_r(v653, v424);
													v658 = and_r(v646, v657);
													v659 = any(&v658);
													if v659 {
														v679 = bsl_r(v658, v430, v653);
														(v688, v689, v690, v691, v692, v693) = (v658, v679, splat(v14 as u32), v645, v577, v644);
														'l148: loop {
															'b161: {
																v694 = any(&v688);
																if v694 {
																	v701 = cne_r(v689, v424);
																	v702 = and_r(v688, v701);
																	v703 = any(&v702);
																	if v703 {
																		v706 = fla((fp as u64).wrapping_add(13312), 80);
																		v707 = fla((fp as u64).wrapping_add(15872), 80);
																		ie57d6f7279e52dbe(cx, fp.wrapping_add(37376), v702, a0, v689);
																		v709 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v702, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v702, 80);
																		v713 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v714 = bsl_r(v702, v713, v690);
																		v715 = i6d3c21a438f1aa19(cx, fp.wrapping_add(37376), v702, v706);
																		(v718, v719, v720, v721, v722) = (v702, 0u32, v691, v692, v693);
																		'l163: loop {
																			'b173: {
																				v723 = any(&v718);
																				if v723 {
																					v732 = clt_r(splat(v719 as u32), v715);
																					v733 = and_r(v718, v732);
																					v734 = any(&v733);
																					if v734 {
																						'b179: {
																							if ((v546 != 0u64)) {
																								{ let b = bits(&v733); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v744 = i6faf42aa4b6bb119(cx, fp.wrapping_add(37376), v733, splat64(a0 as u64), v706, splat(v719 as u32));
																							v745 = ceq_r(v744, splat(4294967295u32 as u32));
																							v747 = orr_r(v745, cge_r(v744, v446));
																							v748 = v747;
																							v749 = bic_r(v733, v748);
																							v750 = any(&v749);
																							if v750 {
																								v752 = i3851d4f0db10cda9(cx, fp.wrapping_add(37376), v749, a0, v714, v744);
																								v754 = bsl_r(v749, ceq_r(v752, R([vdupq_n_u32(0); 2])), v747);
																								v757 = v754;
																								break 'b185;
																							} else {
																								v757 = v747;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v758 = v757;
																							v759 = bic_r(v733, v758);
																							v760 = any(&v759);
																							if v760 {
																								v762 = i43ab5a2549018a1b(cx, fp.wrapping_add(37376), v759, a0, a1, v44, v424, v744);
																								v764 = bsl_r(v759, ceq_r(v762, R([vdupq_n_u32(0); 2])), v757);
																								v767 = v764;
																								break 'b191;
																							} else {
																								v767 = v757;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v768 = v767;
																							v769 = bic_r(v733, v768);
																							v770 = any(&v769);
																							if v770 {
																								v772 = i3b42f74da423caf4(cx, fp.wrapping_add(37376), v769, a0, a1, v44, v744, (-1i64 as i32));
																								v774 = bsl_r(v769, ceq_r(v772, R([vdupq_n_u32(0); 2])), v767);
																								v777 = v774;
																								break 'b197;
																							} else {
																								v777 = v767;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v778 = v777;
																							v779 = and_r(v733, v778);
																							v780 = bic_r(v733, v779);
																							v781 = bic_r(v780, v720);
																							v782 = any(&v781);
																							if v782 {
																								v784 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v781, splat64(a0 as u64), a1, v744, v458, a3, a4, v721);
																								v785 = bsl_r(v781, v784, v721);
																								if a2 {
																									v794 = bsl_r(v781, v784, v722);
																									v795 = orr_r(v720, v781);
																									(v788, v789, v790) = (v795, v785, v794);
																									break 'b207;
																								} else {
																									(v788, v789, v790) = (v720, v785, v722);
																									break 'b207;
																								}
																							} else {
																								(v788, v789, v790) = (v720, v721, v722);
																								break 'b207;
																							}
																						}
																						v791 = bic_r(v733, v788);
																						v792 = any(&v791);
																						if v792 {
																							v798 = v719.wrapping_add(1u32);
																							(v718, v719, v720, v721, v722) = (v791, v798, v788, v789, v790);
																							continue 'l163;
																						} else {
																							(v725, v726, v727) = (v788, v789, v790);
																							break 'b173;
																						}
																					} else {
																						(v725, v726, v727) = (v720, v721, v722);
																						break 'b173;
																					}
																				} else {
																					(v725, v726, v727) = (v720, v721, v722);
																					break 'b173;
																				}
																			}
																			v728 = bic_r(v702, v725);
																			v729 = bsl_r(v728, v714, v689);
																			(v688, v689, v690, v691, v692, v693) = (v728, v729, v714, v725, v726, v727);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v696 = bic_r(v658, v691);
															v697 = bsl_r(v696, v692, v693);
															v698 = orr_r(v691, v696);
															(v682, v683, v684) = (v698, v692, v697);
															break 'b149;
														}
													} else {
														(v682, v683, v684) = (v645, v577, v644);
														break 'b149;
													}
												}
												v685 = bic_r(v646, v682);
												v686 = any(&v685);
												if v686 {
													(v803, v804, v805, v806, v807) = (v685, 0u32, v682, v683, v684);
													'l162: loop {
														'b170: {
															v808 = any(&v803);
															if v808 {
																v817 = clt_r(splat(v804 as u32), v446);
																v818 = and_r(v803, v817);
																v819 = any(&v818);
																if v819 {
																	'b178: {
																		if ((v546 != 0u64)) {
																			{ let b = bits(&v818); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v829 = ic3e84d5a8648f0cb(cx, fp.wrapping_add(37376), v818, a0, v424, v804);
																		v830 = ceq_r(v829, R([vdupq_n_u32(0); 2]));
																		v831 = v830;
																		v832 = bic_r(v818, v831);
																		v833 = any(&v832);
																		if v833 {
																			v835 = ic3e84d5a8648f0cb(cx, fp.wrapping_add(37376), v832, a0, v430, v804);
																			v836 = bsl_r(v832, v835, v830);
																			v839 = v836;
																			break 'b184;
																		} else {
																			v839 = v830;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v840 = v839;
																		v841 = bic_r(v818, v840);
																		v842 = any(&v841);
																		if v842 {
																			v844 = i207bfd36800597ec(cx, fp.wrapping_add(37376), v841, a0, a1, v44, v424, v804);
																			v846 = bsl_r(v841, ceq_r(v844, R([vdupq_n_u32(0); 2])), v839);
																			v849 = v846;
																			break 'b190;
																		} else {
																			v849 = v839;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v850 = v849;
																		v851 = bic_r(v818, v850);
																		v852 = any(&v851);
																		if v852 {
																			v854 = i3fa91b16d495f4b7(cx, fp.wrapping_add(37376), v851, a0, a1, v44, v804, (-1i64 as i32));
																			v856 = bsl_r(v851, ceq_r(v854, R([vdupq_n_u32(0); 2])), v849);
																			v859 = v856;
																			break 'b196;
																		} else {
																			v859 = v849;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v860 = v859;
																		v861 = and_r(v818, v860);
																		v862 = bic_r(v818, v861);
																		v863 = bic_r(v862, v805);
																		v864 = any(&v863);
																		if v864 {
																			v866 = iaa4568e593826e49(cx, fp.wrapping_add(37376), v863, splat64(a0 as u64), a1, splat(v804 as u32), v458, a3, a4, v806);
																			v867 = bsl_r(v863, v866, v806);
																			if a2 {
																				v876 = bsl_r(v863, v866, v807);
																				v877 = orr_r(v805, v863);
																				(v870, v871, v872) = (v877, v867, v876);
																				break 'b204;
																			} else {
																				(v870, v871, v872) = (v805, v867, v807);
																				break 'b204;
																			}
																		} else {
																			(v870, v871, v872) = (v805, v806, v807);
																			break 'b204;
																		}
																	}
																	v873 = bic_r(v818, v870);
																	v874 = any(&v873);
																	if v874 {
																		v880 = v804.wrapping_add(1u32);
																		(v803, v804, v805, v806, v807) = (v873, v880, v870, v871, v872);
																		continue 'l162;
																	} else {
																		(v810, v811, v812) = (v870, v871, v872);
																		break 'b170;
																	}
																} else {
																	(v810, v811, v812) = (v805, v806, v807);
																	break 'b170;
																}
															} else {
																(v810, v811, v812) = (v805, v806, v807);
																break 'b170;
															}
														}
														v813 = bic_r(v685, v810);
														v814 = bsl_r(v813, v811, v812);
														v63 = v814;
														break 'b5;
													}
												} else {
													v63 = v684;
													break 'b5;
												}
											}
										} else {
											v63 = v644;
											break 'b5;
										}
									} else {
										v63 = v578;
										break 'b5;
									}
								}
							} else {
								v63 = v477;
								break 'b5;
							}
						} else {
							v63 = v321;
							break 'b5;
						}
					}
				} else {
					v63 = v321;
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

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i896dd588de4b4b09(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i2d3ae9af07841198(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `ix_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8997ee3a373c8240(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `ch_reaches`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a0e8dc400584b63(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v52: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v57: bool;
	let mut v73: u64;
	let mut v74: u32;
	let mut v170: bool;
	let mut v58: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v156: u32;
	let mut v92: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: bool;
	let mut v189: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v204: bool;
	let mut v205: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v210: u32;
	let mut v103: bool;
	let mut v136: u32;
	let mut v148: u32;
	let mut v105: bool;
	let mut v144: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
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
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v16 {
				(v42, v43) = (0u32, false);
				'l11: loop {
					'b19: {
						v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v42));
						v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v50 = (v49 == 0u32);
						if v50 {
							v63 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = (v63 > 0u32);
							v67 = v64;
							break 'b19;
						} else {
							v67 = v50;
							break 'b19;
						}
					}
					'b27: {
						if ((!v67)) {
							v57 = v43;
							break 'b27;
						} else {
							v73 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
							v74 = (((v73 as u64)) as *const u32).read_unaligned();
							if ((((v74 & 4u32)) != 0u32)) {
								v57 = v43;
								break 'b27;
							} else {
								v81 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v86 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as *const u32).read_unaligned();
								v90 = (((a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v16 {
									v92 = 0u32;
									'l41: loop {
										'b49: {
											v94 = 2784u32.wrapping_add(16u32.wrapping_mul(v92));
											v98 = (((a0.wrapping_add(((v94.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v99 = (v98 == 0u32);
											if v99 {
												v111 = (((a0.wrapping_add(((v94.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v112 = (v111 > 0u32);
												v115 = v112;
												break 'b49;
											} else {
												v115 = v99;
												break 'b49;
											}
										}
										'b57: {
											if ((!v115)) {
												break 'b57;
											} else {
												'b66: {
													v121 = (((a0.wrapping_add(((v94 as u64))) as u64)) as *const u32).read_unaligned();
													v126 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v121)) as u64))) as u64)) as *const u32).read_unaligned();
													v130 = (((a0.wrapping_add(((v126.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 != a3)) {
														v136 = (((a0.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v136 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v105 = i40256188b76e10c5(cx, fp.wrapping_add(3072), v2, a0, a2, v92, v90);
												if ((!v105)) {
													break 'b57;
												} else {
													v144 = (((v73 as u64)) as *const u32).read_unaligned();
													(((v73 as u64)) as *mut u32).write_unaligned(((v144 | 4u32)));
													v57 = true;
													break 'b27;
												}
											}
										}
										v103 = any(&v2);
										if v103 {
											v148 = v92.wrapping_add(1u32);
											if v103 {
												if ((v148 < a1)) {
													v92 = v148;
													continue 'l41;
												} else {
													v57 = v43;
													break 'b27;
												}
											} else {
												v57 = v43;
												break 'b27;
											}
										} else {
											v57 = v43;
											break 'b27;
										}
									}
								} else {
									v57 = v43;
									break 'b27;
								}
							}
						}
					}
					v58 = any(&v2);
					if v58 {
						v156 = v42.wrapping_add(1u32);
						if v58 {
							if ((v156 < a1)) {
								(v42, v43) = (v156, v57);
								continue 'l11;
							} else {
								v52 = v57;
								break 'b12;
							}
						} else {
							v52 = v57;
							break 'b12;
						}
					} else {
						v52 = v57;
						break 'b12;
					}
				}
			} else {
				v52 = false;
				break 'b12;
			}
		}
		'b22: {
			v53 = any(&v2);
			if v53 {
				if v52 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v53 {
				if v53 {
					if v16 {
						(v172, v173) = (0u32, false);
						'l42: loop {
							'b52: {
								v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
								v178 = a0.wrapping_add(((v175.wrapping_add(8u32) as u64)));
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								if ((((v179 & 4u32)) != 0u32)) {
									v189 = (((a0.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v189)) as u64))) as u64)) as *const u32).read_unaligned();
									v198 = (((a0.wrapping_add(((v194.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v198 == a4)) {
										v204 = true;
										break 'b52;
									} else {
										v204 = v173;
										break 'b52;
									}
								} else {
									v204 = v173;
									break 'b52;
								}
							}
							v205 = (((v178 as u64)) as *const u32).read_unaligned();
							(((v178 as u64)) as *mut u32).write_unaligned(((v205 & ((!4u32)))));
							if v53 {
								v210 = v172.wrapping_add(1u32);
								if v53 {
									if ((v210 < a1)) {
										(v172, v173) = (v210, v204);
										continue 'l42;
									} else {
										v170 = v204;
										break 'b32;
									}
								} else {
									v170 = v204;
									break 'b32;
								}
							} else {
								v170 = v204;
								break 'b32;
							}
						}
					} else {
						v170 = false;
						break 'b32;
					}
				} else {
					v170 = false;
					break 'b32;
				}
			} else {
				v170 = v15;
				break 'b32;
			}
		}
		return v170;
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a47f6294bee93ed(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a5dc75d5b38860b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a742b46f8fc3940(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8adf197329ee3ad1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = if2f7b2cd81d404b5(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8af628696de5575c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v86: R<2>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v89: R<4>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = ica2d47e8ac4cdcee(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i16d3906693498af8(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = ibd8b7512347812b0(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										id97c77068fe33fd1(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v94 = mul_r(splat(4u32 as u32), a6);
						stg_u32_o((0u64.wrapping_add((v93 as u64)).wrapping_add((a5 as u64))) as *mut u8, v94, 1, v53, splat((-1i64 as i32) as u32));
						ice2d2debfc5c7dff(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b01c39af12ab05e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i20dca0bc54e6f52c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icf91a007de98e9c7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_byte`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b1c97203ec17fcd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u8 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b374533a1159e53(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = idd8953bb6146a07c(cx, fp.wrapping_add(2048), v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b618e136e02b905(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = if4efe24dd03617c6(cx, fp.wrapping_add(8704), v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8bbb4769f0f49cb8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8bf3dcf4f7ba5757(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i0993ed4a0ec6581a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i538e85c337c66d8f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `cache_index_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c2c1ad0f496978c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = ib55ddacc3948c449(cx, fp.wrapping_add(2560), v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `phase_pstarts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c659449bdcf5c29(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i842aa1b72af2fc52(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = i842aa1b72af2fc52(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	stg_u32_o((0u64.wrapping_add((v8 as u64))) as *mut u8, v12, 1, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `ch_measure`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ce9beed1c09cb2e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v218: i64;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v215: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v184: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v32 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v36 = add_r(v32, splat(4u32 as u32));
	v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v40 = add_r(v32, splat(8u32 as u32));
	v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v44 = add_r(v32, splat(12u32 as u32));
	v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v48 = i327bdff778cfdac0(cx, fp.wrapping_add(12288), v5, a0, a2);
	v50 = ceq_r(v48, splat(4294967295u32 as u32));
	v51 = and_r(v5, v50);
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = ibd8b7512347812b0(cx, fp.wrapping_add(12288), v52, a0, v28, a2, 0u32);
		v56 = ibd8b7512347812b0(cx, fp.wrapping_add(12288), v52, a0, v28, a2, 1u32);
		v57 = i8e2d48086e11a546(cx, fp.wrapping_add(12288), v52, a0, a1, v55, v56);
		v58 = ia8558a15ba988a69(cx, fp.wrapping_add(12288), v52, a0, v55, v56, true, (0i64 as i64), (0i64 as i64));
		(v61, v62, v63, v64, v65, v66, v67, v68, v69, v70) = (v52, v58, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v61);
				if v71 {
					v80 = cne_r(v62, splat(4294967295u32 as u32));
					v81 = and_r(v61, v80);
					v82 = any(&v81);
					if v82 {
						'b13: {
							v85 = icc08cd4eb20bb63b(cx, fp.wrapping_add(19968), v81, a0, splat(v30 as u32), v62, splat(2u32 as u32));
							v86 = bsl_w(v81, v85, v63);
							v87 = icc08cd4eb20bb63b(cx, fp.wrapping_add(19968), v81, a0, splat(v30 as u32), v62, splat(3u32 as u32));
							v88 = bsl_w(v81, v87, v64);
							v89 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v65);
							v90 = i2f08b5a50c376c3f(cx, fp.wrapping_add(12288), v81, a0, v55, v56, v86, v88);
							v92 = bsl_r(v81, add_r(v66, splat(1u32 as u32)), v66);
							v93 = cgt_r(v90, splat(16u32 as u32));
							v96 = and_r(v93, ceq_r(v67, splat(0u32 as u32)));
							v97 = and_r(v81, v96);
							v98 = bsl_r(v97, splat(2u32 as u32), v67);
							v99 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v81, a0, splat(v30 as u32), v62, splat(4u32 as u32));
							v100 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v81, a0, splat(v30 as u32), v62, splat(5u32 as u32));
							v101 = icce217b7f4c05f7e(cx, fp.wrapping_add(12288), v81, a1, v99, v100);
							v103 = cne_r(v101, splat(0u32 as u32));
							v104 = and_r(v81, v103);
							v105 = any(&v104);
							if v105 {
								v108 = i1e2a79e050fcfb1c(cx, fp.wrapping_add(12288), v104, a0, v55, v56, v86, v88);
								v109 = cgt_r(v108, splat(16u32 as u32));
								v112 = and_r(v109, ceq_r(v98, splat(0u32 as u32)));
								v113 = and_r(v104, v112);
								v114 = bsl_r(v113, splat(2u32 as u32), v98);
								v116 = bsl_r(v104, add_r(v68, v108), v68);
								(v119, v120, v121) = (v104, v116, v114);
								break 'b13;
							} else {
								(v119, v120, v121) = (v16, v68, v98);
								break 'b13;
							}
						}
						'b21: {
							v122 = bic_r(v81, v119);
							v123 = bic_r(v122, v51);
							v124 = any(&v123);
							if v124 {
								'b26: {
									v126 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v123, a0, splat(v30 as u32), v62, splat(4u32 as u32));
									v128 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
									v131 = eq64(v126, splat64(((v128 as i64)) as u64));
									v132 = and_r(v123, v131);
									v133 = any(&v132);
									if v133 {
										'b29: {
											v143 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v132, a0, splat(v30 as u32), v62, splat(5u32 as u32));
											v145 = ceq_r(v90, splat(0u32 as u32));
											v146 = bic_r(v132, v145);
											v149 = i9be3f7e0fae82d31(cx, fp.wrapping_add(12288), v132, a1, v143, bsl_r(v146, sub_r(v90, splat(1u32 as u32)), splat(0u32 as u32)));
											v151 = cne_r(v149, splat(4294967295u32 as u32));
											v152 = and_r(v132, v151);
											v153 = bic_r(v132, v151);
											v154 = any(&v152);
											if v154 {
												v164 = i5cb9b99401824569(cx, fp.wrapping_add(12288), v152, a1, v149);
												v166 = cgt_r(v164, v90);
												v167 = bic_r(v152, v166);
												v170 = bsl_r(v152, add_r(v120, bsl_r(v167, v90, v164)), v120);
												v173 = v170;
												break 'b29;
											} else {
												v173 = v120;
												break 'b29;
											}
										}
										v175 = ceq_r(v121, splat(0u32 as u32));
										v176 = and_r(v153, v175);
										v177 = bsl_r(v176, splat(10u32 as u32), v121);
										v178 = orr_r(v119, v132);
										(v157, v158, v159) = (v178, v173, v177);
										break 'b26;
									} else {
										(v157, v158, v159) = (v119, v120, v121);
										break 'b26;
									}
								}
								v160 = bic_r(v123, v157);
								v161 = bic_r(v160, v51);
								v162 = any(&v161);
								if v162 {
									v181 = bsl_r(v161, add_r(v158, v90), v158);
									v182 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v161, a0, splat(v30 as u32), v62, splat(4u32 as u32));
									v184 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
									v187 = eq64(v182, splat64(((v184 as i64)) as u64));
									v188 = and_r(v161, v187);
									v189 = orr_r(v157, v188);
									v190 = bic_r(v161, v189);
									v191 = bic_r(v190, v51);
									v192 = any(&v191);
									if v192 {
										v196 = bsl_r(v191, add_r(v69, splat(1u32 as u32)), v69);
										v197 = icc08cd4eb20bb63b(cx, fp.wrapping_add(12288), v191, a0, splat(v30 as u32), v62, splat(5u32 as u32));
										v198 = i6cff221b3d515d62(cx, fp.wrapping_add(12288), v191, a1, v197, v90);
										v200 = ceq_r(v198, splat(4294967295u32 as u32));
										v201 = and_r(v191, v200);
										v202 = bic_r(v191, v200);
										v204 = bsl_r(v201, add_r(v70, splat(1u32 as u32)), v70);
										v205 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
										v207 = and_r(v205, cne_r(v198, splat(6u32 as u32)));
										v210 = and_r(v207, ceq_r(v159, splat(0u32 as u32)));
										v211 = and_r(v202, v210);
										v212 = bsl_r(v211, splat(3u32 as u32), v159);
										(v136, v137, v138, v139) = (v212, v181, v196, v204);
										break 'b21;
									} else {
										(v136, v137, v138, v139) = (v159, v181, v69, v70);
										break 'b21;
									}
								} else {
									(v136, v137, v138, v139) = (v159, v158, v69, v70);
									break 'b21;
								}
							} else {
								(v136, v137, v138, v139) = (v121, v120, v69, v70);
								break 'b21;
							}
						}
						v140 = bic_r(v81, v51);
						v141 = any(&v140);
						if v141 {
							v215 = i728eb64adb29dc63(cx, fp.wrapping_add(12288), v140, a0, v55, v56, v89, v86, v88);
							(v61, v62, v63, v64, v65, v66, v67, v68, v69, v70) = (v140, v215, v86, v88, v89, v92, v136, v137, v138, v139);
							continue 'l3;
						} else {
							(v73, v74, v75, v76, v77) = (v92, v136, v137, v138, v139);
							break 'b8;
						}
					} else {
						(v73, v74, v75, v76, v77) = (v66, v67, v68, v69, v70);
						break 'b8;
					}
				} else {
					(v73, v74, v75, v76, v77) = (v66, v67, v68, v69, v70);
					break 'b8;
				}
			}
			if v53 {
				'b18: {
					v218 = ((-1i64 as i32) as i64);
					v219 = i775089d0bc72d65f(cx, fp.wrapping_add(12288), v52, a0, v55, v56, v218, v218);
					v221 = cgt_r(v73, splat(64u32 as u32));
					v222 = and_r(v52, v221);
					v223 = bic_r(v52, v221);
					v224 = bsl_r(v222, splat(1u32 as u32), v74);
					v225 = cgt_r(v219, splat(16u32 as u32));
					v228 = and_r(v225, ceq_r(v224, splat(0u32 as u32)));
					v229 = and_r(v223, v228);
					v230 = bsl_r(v229, splat(2u32 as u32), v224);
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v52, v232);
					v234 = any(&v233);
					if v234 {
						{ let i = words2(v44); stj_u32(v233, v230, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v238 = orr_r(v51, v233);
						v241 = v238;
						break 'b18;
					} else {
						v241 = v51;
						break 'b18;
					}
				}
				v242 = bic_r(v52, v241);
				v243 = any(&v242);
				if v243 {
					v245 = v57;
					v246 = bic_r(v242, v245);
					v248 = add_r(v73, bsl_r(v246, splat(1u32 as u32), splat(0u32 as u32)));
					v251 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v248, splat(1u32 as u32))));
					{ let i = words2(v32); stj_u32(v242, add_r(v251, mul_r(splat(4u32 as u32), add_r(v75, v219))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v36); stj_u32(v242, bsl_r(v246, add_r(splat(2u32 as u32), v76), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v40); stj_u32(v242, orr_r(v248, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v77.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `sk_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e1358a9c0d3aa36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

