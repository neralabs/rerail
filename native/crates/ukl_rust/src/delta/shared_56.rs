//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibbe0d82161f22a11(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a4 = R([a4_0, a4_1]);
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
		v44 = i05ad92b8f2721b41(cx, fp.wrapping_add(37888), v3[0], v3[1], v33, v43[0], v43[1]);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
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
						v78 = i9118924706814222(cx, fp.wrapping_add(37888), v59[0], v59[1], a0, v44[0], v44[1], v67[0], v67[1], ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i49ccc863f02140de(cx, fp.wrapping_add(37888), v59[0], v59[1], v33, v79, v44[0], v44[1]);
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
									v105 = i9cbaaa6c2ea97af5(cx, fp.wrapping_add(37888), v95[0], v95[1], a0, a1[0], a1[1], v80[0], v80[1], a2, a3, a4[0], a4[1], 0u32);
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
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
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
										v156 = fla((fp as u64).wrapping_add(43776), 80);
										i4ef657b8f2763438(cx, fp.wrapping_add(47104), v141[0], v141[1], a0, v123[0], v123[1]);
										v158 = fla((fp as u64).wrapping_add(55808), 80);
										cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
								v147 = i49ccc863f02140de(cx, fp.wrapping_add(37888), v130[0], v130[1], v33, v79, v44[0], v44[1]);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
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
							v179 = fla((fp as u64).wrapping_add(12544), 376);
							v180 = fla((fp as u64).wrapping_add(24576), 376);
							i4f5bd91617ca72fd(cx, fp.wrapping_add(37888), v130[0], v130[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1]);
							v182 = fla((fp as u64).wrapping_add(73216), 376);
							cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(73216), &v130, 376);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24576), &v130, 376);
							{ let c0: R<4> = splat64(a0 as u64); i34a63bc0bc6c74b2(cx, fp.wrapping_add(37888), v130[0], v130[1], c0[0], c0[1], c0[2], c0[3], v179[0], v179[1], v179[2], v179[3], a1[0], a1[1], v44[0], v44[1], v147[0], v147[1]) };
							v186 = ieefca363b774d414(cx, fp.wrapping_add(37888), v130[0], v130[1], v179[0], v179[1], v179[2], v179[3]);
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
															v224 = i58bee4a162119c6a(cx, fp.wrapping_add(37888), v213[0], v213[1], a0, v123[0], v123[1], v189[0], v189[1]);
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
													v232 = if90fe0b44732e9c0(cx, fp.wrapping_add(37888), v221[0], v221[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1], v189[0], v189[1]);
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
																v254 = if354a71eb196cb6b(cx, fp.wrapping_add(37888), v250[0], v250[1], a0, v33, v79, v44[0], v44[1], v147[0], v147[1], v78[0], v78[1], v189[0], v189[1], v178[0], v178[1]);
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
															v267 = { let c0: R<2> = splat((1i64 as i32) as u32); icd045a99a361eff6(cx, fp.wrapping_add(37888), v264[0], v264[1], a0, a1[0], a1[1], v189[0], v189[1], c0[0], c0[1], a3, a4[0], a4[1], v191[0], v191[1]) };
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
												v275 = ieefca363b774d414(cx, fp.wrapping_add(37888), v245[0], v245[1], v179[0], v179[1], v179[2], v179[3]);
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
											v285 = ic0cd898e4b174a1a(cx, fp.wrapping_add(37888), v280[0], v280[1], a0, a1[0], a1[1], v147[0], v147[1], a2, a3, a4[0], a4[1], v196[0], v196[1]);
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
					v294 = i52b53da9651b2c37(cx, fp.wrapping_add(37888), v90[0], v90[1], v33, v293, v44[0], v44[1]);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37888);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37896);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = i737ba284632ba81a(cx, fp.wrapping_add(37888), v297[0], v297[1], v293, v294[0], v294[1]);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43520);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43552);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = ldg_u32_o((0u64.wrapping_add((v328 as u64))) as *const u8, ix_on(v316, v331), 4);
							v336 = i6da35f13e2c95b6a(cx, fp.wrapping_add(46080), v316[0], v316[1], a0, v335[0], v335[1]);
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
												v359 = i8de33ad058794304(cx, fp.wrapping_add(37888), v355[0], v355[1], a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = { let c0: R<4> = splat64(a0 as u64); id522dce27d2bf660(cx, fp.wrapping_add(37888), v355[0], v355[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v336[0], v336[1], v336[2], v336[3], v340[0], v340[1]) };
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 2]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 2])))), v372);
													v383 = icd045a99a361eff6(cx, fp.wrapping_add(37888), v372[0], v372[1], a0, a1[0], a1[1], v340[0], v340[1], v382[0], v382[1], a3, a4[0], a4[1], v342[0], v342[1]);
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
						v400 = (fp as u64).wrapping_add(37888);
						core::ptr::copy((v293 as u64) as *const u8, (v400 as u64) as *mut u8, 56);
						v402 = (fp as u64).wrapping_add(37928);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = (v403 <= 1u32);
						if v404 {
							v412 = v404;
							break 'b41;
						} else {
							v408 = (fp as u64).wrapping_add(37932);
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
									v437 = fla((fp as u64).wrapping_add(43776), 80);
									i4ef657b8f2763438(cx, fp.wrapping_add(47104), v433[0], v433[1], a0, v424[0], v424[1]);
									v439 = fla((fp as u64).wrapping_add(55808), 80);
									cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v433, 80);
									v442 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
								v451 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v447.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v452 = bic_r(v323, v451);
								v454 = bsl_r(v452, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v455 = i71c1fba62c765e29(cx, fp.wrapping_add(37888), v323[0], v323[1], a0);
								v456 = v454;
								v457 = i4924520e126a8e27(cx, fp.wrapping_add(37888), v323[0], v323[1], v293, v456[0], v456[1], v455);
								v458 = sub_r(R([vdupq_n_u32(0); 2]), v456);
								v459 = i4924520e126a8e27(cx, fp.wrapping_add(37888), v323[0], v323[1], v293, v458[0], v458[1], v455);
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
										v481 = fla((fp as u64).wrapping_add(12800), 376);
										v482 = fla((fp as u64).wrapping_add(24832), 376);
										i907f945bd575aafa(cx, fp.wrapping_add(37888), v471[0], v471[1], a0, v424[0], v424[1]);
										v484 = fla((fp as u64).wrapping_add(55808), 376);
										cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(55808), &v471, 376);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24832), &v471, 376);
										v487 = ieefca363b774d414(cx, fp.wrapping_add(37888), v471[0], v471[1], v481[0], v481[1], v481[2], v481[3]);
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
															v510 = if90fe0b44732e9c0(cx, fp.wrapping_add(37888), v506[0], v506[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v491[0], v491[1]);
															v511 = ceq_r(v510, R([vdupq_n_u32(0); 2]));
															v512 = v511;
															v513 = bic_r(v506, v512);
															v514 = any(&v513);
															if v514 {
																v517 = i2b90e52eaaf5704d(cx, fp.wrapping_add(37888), v513[0], v513[1], a0, a1[0], a1[1], v44[0], v44[1], v491[0], v491[1], (-1i64 as i32));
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
																v529 = icd045a99a361eff6(cx, fp.wrapping_add(37888), v526[0], v526[1], a0, a1[0], a1[1], v491[0], v491[1], v458[0], v458[1], a3, a4[0], a4[1], v493[0], v493[1]);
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
															v543 = ieefca363b774d414(cx, fp.wrapping_add(37888), v536[0], v536[1], v481[0], v481[1], v481[2], v481[3]);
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
									v546 = i8de33ad058794304(cx, fp.wrapping_add(37888), v478[0], v478[1], a0);
									v547 = v457;
									v548 = and_r(v478, v547);
									v549 = bic_r(v478, v547);
									v550 = any(&v548);
									if v550 {
										v553 = bic_r(v548, v461);
										v554 = any(&v553);
										if v554 {
											v560 = fla((fp as u64).wrapping_add(43776), 80);
											i4ef657b8f2763438(cx, fp.wrapping_add(47104), v553[0], v553[1], a0, v430[0], v430[1]);
											v562 = fla((fp as u64).wrapping_add(55808), 80);
											cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v553, 80);
											v565 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
														{ let b = bits(&v584); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v595 = i58bee4a162119c6a(cx, fp.wrapping_add(37888), v584[0], v584[1], a0, v430[0], v430[1], v570[0], v570[1]);
													v596 = ceq_r(v595, R([vdupq_n_u32(0); 2]));
													v597 = v596;
													v598 = bic_r(v584, v597);
													v599 = any(&v598);
													if v599 {
														v601 = if90fe0b44732e9c0(cx, fp.wrapping_add(37888), v598[0], v598[1], a0, a1[0], a1[1], v44[0], v44[1], v430[0], v430[1], v570[0], v570[1]);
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
														v611 = i2b90e52eaaf5704d(cx, fp.wrapping_add(37888), v608[0], v608[1], a0, a1[0], a1[1], v44[0], v44[1], v570[0], v570[1], (1i64 as i32));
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
														v623 = icd045a99a361eff6(cx, fp.wrapping_add(37888), v620[0], v620[1], a0, a1[0], a1[1], v570[0], v570[1], v456[0], v456[1], a3, a4[0], a4[1], v572[0], v572[1]);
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
															i4ef657b8f2763438(cx, fp.wrapping_add(37888), v665[0], v665[1], a0, v653[0], v653[1]);
															v671 = fla((fp as u64).wrapping_add(46592), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46592), &v665, 80);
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
																		i4ef657b8f2763438(cx, fp.wrapping_add(37888), v702[0], v702[1], a0, v689[0], v689[1]);
																		v709 = fla((fp as u64).wrapping_add(46592), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46592), &v702, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v702, 80);
																		v713 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v714 = bsl_r(v702, v713, v690);
																		v715 = ibd74880c34c9257c(cx, fp.wrapping_add(37888), v702[0], v702[1], v706[0], v706[1], v706[2], v706[3]);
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
																								{ let b = bits(&v733); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v744 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v719 as u32); i7ac1c8d20cda10d0(cx, fp.wrapping_add(37888), v733[0], v733[1], c0[0], c0[1], c0[2], c0[3], v706[0], v706[1], v706[2], v706[3], c1[0], c1[1]) };
																							v745 = ceq_r(v744, splat(4294967295u32 as u32));
																							v747 = orr_r(v745, cge_r(v744, v446));
																							v748 = v747;
																							v749 = bic_r(v733, v748);
																							v750 = any(&v749);
																							if v750 {
																								v752 = i58bee4a162119c6a(cx, fp.wrapping_add(37888), v749[0], v749[1], a0, v714[0], v714[1], v744[0], v744[1]);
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
																								v762 = if90fe0b44732e9c0(cx, fp.wrapping_add(37888), v759[0], v759[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v744[0], v744[1]);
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
																								v772 = i2b90e52eaaf5704d(cx, fp.wrapping_add(37888), v769[0], v769[1], a0, a1[0], a1[1], v44[0], v44[1], v744[0], v744[1], (-1i64 as i32));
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
																								v784 = icd045a99a361eff6(cx, fp.wrapping_add(37888), v781[0], v781[1], a0, a1[0], a1[1], v744[0], v744[1], v458[0], v458[1], a3, a4[0], a4[1], v721[0], v721[1]);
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
																			{ let b = bits(&v818); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v829 = if2903807c52f0425(cx, fp.wrapping_add(37888), v818[0], v818[1], a0, v424[0], v424[1], v804);
																		v830 = ceq_r(v829, R([vdupq_n_u32(0); 2]));
																		v831 = v830;
																		v832 = bic_r(v818, v831);
																		v833 = any(&v832);
																		if v833 {
																			v835 = if2903807c52f0425(cx, fp.wrapping_add(37888), v832[0], v832[1], a0, v430[0], v430[1], v804);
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
																			v844 = i7b124ac9fd312489(cx, fp.wrapping_add(37888), v841[0], v841[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v804);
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
																			v854 = i2d1b37fd1ff4e375(cx, fp.wrapping_add(37888), v851[0], v851[1], a0, a1[0], a1[1], v44[0], v44[1], v804, (-1i64 as i32));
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
																			v866 = { let c0: R<2> = splat(v804 as u32); icd045a99a361eff6(cx, fp.wrapping_add(37888), v863[0], v863[1], a0, a1[0], a1[1], c0[0], c0[1], v458[0], v458[1], a3, a4[0], a4[1], v806[0], v806[1]) };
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

/// `po_range`, called.
pub(super) unsafe extern "C" fn ibc3e4c7e5e863547(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v5: R<2>;
	let mut v317: R<4>;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: R<4>;
	let mut v13: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v321: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v322: u64;
	let mut v59: R<4>;
	let mut v323: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v160: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v314: u32;
	let mut v171: R<4>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v245: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v253: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v288: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v296: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	'b3: {
		v5 = k;
		v317 = fla((fp as u64).wrapping_add(0), 4);
		v318 = (fp as u64).wrapping_add(0);
		v319 = a4.wrapping_sub(v318);
		v320 = add64(v317, splat64(v319 as u64));
		v13 = 0u32;
		v23 = lda_u64(a1, v5);
		v24 = add64(a1, splat64(72u64 as u64));
		v25 = lda_u64(a1, v5);
		v26 = i769440e3db6c9d76(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v25[0], v25[1], v25[2], v25[3], v24[0], v24[1], v24[2], v24[3], a2[0], a2[1]);
		v27 = i2d38cd7310394343(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v24[2], v24[3], v26[0], v26[1]);
		v28 = v27;
		v29 = and_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i167772109116c9b8(cx, fp.wrapping_add(15360), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
			v34 = bsl_r(v29, ceq_r(v32, splat(1u32 as u32)), v27);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v27;
			break 'b3;
		}
	}
	'b6: {
		v38 = i25f681bf7873cfa7(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v40 = orr_r(ceq_r(v38, R([vdupq_n_u32(0); 2])), v37);
		v41 = v40;
		v42 = bic_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			v45 = fla((fp as u64).wrapping_add(11776), 4);
			v321 = (fp as u64).wrapping_add(11776);
			v46 = ic50d46c95d495d38(cx, fp.wrapping_add(15360), v42[0], v42[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v321);
			v47 = R(core::array::from_fn(|r| vpopcntq_u32(v46.0[r])));
			v49 = bsl_r(v42, cgt_r(v47, splat(2u32 as u32)), v40);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v40;
			break 'b6;
		}
	}
	'b11: {
		v53 = v52;
		v54 = and_r(v5, v53);
		v55 = bic_r(v5, v54);
		v56 = any(&v55);
		if v56 {
			'b12: {
				v58 = fla((fp as u64).wrapping_add(12032), 4);
				v322 = (fp as u64).wrapping_add(12032);
				v59 = fla((fp as u64).wrapping_add(12288), 4);
				v323 = (fp as u64).wrapping_add(12288);
				v60 = i4521cd13d496d4da(cx, fp.wrapping_add(15360), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v322, v323);
				v61 = ceq_r(v60, splat(4294967295u32 as u32));
				v62 = v61;
				v63 = bic_r(v55, v62);
				v64 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
				v65 = ceq_r(v64, splat(4294967295u32 as u32));
				v66 = v65;
				v67 = and_r(v63, v66);
				v68 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r))));
				v71 = orr_r(v61, and_r(v65, ceq_r(v68, splat(4294967295u32 as u32))));
				v72 = v71;
				v73 = bic_r(v55, v72);
				v74 = any(&v73);
				if v74 {
					v79 = i89a07eecae700fd3(cx, fp.wrapping_add(15360), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
					v80 = bsl_r(v73, v79, v71);
					v83 = v80;
					break 'b12;
				} else {
					v83 = v71;
					break 'b12;
				}
			}
			v84 = v83;
			v85 = and_r(v55, v84);
			v86 = orr_r(v54, v85);
			v87 = bic_r(v55, v86);
			v88 = any(&v87);
			if v88 {
				(v92, v93, v94, v95) = (v87, 0u32, v86, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v96 = any(&v92);
						if v96 {
							v104 = lda_u32(add64(a1, splat64(52u64 as u64)), v92);
							v106 = clt_r(splat(v93 as u32), v104);
							v107 = and_r(v92, v106);
							v108 = any(&v107);
							if v108 {
								'b23: {
									v111 = (v93 as u64);
									v114 = ne64(and_r(shr64(a3, (v111 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v115 = v114;
									v116 = bic_r(v107, v115);
									v117 = any(&v116);
									if v117 {
										v120 = { let c0: R<2> = splat(v93 as u32); i23e36008ce4870f5(cx, fp.wrapping_add(15360), v116[0], v116[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
										v121 = lda_u64(a1, v116);
										v123 = lda_u32(add64(v121, splat64(424u64 as u64)), v116);
										v126 = bsl_r(v116, ne64(v120, cat_w(v123, R([vdupq_n_u32(0); 2]))), v114);
										v129 = v126;
										break 'b23;
									} else {
										v129 = v114;
										break 'b23;
									}
								}
								'b26: {
									v130 = v129;
									v131 = bic_r(v107, v130);
									v132 = any(&v131);
									if v132 {
										v134 = { let c0: R<2> = splat(v93 as u32); i38d16ee69be685c7(cx, fp.wrapping_add(15360), v131[0], v131[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
										v136 = bsl_r(v131, cne_r(v134, splat(2u32 as u32)), v129);
										v139 = v136;
										break 'b26;
									} else {
										v139 = v129;
										break 'b26;
									}
								}
								'b31: {
									v140 = v139;
									v141 = and_r(v107, v140);
									v142 = bic_r(v107, v141);
									v143 = bic_r(v142, v94);
									v144 = any(&v143);
									if v144 {
										'b33: {
											v146 = { let c0: R<2> = splat(v93 as u32); ief4accfcb1931803(cx, fp.wrapping_add(15360), v143[0], v143[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
											if v144 {
												(v154, v155) = (splat(if false { u32::MAX } else { 0 }), 2u32);
												'l32: loop {
													'b42: {
														v156 = v154;
														v157 = bic_r(v143, v156);
														v158 = any(&v157);
														if v158 {
															'b45: {
																v171 = lda_u64(a1, v157);
																v175 = (320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v155))) as u64);
																v177 = lda_u32(add64(v171, splat64(v175 as u64)), v157);
																v179 = ne64(cat_w(v177, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																v180 = v179;
																v181 = and_r(v157, v180);
																v182 = any(&v181);
																if v182 {
																	v187 = lda_u64(a1, v181);
																	v189 = lda_u32(add64(v187, splat64(v175 as u64)), v181);
																	v192 = bsl_r(v181, eq64(cat_w(v189, R([vdupq_n_u32(0); 2])), v146), v179);
																	v195 = v192;
																	break 'b45;
																} else {
																	v195 = v179;
																	break 'b45;
																}
															}
															v196 = bsl_r(v157, v195, v154);
															v185 = v196;
															break 'b42;
														} else {
															v185 = v154;
															break 'b42;
														}
													}
													if v144 {
														v198 = v155.wrapping_add(1u32);
														if v144 {
															if ((v198 < 6u32)) {
																(v154, v155) = (v185, v198);
																continue 'l32;
															} else {
																v160 = v185;
																break 'b33;
															}
														} else {
															v160 = v185;
															break 'b33;
														}
													} else {
														v160 = v185;
														break 'b33;
													}
												}
											} else {
												v160 = splat(if false { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v162 = ceq_r(v160, R([vdupq_n_u32(0); 2]));
										v163 = and_r(v143, v162);
										v164 = orr_r(v141, v163);
										v165 = bic_r(v143, v164);
										v166 = bic_r(v165, v94);
										v167 = any(&v166);
										if v167 {
											'b50: {
												v206 = fla((fp as u64).wrapping_add(13568), 8);
												v207 = lda_u64(a1, v166);
												v208 = lda_u64(a1, v166);
												v209 = { let c0: R<2> = splat(v93 as u32); i769440e3db6c9d76(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v208[0], v208[1], v208[2], v208[3], v24[0], v24[1], v24[2], v24[3], c0[0], c0[1]) };
												v210 = { let c0: R<2> = splat(0u32 as u32); id97df4763cc588d4(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v207[0], v207[1], v207[2], v207[3], v24[0], v24[1], v24[2], v24[3], v209[0], v209[1], c0[0], c0[1], v206[0], v206[1], v206[2], v206[3]) };
												v211 = fla((fp as u64).wrapping_add(13824), 8);
												v212 = lda_u64(a1, v166);
												v213 = lda_u64(a1, v166);
												v214 = { let c0: R<2> = splat(v93 as u32); i769440e3db6c9d76(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v213[0], v213[1], v213[2], v213[3], v24[0], v24[1], v24[2], v24[3], c0[0], c0[1]) };
												v215 = { let c0: R<2> = splat(1u32 as u32); id97df4763cc588d4(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v212[0], v212[1], v212[2], v212[3], v24[0], v24[1], v24[2], v24[3], v214[0], v214[1], c0[0], c0[1], v211[0], v211[1], v211[2], v211[3]) };
												v216 = ceq_r(v210, splat(1u32 as u32));
												v217 = v216;
												v218 = and_r(v166, v217);
												v219 = any(&v218);
												if v219 {
													'b55: {
														v222 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v223 = a3;
														v224 = ceq_r(v215, splat(4u32 as u32));
														v226 = orr_r(v224, ceq_r(v215, splat(5u32 as u32)));
														v227 = v226;
														v228 = bic_r(v218, v227);
														v229 = any(&v228);
														if v229 {
															'b60: {
																v238 = ceq_r(v215, splat(1u32 as u32));
																v239 = v238;
																v240 = and_r(v228, v239);
																v241 = any(&v240);
																if v241 {
																	v248 = ie95c152f9a0e9eed(cx, fp.wrapping_add(27648), v240[0], v240[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v222[0], v222[1], v222[2], v222[3], v223[0], v223[1], v223[2], v223[3]);
																	v249 = bsl_r(v240, v248, v238);
																	v252 = v249;
																	break 'b60;
																} else {
																	v252 = v238;
																	break 'b60;
																}
															}
															v253 = bsl_r(v228, v252, v226);
															v244 = v253;
															break 'b55;
														} else {
															v244 = v226;
															break 'b55;
														}
													}
													v245 = bsl_r(v218, v244, v216);
													v232 = v245;
													break 'b50;
												} else {
													v232 = v216;
													break 'b50;
												}
											}
											'b61: {
												v233 = v232;
												v234 = and_r(v166, v233);
												v235 = bic_r(v166, v233);
												v236 = any(&v234);
												if v236 {
													v255 = ld64n((fp as u64).wrapping_add(13568) as u64);
													v256 = i0406b8d93ff77e0a(cx, fp.wrapping_add(15360), v234[0], v234[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v255[0], v255[1], v255[2], v255[3], a3[0], a3[1], a3[2], a3[3]);
													v259 = v256;
													break 'b61;
												} else {
													v259 = splat(v13 as u32);
													break 'b61;
												}
											}
											'b66: {
												v260 = bsl_r(v235, splat(4294967295u32 as u32), v259);
												v261 = ceq_r(v260, splat(4294967295u32 as u32));
												v263 = and_r(v261, ceq_r(v215, splat(1u32 as u32)));
												v264 = v263;
												v265 = and_r(v166, v264);
												v266 = any(&v265);
												if v266 {
													'b69: {
														v268 = ld64n((fp as u64).wrapping_add(13568) as u64);
														v269 = a3;
														v270 = ceq_r(v210, splat(4u32 as u32));
														v272 = orr_r(v270, ceq_r(v210, splat(5u32 as u32)));
														v273 = v272;
														v274 = bic_r(v265, v273);
														v275 = any(&v274);
														if v275 {
															'b72: {
																v283 = and_r(v274, v217);
																v284 = any(&v283);
																if v284 {
																	v291 = ie95c152f9a0e9eed(cx, fp.wrapping_add(27648), v283[0], v283[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v268[0], v268[1], v268[2], v268[3], v269[0], v269[1], v269[2], v269[3]);
																	v292 = bsl_r(v283, v291, v216);
																	v295 = v292;
																	break 'b72;
																} else {
																	v295 = v216;
																	break 'b72;
																}
															}
															v296 = bsl_r(v274, v295, v272);
															v287 = v296;
															break 'b69;
														} else {
															v287 = v272;
															break 'b69;
														}
													}
													v288 = bsl_r(v265, v287, v263);
													v278 = v288;
													break 'b66;
												} else {
													v278 = v263;
													break 'b66;
												}
											}
											'b73: {
												v279 = v278;
												v280 = and_r(v166, v279);
												v281 = any(&v280);
												if v281 {
													v298 = ld64n((fp as u64).wrapping_add(13824) as u64);
													v299 = i0406b8d93ff77e0a(cx, fp.wrapping_add(15360), v280[0], v280[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v298[0], v298[1], v298[2], v298[3], a3[0], a3[1], a3[2], a3[3]);
													v300 = bsl_r(v280, v299, v260);
													v303 = v300;
													break 'b73;
												} else {
													v303 = v260;
													break 'b73;
												}
											}
											v305 = cne_r(v303, splat(4294967295u32 as u32));
											v306 = and_r(v166, v305);
											v307 = any(&v306);
											if v307 {
												{ let v = v303; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v319 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v306, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v319 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v310 = bsl_r(v306, splat(v93 as u32), v95);
												v311 = orr_r(v94, v306);
												(v149, v150) = (v311, v310);
												break 'b31;
											} else {
												(v149, v150) = (v94, v95);
												break 'b31;
											}
										} else {
											(v149, v150) = (v94, v95);
											break 'b31;
										}
									} else {
										(v149, v150) = (v94, v95);
										break 'b31;
									}
								}
								v151 = bic_r(v107, v149);
								v152 = any(&v151);
								if v152 {
									v314 = v93.wrapping_add(1u32);
									(v92, v93, v94, v95) = (v151, v314, v149, v150);
									continue 'l15;
								} else {
									(v98, v99) = (v149, v150);
									break 'b20;
								}
							} else {
								(v98, v99) = (v94, v95);
								break 'b20;
							}
						} else {
							(v98, v99) = (v94, v95);
							break 'b20;
						}
					}
					v100 = bic_r(v87, v98);
					v101 = bsl_r(v100, splat(4294967295u32 as u32), v99);
					v77 = v101;
					break 'b11;
				}
			} else {
				v77 = splat(4294967295u32 as u32);
				break 'b11;
			}
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v77;
}

/// `own_get`, called.
pub(super) unsafe extern "C" fn ibc610c5c9cd5594b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = icb2f7f3f256fd1b8(cx, fp.wrapping_add(9216), v0[0], v0[1], v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i601c36caffca47c0(cx, fp.wrapping_add(10752), v0[0], v0[1], v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn ibcea1299afd1ef98(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					i4ef657b8f2763438(cx, fp.wrapping_add(12288), v25[0], v25[1], a0, v12[0], v12[1]);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe extern "C" fn ibd0762565fb9fdb1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = i865e546b5a8a383b(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn ibd4e58418c5f0762(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i84559fb585028ada(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `fx_wants`, called.
pub(super) unsafe extern "C" fn ibd6de69e69861f10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v11 = add64(a0, splat64(40u64 as u64));
		v12 = lda_u32(v11, v1);
		v14 = ceq_r(v12, splat(0u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u32(v11, v16);
			v21 = ceq_r(v19, splat(1u32 as u32));
			v22 = and_r(v16, v21);
			v23 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
			v24 = v23;
			v25 = bic_r(v22, v24);
			v26 = add64(a0, splat64(44u64 as u64));
			v27 = lda_u32(v26, v25);
			v29 = orr_r(v23, cne_r(v27, splat(1u32 as u32)));
			v32 = bsl_r(v22, orr_r(v29, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
			v33 = orr_r(v15, v22);
			v34 = bic_r(v16, v33);
			v35 = a2;
			v36 = and_r(v34, v35);
			v37 = lda_u32(v26, v36);
			v39 = and_r(a2, ceq_r(v37, splat(2u32 as u32)));
			v42 = bsl_r(v34, and_r(v39, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v32);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v45;
}

/// `member_kills_n`, called.
pub(super) unsafe extern "C" fn ibd74880c34c9257c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v8 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v9 = v8;
		v10 = and_r(v1, v9);
		v11 = bic_r(v1, v9);
		v13 = lda_u32(add64(a0, splat64(48u64 as u64)), v10);
		v15 = lda_u32(add64(a0, splat64(44u64 as u64)), v10);
		v16 = sub_r(v13, v15);
		v17 = any(&v11);
		if v17 {
			v19 = add64(a0, splat64(16u64 as u64));
			v20 = lda_u64(v19, v11);
			v21 = i7979ce97031ebdec(cx, fp.wrapping_add(3072), v11[0], v11[1], v20[0], v20[1], v20[2], v20[3]);
			v22 = lda_u64(v19, v11);
			v24 = lda_u32_o(add64(v22, splat64(8u64 as u64)), v11);
			v26 = bsl_r(v11, sub_r(v21, v24), v16);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v16;
			break 'b3;
		}
	}
	return v29;
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn ibda7e703ce3d3956(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i16ad912886084b1f(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_rel`, called.
#[inline]
pub(super) unsafe extern "C" fn ibdc9af9485d5887b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<4>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i6793e8475227b975(cx, fp.wrapping_add(11776), v0[0], v0[1], a0, v5, v6, a2[0], a2[1]);
	v8 = { let c0: R<4> = splat64(a0 as u64); i3636626076903075(cx, fp.wrapping_add(11776), v0[0], v0[1], c0[0], c0[1], c0[2], c0[3], v5, v6, v7[0], v7[1]) };
	return v8;
}

/// `k0_atom`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibddf9cb1e022cd04(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v44: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((fp as u64).wrapping_add(2048), 4);
		v44 = (fp as u64).wrapping_add(2048);
		v14 = ifbab7100768c79f2(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a6[0], a6[1], v44, a7[0], a7[1], a7[2], a7[3]);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = sx64(a4);
				v26 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
				ie1ff5c02150dbd3e(cx, fp.wrapping_add(3072), v18[0], v18[1], a1[0], a1[1], a1[2], a1[3], 1u32, v22[0], v22[1], v22[2], v22[3], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v24[2], v24[3], v25[0], v25[1], v25[2], v25[3], a5[0], a5[1], a5[2], a5[3], v26[0], v26[1], v26[2], v26[3]);
				v28 = i643122b6a29879cf(cx, fp.wrapping_add(3072), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], a6[0], a6[1], 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i2a64a0e891df2c53(cx, fp.wrapping_add(3072), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v28[0], v28[1], a7[0], a7[1], a7[2], a7[3]);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `enc_for_reads`, called.
pub(super) unsafe extern "C" fn ibde38c30b1bccb6b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (fp as u64).wrapping_add(3072);
		v8 = (fp as u64).wrapping_add(11008);
		i5c994cf5b514492b(cx, fp.wrapping_add(25600), v1[0], v1[1], a0, 32u32);
		v10 = (fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = i34e18368437e55cc(cx, fp.wrapping_add(25600), v1[0], v1[1], v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (fp as u64).wrapping_add(19200);
				v21 = (fp as u64).wrapping_add(21248);
				iffb482ed915aecf0(cx, fp.wrapping_add(25600), v1[0], v1[1], v7, a1);
				v23 = (fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v31 = (fp as u64).wrapping_add(19200);
	if814e95385c55f29(cx, fp.wrapping_add(25600), v1[0], v1[1], v7);
	v33 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (fp as u64).wrapping_add(23552);
	core::ptr::copy((v31 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibdfec9902d14ba94(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn ibe2633ba4b0080d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i6da35f13e2c95b6a(cx, fp.wrapping_add(7168), v28[0], v28[1], a0, v17[0], v17[1]);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i53756064951ef786(cx, fp.wrapping_add(7168), v38[0], v38[1], v32[0], v32[1], v32[2], v32[3]);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn ibe2b79b0002558d1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idcdfa4b0b9a03472(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn ibe3255fc63faa3f9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i922e65d763c36986(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn ibe3a7931af99a0cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i9305318ad65b0a5d(cx, fp.wrapping_add(7680), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i13db5915d19ba1dd(cx, fp.wrapping_add(0), v4[0], v4[1], v14, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `ix_rank`, called.
pub(super) unsafe extern "C" fn ibe3ffc7382bdaa10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = ie9daf3615cace68c(cx, fp.wrapping_add(11264), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], v17[0], v17[1], a2[0], a2[1]);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

