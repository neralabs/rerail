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
pub(super) unsafe fn i794068161780ade1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v342: bool;
	let mut v398: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: bool;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v410: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: bool;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v357: u64;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v362: R<2>;
	let mut v413: R<2>;
	let mut v191: bool;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v374: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v435: R<4>;
	let mut v437: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v395: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v493: bool;
	let mut v544: u64;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v555: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v273: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v558: R<4>;
	let mut v560: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v556: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v572: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v590: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v541: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v652: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v667: R<4>;
	let mut v669: R<4>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v677: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v692: bool;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v801: R<2>;
	let mut v802: u32;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v635: R<2>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v806: bool;
	let mut v721: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v824: R<2>;
	let mut v739: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v878: u32;
	let mut v796: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = add_r(a2, splat(4u32 as u32));
		v41 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v38), 1);
		v42 = ib9c49b678a185de4(cx, fp.wrapping_add(37376), v3, v33, v41);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v49 = add_r(a2, splat(12u32 as u32));
				v51 = add64(splat64(v35 as u64), cat_w(v49, R([vdupq_n_u32(0); 2])));
				v52 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v46, v49), 1);
				v56 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v57 = and_r(v46, v56);
				v58 = any(&v57);
				if v58 {
					'b11: {
						v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v57, v49), 1);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = v37.wrapping_add(324u64);
						v67 = (((v66 as u64)) as *const u32).read_unaligned();
						v71 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v67 as u32), a1), splat(2u32 as u32))));
						v74 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v71), 1);
						v76 = i27e104078fded788(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = i3778900c04f4c6f8(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
						v80 = ceq_r(v76, splat(4294967295u32 as u32));
						v81 = and_r(v57, v80);
						v82 = any(&v81);
						if v82 {
							'b14: {
								v92 = cne_r(v78, splat(4294967295u32 as u32));
								v93 = and_r(v81, v92);
								v94 = bic_r(v81, v92);
								v95 = any(&v93);
								if v95 {
									v103 = i115ac3cf6360b9f0(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
									v106 = v103;
									break 'b14;
								} else {
									v106 = splat(v15 as u32);
									break 'b14;
								}
							}
							v108 = bsl_r(v81, bsl_r(v94, splat(0u32 as u32), v106), splat(0u32 as u32));
							v109 = orr_r(v45, v81);
							(v98, v99) = (v109, v108);
							break 'b11;
						} else {
							(v98, v99) = (v45, splat(0u32 as u32));
							break 'b11;
						}
					}
					v100 = bic_r(v57, v98);
					v101 = any(&v100);
					if v101 {
						v111 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v100, v49), 1);
						v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32))));
						v121 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v100, v118), 1);
						v122 = ceq_r(v121, splat(4294967295u32 as u32));
						v124 = and_r(v114, v122);
						v125 = and_r(v100, v124);
						v126 = bsl_r(v125, splat(0u32 as u32), v99);
						v127 = orr_r(v98, v125);
						v128 = bic_r(v100, v127);
						v129 = any(&v128);
						if v129 {
							'b31: {
								v132 = v114;
								v133 = and_r(v128, v132);
								v134 = bic_r(v128, v132);
								v135 = any(&v133);
								if v135 {
									v138 = v122;
									v139 = bic_r(v133, v138);
									v140 = any(&v139);
									if v140 {
										v154 = fla((fp as u64).wrapping_add(43264), 80);
										i7f2369e7e182d623(cx, fp.wrapping_add(46592), v139, a0, v121);
										v156 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v139, 80);
										v159 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v160 = bsl_r(v139, v159, splat(0u32 as u32));
										v143 = v160;
										break 'b31;
									} else {
										v143 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v143 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b42: {
								v144 = bsl_r(v134, splat(0u32 as u32), v143);
								v145 = i3778900c04f4c6f8(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v163 = (((v66 as u64)) as *const u32).read_unaligned();
									v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), a1), splat(2u32 as u32))));
									v170 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v167), 1);
									v173 = bsl_r(v151, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v149);
									v176 = v173;
									break 'b42;
								} else {
									v176 = v149;
									break 'b42;
								}
							}
							v177 = fla((fp as u64).wrapping_add(12544), 368);
							v178 = fla((fp as u64).wrapping_add(24320), 368);
							ic4322bc0ca42ac41(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76);
							v180 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v128, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(72192), &v128, 368);
							id2e2e50250340105(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v177, v42, v145);
							v184 = ica92409c4946d437(cx, fp.wrapping_add(37376), v128, v177);
							(v186, v187, v188, v189, v190) = (v128, v184, v127, splat(0u32 as u32), v126);
							'l47: loop {
								'b59: {
									v191 = any(&v186);
									if v191 {
										v200 = cne_r(v187, splat(4294967295u32 as u32));
										v201 = and_r(v186, v200);
										v202 = any(&v201);
										if v202 {
											'b74: {
												v205 = and_r(v201, v132);
												v206 = any(&v205);
												if v206 {
													'b80: {
														v209 = cge_r(v187, v144);
														v210 = v209;
														v211 = bic_r(v205, v210);
														v212 = any(&v211);
														if v212 {
															v222 = if13eb265ccfa4356(cx, fp.wrapping_add(37376), v211, a0, v121, v187);
															v224 = bsl_r(v211, ceq_r(v222, R([vdupq_n_u32(0); 2])), v209);
															v227 = v224;
															break 'b80;
														} else {
															v227 = v209;
															break 'b80;
														}
													}
													v228 = bsl_r(v205, v227, v114);
													v215 = v228;
													break 'b74;
												} else {
													v215 = v114;
													break 'b74;
												}
											}
											'b89: {
												v216 = v215;
												v217 = and_r(v201, v216);
												v218 = bic_r(v201, v217);
												v219 = bic_r(v218, v188);
												v220 = any(&v219);
												if v220 {
													v230 = ic435239ac1904196(cx, fp.wrapping_add(37376), v219, a0, a1, a2, v42, v76, v187);
													v232 = ceq_r(v230, R([vdupq_n_u32(0); 2]));
													v233 = and_r(v219, v232);
													v234 = orr_r(v217, v233);
													v235 = bic_r(v219, v234);
													v236 = bic_r(v235, v188);
													v237 = any(&v236);
													if v237 {
														'b104: {
															v246 = cne_r(v145, splat(4294967295u32 as u32));
															v247 = v246;
															v248 = and_r(v236, v247);
															v249 = any(&v248);
															if v249 {
																v252 = i48c3137366325347(cx, fp.wrapping_add(37376), v248, a0, v33, v77, v42, v145, v76, v187, v176);
																v254 = bsl_r(v248, ceq_r(v252, R([vdupq_n_u32(0); 2])), v246);
																v257 = v254;
																break 'b104;
															} else {
																v257 = v246;
																break 'b104;
															}
														}
														v258 = v257;
														v259 = and_r(v236, v258);
														v260 = orr_r(v234, v259);
														v261 = bic_r(v236, v260);
														v262 = bic_r(v261, v188);
														v263 = any(&v262);
														if v263 {
															v265 = i2381d96141d03433(cx, fp.wrapping_add(37376), v262, a0, a1, a2, v187, splat((1i64 as i32) as u32), a4, a5, v189);
															v266 = bsl_r(v262, v265, v189);
															if a3 {
																v269 = bsl_r(v262, v265, v190);
																v270 = orr_r(v188, v262);
																(v240, v241, v242) = (v270, v266, v269);
																break 'b89;
															} else {
																(v240, v241, v242) = (v188, v266, v190);
																break 'b89;
															}
														} else {
															(v240, v241, v242) = (v188, v189, v190);
															break 'b89;
														}
													} else {
														(v240, v241, v242) = (v188, v189, v190);
														break 'b89;
													}
												} else {
													(v240, v241, v242) = (v188, v189, v190);
													break 'b89;
												}
											}
											v243 = bic_r(v201, v240);
											v244 = any(&v243);
											if v244 {
												v273 = ica92409c4946d437(cx, fp.wrapping_add(37376), v243, v177);
												(v186, v187, v188, v189, v190) = (v243, v273, v240, v241, v242);
												continue 'l47;
											} else {
												(v193, v194, v195) = (v240, v241, v242);
												break 'b59;
											}
										} else {
											(v193, v194, v195) = (v188, v189, v190);
											break 'b59;
										}
									} else {
										(v193, v194, v195) = (v188, v189, v190);
										break 'b59;
									}
								}
								v196 = bic_r(v128, v193);
								v197 = any(&v196);
								if v197 {
									'b83: {
										v277 = cne_r(v145, splat(4294967295u32 as u32));
										v278 = and_r(v196, v277);
										v279 = bic_r(v196, v277);
										v280 = any(&v278);
										if v280 {
											v283 = i885e910831c4da40(cx, fp.wrapping_add(37376), v278, a0, a1, a2, v145, a3, a4, a5, v194);
											v286 = v283;
											break 'b83;
										} else {
											v286 = splat(v15 as u32);
											break 'b83;
										}
									}
									v288 = bsl_r(v196, bsl_r(v279, v194, v286), v195);
									v289 = orr_r(v193, v196);
									(v85, v86, v87) = (v289, v288, v194);
									break 'b8;
								} else {
									(v85, v86, v87) = (v193, v195, v194);
									break 'b8;
								}
							}
						} else {
							(v85, v86, v87) = (v127, v126, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v85, v86, v87) = (v98, v99, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v85, v86, v87) = (v45, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v88 = bic_r(v46, v85);
			v89 = any(&v88);
			if v89 {
				'b23: {
					v291 = a0.wrapping_add(200u64);
					v292 = if0755a05b8d2ce1e(cx, fp.wrapping_add(37376), v88, v33, v291, v42);
					v294 = cne_r(v292, splat(4294967295u32 as u32));
					v295 = and_r(v88, v294);
					v296 = any(&v295);
					if v296 {
						v299 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v299 as u64) as *mut u8, 56);
						v301 = (fp as u64).wrapping_add(37384);
						v302 = (((v301 as u64)) as *const u64).read_unaligned();
						v304 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v292));
						v307 = ldg_u32_o((0u64.wrapping_add((v302 as u64))) as *const u8, ix_on(v295, v304), 1);
						v308 = ia2a2cc97e7eb1a01(cx, fp.wrapping_add(37376), v295, v291, v292);
						v310 = cge_r(v307, v308);
						v311 = and_r(v295, v310);
						v312 = bsl_r(v311, splat(0u32 as u32), v86);
						v313 = orr_r(v85, v311);
						v314 = bic_r(v295, v313);
						v315 = any(&v314);
						if v315 {
							v324 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v291 as u64) as *const u8, (v324 as u64) as *mut u8, 56);
							v326 = (((v324 as u64)) as *const u64).read_unaligned();
							v327 = (fp as u64).wrapping_add(43040);
							v328 = (((v327 as u64)) as *const u32).read_unaligned();
							v329 = add_r(splat(v328 as u32), v292);
							v333 = ldg_u32_o((0u64.wrapping_add((v326 as u64))) as *const u8, ix_on(v314, v329), 4);
							v334 = i874e2f824ac30ba5(cx, fp.wrapping_add(45568), v314, a0, v333);
							(v337, v338, v339, v340, v341) = (v314, v307, v313, v87, v312);
							'l26: loop {
								'b40: {
									v342 = any(&v337);
									if v342 {
										v352 = clt_r(v338, v308);
										v353 = and_r(v337, v352);
										v354 = any(&v353);
										if v354 {
											'b48: {
												v357 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v353, a0);
												if ((v357 != 0u64)) {
													{ let b = bits(&v353); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v357.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v365 = i53f21d7411e2d986(cx, fp.wrapping_add(37376), v353, splat64(a0 as u64), a1, a2, v334, v338);
												v367 = ceq_r(v365, R([vdupq_n_u32(0); 2]));
												v368 = and_r(v353, v367);
												v369 = bic_r(v353, v368);
												v370 = bic_r(v369, v339);
												v371 = any(&v370);
												if v371 {
													v374 = lda_u64(add64(v334, splat64(600u64 as u64)), v370);
													v380 = lda_u32(add64(v334, add64(v374, cat_w(mul_r(splat(4u32 as u32), v338), R([vdupq_n_u32(0); 2])))), v370);
													v381 = i2381d96141d03433(cx, fp.wrapping_add(37376), v370, a0, a1, a2, v338, v380, a4, a5, v340);
													v382 = bsl_r(v370, v381, v340);
													if a3 {
														v391 = bsl_r(v370, v381, v341);
														v392 = orr_r(v339, v370);
														(v385, v386, v387) = (v392, v382, v391);
														break 'b62;
													} else {
														(v385, v386, v387) = (v339, v382, v341);
														break 'b62;
													}
												} else {
													(v385, v386, v387) = (v339, v340, v341);
													break 'b62;
												}
											}
											v388 = bic_r(v353, v385);
											v389 = any(&v388);
											if v389 {
												v395 = add_r(v338, splat(1u32 as u32));
												(v337, v338, v339, v340, v341) = (v388, v395, v385, v386, v387);
												continue 'l26;
											} else {
												(v344, v345, v346) = (v385, v386, v387);
												break 'b40;
											}
										} else {
											(v344, v345, v346) = (v339, v340, v341);
											break 'b40;
										}
									} else {
										(v344, v345, v346) = (v339, v340, v341);
										break 'b40;
									}
								}
								v347 = bic_r(v314, v344);
								v348 = bsl_r(v347, v345, v346);
								v349 = orr_r(v344, v347);
								(v318, v319, v320) = (v349, v348, v345);
								break 'b23;
							}
						} else {
							(v318, v319, v320) = (v313, v312, v87);
							break 'b23;
						}
					} else {
						(v318, v319, v320) = (v85, v86, v87);
						break 'b23;
					}
				}
				v321 = bic_r(v88, v318);
				v322 = any(&v321);
				if v322 {
					'b41: {
						v398 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v398 as u64) as *mut u8, 56);
						v400 = (fp as u64).wrapping_add(37416);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = (v401 <= 1u32);
						if v402 {
							v410 = v402;
							break 'b41;
						} else {
							v406 = (fp as u64).wrapping_add(37420);
							v407 = (((v406 as u64)) as *const u32).read_unaligned();
							v408 = (v407 == 2u32);
							v410 = v408;
							break 'b41;
						}
					}
					if ((!v410)) {
						v413 = bsl_r(v321, splat(0u32 as u32), v319);
						v61 = v413;
						break 'b5;
					} else {
						if v322 {
							'b63: {
								v416 = mul_r(splat(8u32 as u32), v42);
								v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
								v422 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v419), 1);
								v425 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
								v428 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v425), 1);
								v429 = ceq_r(v422, splat(4294967295u32 as u32));
								v430 = v429;
								v431 = bic_r(v321, v430);
								v432 = any(&v431);
								if v432 {
									v435 = fla((fp as u64).wrapping_add(43264), 80);
									i7f2369e7e182d623(cx, fp.wrapping_add(46592), v431, a0, v422);
									v437 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v431, 80);
									v440 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v441 = bsl_r(v431, v440, splat(0u32 as u32));
									v444 = v441;
									break 'b63;
								} else {
									v444 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v445 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v321, v49), 1);
								v449 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v450 = bic_r(v321, v449);
								v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v453 = iad0407cd213d8566(cx, fp.wrapping_add(37376), v321, a0, a1);
								v454 = v452;
								v455 = ie926b55f59809d7e(cx, fp.wrapping_add(37376), v321, v291, v454, v453);
								v456 = sub_r(R([vdupq_n_u32(0); 2]), v454);
								v457 = ie926b55f59809d7e(cx, fp.wrapping_add(37376), v321, v291, v456, v453);
								v459 = ceq_r(v428, splat(4294967295u32 as u32));
								v460 = and_r(v321, v459);
								v461 = any(&v460);
								if v461 {
									v465 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 2])));
									v466 = and_r(v460, v465);
									v467 = bsl_r(v466, splat(0u32 as u32), v319);
									v468 = orr_r(v318, v466);
									v469 = bic_r(v460, v468);
									v470 = any(&v469);
									if v470 {
										v479 = fla((fp as u64).wrapping_add(12800), 368);
										v480 = fla((fp as u64).wrapping_add(24576), 368);
										ic7fee0b885b36bd7(cx, fp.wrapping_add(37376), v469, a0, v422);
										v482 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v469, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(55296), &v469, 368);
										v485 = ica92409c4946d437(cx, fp.wrapping_add(37376), v469, v479);
										(v488, v489, v490, v491, v492) = (v469, v485, v468, v320, v467);
										'l84: loop {
											'b100: {
												v493 = any(&v488);
												if v493 {
													v503 = cne_r(v489, splat(4294967295u32 as u32));
													v504 = and_r(v488, v503);
													v505 = any(&v504);
													if v505 {
														'b110: {
															v508 = ic435239ac1904196(cx, fp.wrapping_add(37376), v504, a0, a1, a2, v42, v422, v489);
															v509 = ceq_r(v508, R([vdupq_n_u32(0); 2]));
															v510 = v509;
															v511 = bic_r(v504, v510);
															v512 = any(&v511);
															if v512 {
																v515 = i4adceb5f019d62cb(cx, fp.wrapping_add(37376), v511, a0, a1, a2, v42, v489, (-1i64 as i32));
																v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 2])), v509);
																v520 = v517;
																break 'b110;
															} else {
																v520 = v509;
																break 'b110;
															}
														}
														'b122: {
															v521 = v520;
															v522 = and_r(v504, v521);
															v523 = bic_r(v504, v522);
															v524 = bic_r(v523, v490);
															v525 = any(&v524);
															if v525 {
																v527 = i2381d96141d03433(cx, fp.wrapping_add(37376), v524, a0, a1, a2, v489, v456, a4, a5, v491);
																v528 = bsl_r(v524, v527, v491);
																if a3 {
																	v537 = bsl_r(v524, v527, v492);
																	v538 = orr_r(v490, v524);
																	(v531, v532, v533) = (v538, v528, v537);
																	break 'b122;
																} else {
																	(v531, v532, v533) = (v490, v528, v492);
																	break 'b122;
																}
															} else {
																(v531, v532, v533) = (v490, v491, v492);
																break 'b122;
															}
														}
														v534 = bic_r(v504, v531);
														v535 = any(&v534);
														if v535 {
															v541 = ica92409c4946d437(cx, fp.wrapping_add(37376), v534, v479);
															(v488, v489, v490, v491, v492) = (v534, v541, v531, v532, v533);
															continue 'l84;
														} else {
															(v495, v496, v497) = (v531, v532, v533);
															break 'b100;
														}
													} else {
														(v495, v496, v497) = (v490, v491, v492);
														break 'b100;
													}
												} else {
													(v495, v496, v497) = (v490, v491, v492);
													break 'b100;
												}
											}
											v498 = bic_r(v469, v495);
											v499 = bsl_r(v498, v496, v497);
											v500 = orr_r(v495, v498);
											(v473, v474, v475) = (v500, v496, v499);
											break 'b79;
										}
									} else {
										(v473, v474, v475) = (v468, v320, v467);
										break 'b79;
									}
								} else {
									(v473, v474, v475) = (v318, v320, v319);
									break 'b79;
								}
							}
							v476 = bic_r(v321, v473);
							v477 = any(&v476);
							if v477 {
								'b103: {
									v544 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v476, a0);
									v545 = v455;
									v546 = and_r(v476, v545);
									v547 = bic_r(v476, v545);
									v548 = any(&v546);
									if v548 {
										v551 = bic_r(v546, v459);
										v552 = any(&v551);
										if v552 {
											v558 = fla((fp as u64).wrapping_add(43264), 80);
											i7f2369e7e182d623(cx, fp.wrapping_add(46592), v551, a0, v428);
											v560 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v551, 80);
											v563 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v564 = bsl_r(v551, v563, splat(0u32 as u32));
											v555 = v564;
											break 'b103;
										} else {
											v555 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v555 = splat(v15 as u32);
										break 'b103;
									}
								}
								v556 = bsl_r(v547, v444, v555);
								(v567, v568, v569, v570, v571) = (v476, v444, v473, v474, v475);
								'l107: loop {
									'b119: {
										v572 = any(&v567);
										if v572 {
											v581 = clt_r(v568, v556);
											v582 = and_r(v567, v581);
											v583 = any(&v582);
											if v583 {
												'b129: {
													if ((v544 != 0u64)) {
														{ let b = bits(&v582); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v593 = if13eb265ccfa4356(cx, fp.wrapping_add(37376), v582, a0, v428, v568);
													v594 = ceq_r(v593, R([vdupq_n_u32(0); 2]));
													v595 = v594;
													v596 = bic_r(v582, v595);
													v597 = any(&v596);
													if v597 {
														v599 = ic435239ac1904196(cx, fp.wrapping_add(37376), v596, a0, a1, a2, v42, v428, v568);
														v601 = bsl_r(v596, ceq_r(v599, R([vdupq_n_u32(0); 2])), v594);
														v604 = v601;
														break 'b135;
													} else {
														v604 = v594;
														break 'b135;
													}
												}
												'b143: {
													v605 = v604;
													v606 = bic_r(v582, v605);
													v607 = any(&v606);
													if v607 {
														v609 = i4adceb5f019d62cb(cx, fp.wrapping_add(37376), v606, a0, a1, a2, v42, v568, (1i64 as i32));
														v611 = bsl_r(v606, ceq_r(v609, R([vdupq_n_u32(0); 2])), v604);
														v614 = v611;
														break 'b143;
													} else {
														v614 = v604;
														break 'b143;
													}
												}
												'b152: {
													v615 = v614;
													v616 = and_r(v582, v615);
													v617 = bic_r(v582, v616);
													v618 = bic_r(v617, v569);
													v619 = any(&v618);
													if v619 {
														v621 = i2381d96141d03433(cx, fp.wrapping_add(37376), v618, a0, a1, a2, v568, v454, a4, a5, v570);
														v622 = bsl_r(v618, v621, v570);
														if a3 {
															v631 = bsl_r(v618, v621, v571);
															v632 = orr_r(v569, v618);
															(v625, v626, v627) = (v632, v622, v631);
															break 'b152;
														} else {
															(v625, v626, v627) = (v569, v622, v571);
															break 'b152;
														}
													} else {
														(v625, v626, v627) = (v569, v570, v571);
														break 'b152;
													}
												}
												v628 = bic_r(v582, v625);
												v629 = any(&v628);
												if v629 {
													v635 = add_r(v568, splat(1u32 as u32));
													(v567, v568, v569, v570, v571) = (v628, v635, v625, v626, v627);
													continue 'l107;
												} else {
													(v574, v575, v576) = (v625, v626, v627);
													break 'b119;
												}
											} else {
												(v574, v575, v576) = (v569, v570, v571);
												break 'b119;
											}
										} else {
											(v574, v575, v576) = (v569, v570, v571);
											break 'b119;
										}
									}
									v577 = bic_r(v476, v574);
									v578 = any(&v577);
									if v578 {
										v640 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 2])));
										v641 = and_r(v577, v640);
										v642 = bsl_r(v641, v575, v576);
										v643 = orr_r(v574, v641);
										v644 = bic_r(v577, v643);
										v645 = any(&v644);
										if v645 {
											(v650, v651) = (v644, v428);
											'l134: loop {
												'b142: {
													v652 = any(&v650);
													if v652 {
														v659 = cne_r(v651, splat(4294967295u32 as u32));
														v662 = and_r(v659, cne_r(v651, v422));
														v663 = and_r(v650, v662);
														v664 = any(&v663);
														if v664 {
															v667 = fla((fp as u64).wrapping_add(13312), 80);
															i7f2369e7e182d623(cx, fp.wrapping_add(37376), v663, a0, v651);
															v669 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v663, 80);
															v672 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v673 = bsl_r(v663, v672, v651);
															v674 = bic_r(v663, v643);
															(v650, v651) = (v674, v673);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v655 = ceq_r(v651, v422);
													v656 = and_r(v644, v655);
													v657 = any(&v656);
													if v657 {
														v677 = bsl_r(v656, v428, v651);
														(v686, v687, v688, v689, v690, v691) = (v656, v677, splat(v15 as u32), v643, v575, v642);
														'l148: loop {
															'b161: {
																v692 = any(&v686);
																if v692 {
																	v699 = cne_r(v687, v422);
																	v700 = and_r(v686, v699);
																	v701 = any(&v700);
																	if v701 {
																		v704 = fla((fp as u64).wrapping_add(13312), 80);
																		v705 = fla((fp as u64).wrapping_add(15872), 80);
																		i7f2369e7e182d623(cx, fp.wrapping_add(37376), v700, a0, v687);
																		v707 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v700, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v700, 80);
																		v711 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v712 = bsl_r(v700, v711, v688);
																		v713 = i19b045b2055f7c62(cx, fp.wrapping_add(37376), v700, v704);
																		(v716, v717, v718, v719, v720) = (v700, 0u32, v689, v690, v691);
																		'l163: loop {
																			'b173: {
																				v721 = any(&v716);
																				if v721 {
																					v730 = clt_r(splat(v717 as u32), v713);
																					v731 = and_r(v716, v730);
																					v732 = any(&v731);
																					if v732 {
																						'b179: {
																							if ((v544 != 0u64)) {
																								{ let b = bits(&v731); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v742 = i4a61d9d2b4f44463(cx, fp.wrapping_add(37376), v731, splat64(a0 as u64), v704, splat(v717 as u32));
																							v743 = ceq_r(v742, splat(4294967295u32 as u32));
																							v745 = orr_r(v743, cge_r(v742, v444));
																							v746 = v745;
																							v747 = bic_r(v731, v746);
																							v748 = any(&v747);
																							if v748 {
																								v750 = if13eb265ccfa4356(cx, fp.wrapping_add(37376), v747, a0, v712, v742);
																								v752 = bsl_r(v747, ceq_r(v750, R([vdupq_n_u32(0); 2])), v745);
																								v755 = v752;
																								break 'b185;
																							} else {
																								v755 = v745;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v756 = v755;
																							v757 = bic_r(v731, v756);
																							v758 = any(&v757);
																							if v758 {
																								v760 = ic435239ac1904196(cx, fp.wrapping_add(37376), v757, a0, a1, a2, v42, v422, v742);
																								v762 = bsl_r(v757, ceq_r(v760, R([vdupq_n_u32(0); 2])), v755);
																								v765 = v762;
																								break 'b191;
																							} else {
																								v765 = v755;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v766 = v765;
																							v767 = bic_r(v731, v766);
																							v768 = any(&v767);
																							if v768 {
																								v770 = i4adceb5f019d62cb(cx, fp.wrapping_add(37376), v767, a0, a1, a2, v42, v742, (-1i64 as i32));
																								v772 = bsl_r(v767, ceq_r(v770, R([vdupq_n_u32(0); 2])), v765);
																								v775 = v772;
																								break 'b197;
																							} else {
																								v775 = v765;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v776 = v775;
																							v777 = and_r(v731, v776);
																							v778 = bic_r(v731, v777);
																							v779 = bic_r(v778, v718);
																							v780 = any(&v779);
																							if v780 {
																								v782 = i2381d96141d03433(cx, fp.wrapping_add(37376), v779, a0, a1, a2, v742, v456, a4, a5, v719);
																								v783 = bsl_r(v779, v782, v719);
																								if a3 {
																									v792 = bsl_r(v779, v782, v720);
																									v793 = orr_r(v718, v779);
																									(v786, v787, v788) = (v793, v783, v792);
																									break 'b207;
																								} else {
																									(v786, v787, v788) = (v718, v783, v720);
																									break 'b207;
																								}
																							} else {
																								(v786, v787, v788) = (v718, v719, v720);
																								break 'b207;
																							}
																						}
																						v789 = bic_r(v731, v786);
																						v790 = any(&v789);
																						if v790 {
																							v796 = v717.wrapping_add(1u32);
																							(v716, v717, v718, v719, v720) = (v789, v796, v786, v787, v788);
																							continue 'l163;
																						} else {
																							(v723, v724, v725) = (v786, v787, v788);
																							break 'b173;
																						}
																					} else {
																						(v723, v724, v725) = (v718, v719, v720);
																						break 'b173;
																					}
																				} else {
																					(v723, v724, v725) = (v718, v719, v720);
																					break 'b173;
																				}
																			}
																			v726 = bic_r(v700, v723);
																			v727 = bsl_r(v726, v712, v687);
																			(v686, v687, v688, v689, v690, v691) = (v726, v727, v712, v723, v724, v725);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v694 = bic_r(v656, v689);
															v695 = bsl_r(v694, v690, v691);
															v696 = orr_r(v689, v694);
															(v680, v681, v682) = (v696, v690, v695);
															break 'b149;
														}
													} else {
														(v680, v681, v682) = (v643, v575, v642);
														break 'b149;
													}
												}
												v683 = bic_r(v644, v680);
												v684 = any(&v683);
												if v684 {
													(v801, v802, v803, v804, v805) = (v683, 0u32, v680, v681, v682);
													'l162: loop {
														'b170: {
															v806 = any(&v801);
															if v806 {
																v815 = clt_r(splat(v802 as u32), v444);
																v816 = and_r(v801, v815);
																v817 = any(&v816);
																if v817 {
																	'b178: {
																		if ((v544 != 0u64)) {
																			{ let b = bits(&v816); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v827 = ie48f7624971261ea(cx, fp.wrapping_add(37376), v816, a0, v422, v802);
																		v828 = ceq_r(v827, R([vdupq_n_u32(0); 2]));
																		v829 = v828;
																		v830 = bic_r(v816, v829);
																		v831 = any(&v830);
																		if v831 {
																			v833 = ie48f7624971261ea(cx, fp.wrapping_add(37376), v830, a0, v428, v802);
																			v834 = bsl_r(v830, v833, v828);
																			v837 = v834;
																			break 'b184;
																		} else {
																			v837 = v828;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v838 = v837;
																		v839 = bic_r(v816, v838);
																		v840 = any(&v839);
																		if v840 {
																			v842 = i73c386cfeca45af8(cx, fp.wrapping_add(37376), v839, a0, a1, a2, v42, v422, v802);
																			v844 = bsl_r(v839, ceq_r(v842, R([vdupq_n_u32(0); 2])), v837);
																			v847 = v844;
																			break 'b190;
																		} else {
																			v847 = v837;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v848 = v847;
																		v849 = bic_r(v816, v848);
																		v850 = any(&v849);
																		if v850 {
																			v852 = i76815fd441a1f266(cx, fp.wrapping_add(37376), v849, a0, a1, a2, v42, v802, (-1i64 as i32));
																			v854 = bsl_r(v849, ceq_r(v852, R([vdupq_n_u32(0); 2])), v847);
																			v857 = v854;
																			break 'b196;
																		} else {
																			v857 = v847;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v858 = v857;
																		v859 = and_r(v816, v858);
																		v860 = bic_r(v816, v859);
																		v861 = bic_r(v860, v803);
																		v862 = any(&v861);
																		if v862 {
																			v864 = i2381d96141d03433(cx, fp.wrapping_add(37376), v861, a0, a1, a2, splat(v802 as u32), v456, a4, a5, v804);
																			v865 = bsl_r(v861, v864, v804);
																			if a3 {
																				v874 = bsl_r(v861, v864, v805);
																				v875 = orr_r(v803, v861);
																				(v868, v869, v870) = (v875, v865, v874);
																				break 'b204;
																			} else {
																				(v868, v869, v870) = (v803, v865, v805);
																				break 'b204;
																			}
																		} else {
																			(v868, v869, v870) = (v803, v804, v805);
																			break 'b204;
																		}
																	}
																	v871 = bic_r(v816, v868);
																	v872 = any(&v871);
																	if v872 {
																		v878 = v802.wrapping_add(1u32);
																		(v801, v802, v803, v804, v805) = (v871, v878, v868, v869, v870);
																		continue 'l162;
																	} else {
																		(v808, v809, v810) = (v868, v869, v870);
																		break 'b170;
																	}
																} else {
																	(v808, v809, v810) = (v803, v804, v805);
																	break 'b170;
																}
															} else {
																(v808, v809, v810) = (v803, v804, v805);
																break 'b170;
															}
														}
														v811 = bic_r(v683, v808);
														v812 = bsl_r(v811, v809, v810);
														v61 = v812;
														break 'b5;
													}
												} else {
													v61 = v682;
													break 'b5;
												}
											}
										} else {
											v61 = v642;
											break 'b5;
										}
									} else {
										v61 = v576;
										break 'b5;
									}
								}
							} else {
								v61 = v475;
								break 'b5;
							}
						} else {
							v61 = v319;
							break 'b5;
						}
					}
				} else {
					v61 = v319;
					break 'b5;
				}
			} else {
				v61 = v86;
				break 'b5;
			}
		} else {
			v61 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v61;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i797dd64321984987(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u32;
	let mut v72: bool;
	let mut v79: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(20992), v5);
	v50 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v50 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v5, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v57 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v5, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v71 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v72 = (v71 != 0u32);
			if v72 {
				v79 = v72;
				break 'b5;
			} else {
				v76 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 0u32);
				v79 = v77;
				break 'b5;
			}
		}
		if v79 {
			return ;
		} else {
			v84 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v89 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v84, splat(v89 as u32));
			v92 = and_r(v5, v91);
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				v97 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v98 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v93, v47, v97);
				v99 = mul_r(splat(8u32 as u32), v84);
				v102 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(5u32 as u32))));
				v105 = ldg_u32_o((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v93, v102), 1);
				v107 = ceq_r(v105, splat(1u32 as u32));
				v108 = and_r(v93, v107);
				v109 = any(&v108);
				if v109 {
					v112 = v98.wrapping_add(372u64);
					v115 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(4u32 as u32))));
					v118 = ldg_u32_o((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v108, v115), 1);
					{ let b = bits(&v108); let xs = words2(sub_r(splat(4294967295u32 as u32), v118)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v112 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i797ede75fe790ab4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v102, v121, v125);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `blob_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79acee29673232a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v48: R<2>;
	let mut v62: bool;
	let mut v73: bool;
	let mut v64: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v98: R<4>;
	let mut v101: u64;
	let mut v102: R<4>;
	let mut v105: u64;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v84: R<4>;
	let mut v88: i64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v95: u32;
	let mut v118: R<2>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla((fp as u64).wrapping_add(6400), 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((fp as u64).wrapping_add(37632), 368);
	v22 = fla((fp as u64).wrapping_add(49408), 4);
	ic7fee0b885b36bd7(cx, fp.wrapping_add(73216), v4, a0, a1);
	v24 = fla((fp as u64).wrapping_add(91136), 368);
	cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(91136), &v4, 368);
	v27 = fla((fp as u64).wrapping_add(37936), 368);
	stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(37912), 368);
	stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(37896), 368);
	stj_u64(v4, splat64(v20 as u64), |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(61440), 4);
	v35 = fla((fp as u64).wrapping_add(18176), 4);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v4, 368);
	v38 = ica92409c4946d437(cx, fp.wrapping_add(31232), v4, v18);
	(v40, v41, v42, v43) = (v4, v38, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v44 = any(&v40);
			if v44 {
				v52 = cne_r(v41, splat(4294967295u32 as u32));
				v53 = and_r(v40, v52);
				v54 = any(&v53);
				if v54 {
					(v59, v60, v61) = (v53, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v62 = any(&v59);
							if v62 {
								'b13: {
									v73 = (v60 < 4u32);
									if v73 {
										v76 = bsl_r(v59, v61, splat(if v73 { u32::MAX } else { 0 }));
										v79 = v76;
										break 'b13;
									} else {
										v79 = splat(if v73 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v80 = v79;
								v81 = and_r(v59, v80);
								v82 = any(&v81);
								if v82 {
									v84 = ia4308b50906eeef5(cx, fp.wrapping_add(31232), v81, a0, a1, v41, splat(v60 as u32));
									v88 = (((a2.wrapping_add((((v60 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v90 = bsl_r(v81, eq64(v84, splat64(v88 as u64)), v61);
									v91 = bic_r(v81, v42);
									v92 = any(&v91);
									if v92 {
										v95 = v60.wrapping_add(1u32);
										(v59, v60, v61) = (v91, v95, v90);
										continue 'l7;
									} else {
										v64 = v90;
										break 'b12;
									}
								} else {
									v64 = v61;
									break 'b12;
								}
							} else {
								v64 = v61;
								break 'b12;
							}
						}
						'b18: {
							v65 = bic_r(v53, v42);
							v67 = ceq_r(v64, R([vdupq_n_u32(0); 2]));
							v68 = and_r(v65, v67);
							v69 = bic_r(v65, v68);
							v70 = bic_r(v69, v42);
							v71 = any(&v70);
							if v71 {
								v98 = ia4308b50906eeef5(cx, fp.wrapping_add(31232), v70, a0, a1, v41, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v98)))[last(&v70)] as u32));
								v101 = a3.wrapping_add(4u64);
								v102 = ia4308b50906eeef5(cx, fp.wrapping_add(31232), v70, a0, a1, v41, splat(5u32 as u32));
								(((v101 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v102)))[last(&v70)] as u32));
								v105 = a3.wrapping_add(8u64);
								v106 = ia4308b50906eeef5(cx, fp.wrapping_add(31232), v70, a0, a1, v41, splat(6u32 as u32));
								(((v105 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v106)))[last(&v70)] as u32));
								v109 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v43);
								v110 = orr_r(v42, v70);
								(v113, v114) = (v110, v109);
								break 'b18;
							} else {
								(v113, v114) = (v42, v43);
								break 'b18;
							}
						}
						v115 = bic_r(v53, v113);
						v116 = any(&v115);
						if v116 {
							v118 = ica92409c4946d437(cx, fp.wrapping_add(31232), v115, v18);
							(v40, v41, v42, v43) = (v115, v118, v113, v114);
							continue 'l1;
						} else {
							(v46, v47) = (v113, v114);
							break 'b6;
						}
					}
				} else {
					(v46, v47) = (v42, v43);
					break 'b6;
				}
			} else {
				(v46, v47) = (v42, v43);
				break 'b6;
			}
		}
		v48 = bic_r(v4, v46);
		return bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
	}
}

/// `wv_port`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79c34d5260f92a37(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v15 = i0b4c6c436c6b970e(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = id2c270e16102143f(cx, fp.wrapping_add(2560), v28, splat64(a0 as u64), a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79c68a9fdc7bb929(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v23: bool;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v25: i64;
	let mut v26: i64;
	let mut v27: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(224u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v23 = false;
			break 'b3;
		} else {
			v15 = id2fc47be71e9a87e(cx, fp.wrapping_add(2560), v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v23 = false;
				break 'b3;
			} else {
				v20 = i9eec4bbd2c1bf87d(cx, fp.wrapping_add(1536), v2, a0, a1, 2u32);
				v21 = (v20 != 4294967295u32);
				if v21 {
					v25 = iab2b4fc26f847f6b(cx, fp.wrapping_add(1536), v2, a0, v20);
					v26 = (((v10 as u64)) as *const i64).read_unaligned();
					v27 = (v25 == v26);
					v23 = v27;
					break 'b3;
				} else {
					v23 = v21;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `ow_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a223af560707081(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v15: R<4>;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = ifb59c0398c5d6497(cx, fp.wrapping_add(9728), v19, a0, a1, v27);
					v30 = i7040a244e02087ff(cx, fp.wrapping_add(9728), v19, v23, 0u32, v12, v28);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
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

/// `po_holds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a582b42950efacb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v22: R<2>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = i3b4539d37fb778ac(cx, fp.wrapping_add(10752), v3, a0, a1, splat(a2 as u32));
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 8);
					stj_u64(v27, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(9984)).wrapping_add(j as u64 * 8)) as *mut u8);
					v33 = ia61c74dbb4f6ccd1(cx, fp.wrapping_add(10752), v27, a0, a1, splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(9984) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7aa747f1767abe73(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, splat(a3.wrapping_mul(776u32) as u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = ic07582859f682a39(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ab89480748b4ce8(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i9038dc3ef0a0a53a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7b472c7b21606625(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ifd444fed7c3532b5(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7b518a0191fb3ccd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v16: R<4>;
	let mut v31: u64;
	let mut v36: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v39: u32;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v26 = clt_r(splat(v12 as u32), a4);
				v27 = and_r(v11, v26);
				v28 = any(&v27);
				if v28 {
					v31 = (v12 as u64);
					v36 = bsl_w(v27, orr_r(v13, splat64(v31.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v28 {
						v39 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v27, v39, v36);
						continue 'l1;
					} else {
						v16 = v36;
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
			v17 = fla((fp as u64).wrapping_add(37632), 368);
			v18 = fla((fp as u64).wrapping_add(49408), 368);
			v19 = (l64(a0)[first(&v1) & 7] as u64);
			v21 = eq64(a0, splat64(v19 as u64));
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				i79349e94a97c2771(cx, fp.wrapping_add(73216), v1, a0, a1);
				v43 = fla((fp as u64).wrapping_add(91136), 368);
				cpyb((fp as u64).wrapping_add(49408), (fp as u64).wrapping_add(91136), &v1, 368);
				break 'b11;
			} else {
				ic7fee0b885b36bd7(cx, fp.wrapping_add(73216), v1, v19, a1);
				v47 = fla((fp as u64).wrapping_add(91136), 368);
				cpyb((fp as u64).wrapping_add(49408), (fp as u64).wrapping_add(91136), &v1, 368);
				break 'b11;
			}
		}
		cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49408), &v1, 368);
		v51 = fla((fp as u64).wrapping_add(37936), 368);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(37808), 368);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(37808)).wrapping_add(j as u64 * 368)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(37928), 368);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(37928)).wrapping_add(j as u64 * 368)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(37912), 368);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(37920), 368);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(37920)).wrapping_add(j as u64 * 368)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(61440), 4);
		v63 = fla((fp as u64).wrapping_add(6912), 4);
		v65 = fla((fp as u64).wrapping_add(18944), 368);
		cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(37632), &v1, 368);
		return ;
	}
}

/// `enc_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7b798cd87ae07b9e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i8bb303df2a1ecfde(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i8bb303df2a1ecfde(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ib838387b46b52658(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i8bb303df2a1ecfde(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				ic3d2c27e4dec55ea(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i8bb303df2a1ecfde(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						ic3d2c27e4dec55ea(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `wv_claimant`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7b8e17030b483c3f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i4baba3bf9fe63f83(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = i9d6ae28b94ead122(cx, fp.wrapping_add(10752), v1, a1, v45, a9);
					v47 = i3011ee57407fea58(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9, a10);
					v48 = if02b8ffc81c5ee1e(cx, fp.wrapping_add(10752), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ba8432d7277632a(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i682226ff86900e73(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7bae7442c5fb34ee(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = idbaad684e27d9733(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `text_utf8`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7c2e9ee08f270e46(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i3b1babc3294bc70b(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_count_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d061b33a13a2513(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = ic6bf145aedcfe1a8(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ia4308b50906eeef5(cx, fp.wrapping_add(8192), v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d1b1da7f474d6dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d7779896c25b7bd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = if6b28f90a3debd91(cx, fp.wrapping_add(0), v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7de448af8ad14dd2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = ie4a8865ada79c8a7(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e21bde6c1781476(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(39936), v3, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v3, v12);
				v56 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

