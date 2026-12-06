//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3327e9a526417f4a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<1>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v342: bool;
	let mut v398: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v410: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: bool;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v357: u64;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v362: R<1>;
	let mut v413: R<1>;
	let mut v191: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v374: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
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
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v395: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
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
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v493: bool;
	let mut v544: u64;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v555: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v273: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v556: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v572: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v590: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v541: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v652: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v659: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v677: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v692: bool;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v801: R<1>;
	let mut v802: u32;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v635: R<1>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v806: bool;
	let mut v721: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v824: R<1>;
	let mut v739: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v789: R<1>;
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
		v42 = i1388bd71e9c74a47(cx, fp.wrapping_add(37376), v3, v33, v41);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v49 = add_r(a2, splat(12u32 as u32));
				v51 = add64(splat64(v35 as u64), cat_w(v49, R([vdupq_n_u32(0); 1])));
				v52 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v46, v49), 1);
				v56 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v57 = and_r(v46, v56);
				v58 = any(&v57);
				if v58 {
					'b11: {
						v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v57, v49), 1);
						v65 = and_r(R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v66 = v37.wrapping_add(324u64);
						v67 = (((v66 as u64)) as *const u32).read_unaligned();
						v71 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v67 as u32), a1), splat(2u32 as u32))));
						v74 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v71), 1);
						v76 = i4abbc3ff89668ab5(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = i394f35d1ca0542d5(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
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
									v103 = ibb4ddb4ecad0c812(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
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
						v114 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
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
										i026a0bc39dc77f50(cx, fp.wrapping_add(46592), v139, a0, v121);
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
								v145 = i394f35d1ca0542d5(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v163 = (((v66 as u64)) as *const u32).read_unaligned();
									v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), a1), splat(2u32 as u32))));
									v170 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v167), 1);
									v173 = bsl_r(v151, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v149);
									v176 = v173;
									break 'b42;
								} else {
									v176 = v149;
									break 'b42;
								}
							}
							v177 = fla((fp as u64).wrapping_add(12544), 368);
							v178 = fla((fp as u64).wrapping_add(24320), 368);
							i52cac325ca98cce0(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76);
							v180 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v128, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(72192), &v128, 368);
							ia58b524e4b8d518a(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v177, v42, v145);
							v184 = iae82c4b4fca10182(cx, fp.wrapping_add(37376), v128, v177);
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
															v222 = i8592620df8aaf82e(cx, fp.wrapping_add(37376), v211, a0, v121, v187);
															v224 = bsl_r(v211, ceq_r(v222, R([vdupq_n_u32(0); 1])), v209);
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
													v230 = ifd5c12bf8f87315d(cx, fp.wrapping_add(37376), v219, a0, a1, a2, v42, v76, v187);
													v232 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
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
																v252 = i824829fcfaae803d(cx, fp.wrapping_add(37376), v248, a0, v33, v77, v42, v145, v76, v187, v176);
																v254 = bsl_r(v248, ceq_r(v252, R([vdupq_n_u32(0); 1])), v246);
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
															v265 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v262, a0, a1, a2, v187, splat((1i64 as i32) as u32), a4, a5, v189);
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
												v273 = iae82c4b4fca10182(cx, fp.wrapping_add(37376), v243, v177);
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
											v283 = icdc3e24e2bc41e07(cx, fp.wrapping_add(37376), v278, a0, a1, a2, v145, a3, a4, a5, v194);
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
					v292 = i8db82a96d881f4f6(cx, fp.wrapping_add(37376), v88, v33, v291, v42);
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
						v308 = i3618b0345a45211f(cx, fp.wrapping_add(37376), v295, v291, v292);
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
							v333 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v326 as u64))) as *const u32, v329.0[r], v314.0[r]) }]);
							v334 = i67af165203c5a94a(cx, fp.wrapping_add(45568), v314, a0, v333);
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
												v357 = i5cbde5dde234a015(cx, fp.wrapping_add(37376), v353, a0);
												if ((v357 != 0u64)) {
													{ let b = bits(&v353); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v357.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v365 = i6892a842888e9682(cx, fp.wrapping_add(37376), v353, splat64(a0 as u64), a1, a2, v334, v338);
												v367 = ceq_r(v365, R([vdupq_n_u32(0); 1]));
												v368 = and_r(v353, v367);
												v369 = bic_r(v353, v368);
												v370 = bic_r(v369, v339);
												v371 = any(&v370);
												if v371 {
													v374 = lda_u64(add64(v334, splat64(600u64 as u64)), v370);
													v380 = lda_u32(add64(v334, add64(v374, cat_w(mul_r(splat(4u32 as u32), v338), R([vdupq_n_u32(0); 1])))), v370);
													v381 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v370, a0, a1, a2, v338, v380, a4, a5, v340);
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
									i026a0bc39dc77f50(cx, fp.wrapping_add(46592), v431, a0, v422);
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
								v449 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v450 = bic_r(v321, v449);
								v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v453 = i033b37ff8bac50dc(cx, fp.wrapping_add(37376), v321, a0, a1);
								v454 = v452;
								v455 = i354a1a284628e55f(cx, fp.wrapping_add(37376), v321, v291, v454, v453);
								v456 = sub_r(R([vdupq_n_u32(0); 1]), v454);
								v457 = i354a1a284628e55f(cx, fp.wrapping_add(37376), v321, v291, v456, v453);
								v459 = ceq_r(v428, splat(4294967295u32 as u32));
								v460 = and_r(v321, v459);
								v461 = any(&v460);
								if v461 {
									v465 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 1])));
									v466 = and_r(v460, v465);
									v467 = bsl_r(v466, splat(0u32 as u32), v319);
									v468 = orr_r(v318, v466);
									v469 = bic_r(v460, v468);
									v470 = any(&v469);
									if v470 {
										v479 = fla((fp as u64).wrapping_add(12800), 368);
										v480 = fla((fp as u64).wrapping_add(24576), 368);
										i010efef4854d4ba8(cx, fp.wrapping_add(37376), v469, a0, v422);
										v482 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v469, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(55296), &v469, 368);
										v485 = iae82c4b4fca10182(cx, fp.wrapping_add(37376), v469, v479);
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
															v508 = ifd5c12bf8f87315d(cx, fp.wrapping_add(37376), v504, a0, a1, a2, v42, v422, v489);
															v509 = ceq_r(v508, R([vdupq_n_u32(0); 1]));
															v510 = v509;
															v511 = bic_r(v504, v510);
															v512 = any(&v511);
															if v512 {
																v515 = i3e63ee926cc0bd70(cx, fp.wrapping_add(37376), v511, a0, a1, a2, v42, v489, (-1i64 as i32));
																v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 1])), v509);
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
																v527 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v524, a0, a1, a2, v489, v456, a4, a5, v491);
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
															v541 = iae82c4b4fca10182(cx, fp.wrapping_add(37376), v534, v479);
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
									v544 = i5cbde5dde234a015(cx, fp.wrapping_add(37376), v476, a0);
									v545 = v455;
									v546 = and_r(v476, v545);
									v547 = bic_r(v476, v545);
									v548 = any(&v546);
									if v548 {
										v551 = bic_r(v546, v459);
										v552 = any(&v551);
										if v552 {
											v558 = fla((fp as u64).wrapping_add(43264), 80);
											i026a0bc39dc77f50(cx, fp.wrapping_add(46592), v551, a0, v428);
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
														{ let b = bits(&v582); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v593 = i8592620df8aaf82e(cx, fp.wrapping_add(37376), v582, a0, v428, v568);
													v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
													v595 = v594;
													v596 = bic_r(v582, v595);
													v597 = any(&v596);
													if v597 {
														v599 = ifd5c12bf8f87315d(cx, fp.wrapping_add(37376), v596, a0, a1, a2, v42, v428, v568);
														v601 = bsl_r(v596, ceq_r(v599, R([vdupq_n_u32(0); 1])), v594);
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
														v609 = i3e63ee926cc0bd70(cx, fp.wrapping_add(37376), v606, a0, a1, a2, v42, v568, (1i64 as i32));
														v611 = bsl_r(v606, ceq_r(v609, R([vdupq_n_u32(0); 1])), v604);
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
														v621 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v618, a0, a1, a2, v568, v454, a4, a5, v570);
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
										v640 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 1])));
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
															i026a0bc39dc77f50(cx, fp.wrapping_add(37376), v663, a0, v651);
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
																		i026a0bc39dc77f50(cx, fp.wrapping_add(37376), v700, a0, v687);
																		v707 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v700, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v700, 80);
																		v711 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v712 = bsl_r(v700, v711, v688);
																		v713 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(37376), v700, v704);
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
																								{ let b = bits(&v731); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v742 = ie206fd394c6ef305(cx, fp.wrapping_add(37376), v731, splat64(a0 as u64), v704, splat(v717 as u32));
																							v743 = ceq_r(v742, splat(4294967295u32 as u32));
																							v745 = orr_r(v743, cge_r(v742, v444));
																							v746 = v745;
																							v747 = bic_r(v731, v746);
																							v748 = any(&v747);
																							if v748 {
																								v750 = i8592620df8aaf82e(cx, fp.wrapping_add(37376), v747, a0, v712, v742);
																								v752 = bsl_r(v747, ceq_r(v750, R([vdupq_n_u32(0); 1])), v745);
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
																								v760 = ifd5c12bf8f87315d(cx, fp.wrapping_add(37376), v757, a0, a1, a2, v42, v422, v742);
																								v762 = bsl_r(v757, ceq_r(v760, R([vdupq_n_u32(0); 1])), v755);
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
																								v770 = i3e63ee926cc0bd70(cx, fp.wrapping_add(37376), v767, a0, a1, a2, v42, v742, (-1i64 as i32));
																								v772 = bsl_r(v767, ceq_r(v770, R([vdupq_n_u32(0); 1])), v765);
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
																								v782 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v779, a0, a1, a2, v742, v456, a4, a5, v719);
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
																			{ let b = bits(&v816); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v827 = i42a7ac5d4dc399ee(cx, fp.wrapping_add(37376), v816, a0, v422, v802);
																		v828 = ceq_r(v827, R([vdupq_n_u32(0); 1]));
																		v829 = v828;
																		v830 = bic_r(v816, v829);
																		v831 = any(&v830);
																		if v831 {
																			v833 = i42a7ac5d4dc399ee(cx, fp.wrapping_add(37376), v830, a0, v428, v802);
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
																			v842 = id018bfaf2de24d16(cx, fp.wrapping_add(37376), v839, a0, a1, a2, v42, v422, v802);
																			v844 = bsl_r(v839, ceq_r(v842, R([vdupq_n_u32(0); 1])), v837);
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
																			v852 = i0f6cd84ca5bd749e(cx, fp.wrapping_add(37376), v849, a0, a1, a2, v42, v802, (-1i64 as i32));
																			v854 = bsl_r(v849, ceq_r(v852, R([vdupq_n_u32(0); 1])), v847);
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
																			v864 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v861, a0, a1, a2, splat(v802 as u32), v456, a4, a5, v804);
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

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i336d5b7d0b746f8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v42: u32;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v76: bool;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: bool;
	let mut v78: R<1>;
	let mut v112: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v18)) {
			(v22, v23) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v24 = i5db299ae1026003b(cx, fp.wrapping_add(7680), v4, a1, a2, v23);
				v26 = id3c63ca5a0079aac(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v22, v24);
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v30 = if75d2e9ac962df83(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = and_r((lo::<1, 2>(v30)), splat(v36 as u32));
	(v50, v51, v52, v53) = (v4, v38, splat(v16 as u32), v10);
	'l7: loop {
		'b15: {
			v57 = { let mut b = bits(&v50); let mut o = [0; 16]; if b != 0 { let _ix = words1(v51); let _ab: u64 = 0u64.wrapping_add((v34 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v50, v59);
			v61 = bsl_r(v60, splat((0i64 as i32) as u32), v52);
			v62 = orr_r(v53, v60);
			v63 = bic_r(v50, v62);
			v64 = any(&v63);
			if v64 {
				(v73, v74, v75) = (v63, 0u32, splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v76 = any(&v73);
						if v76 {
							'b25: {
								v83 = (v74 < v18);
								if v83 {
									v86 = bsl_r(v73, v75, splat(if v83 { u32::MAX } else { 0 }));
									v89 = v86;
									break 'b25;
								} else {
									v89 = splat(if v83 { u32::MAX } else { 0 });
									break 'b25;
								}
							}
							v90 = v89;
							v91 = and_r(v73, v90);
							v92 = any(&v91);
							if v92 {
								v95 = i76f3d0051a73f807(cx, fp.wrapping_add(7680), v91, v19, sub_r(v57, splat(1u32 as u32)), splat(v74 as u32));
								v96 = i5db299ae1026003b(cx, fp.wrapping_add(7680), v91, a1, a2, v74);
								v98 = bsl_r(v91, eq64(v95, v96), v75);
								v99 = bic_r(v91, v62);
								v100 = any(&v99);
								if v100 {
									v103 = v74.wrapping_add(1u32);
									(v73, v74, v75) = (v99, v103, v98);
									continue 'l14;
								} else {
									v78 = v98;
									break 'b22;
								}
							} else {
								v78 = v75;
								break 'b22;
							}
						} else {
							v78 = v75;
							break 'b22;
						}
					}
					v79 = v78;
					v80 = and_r(v63, v79);
					v81 = any(&v80);
					if v81 {
						v106 = i294856b2085aaf17(cx, fp.wrapping_add(7680), v80, v19, v51);
						v107 = bsl_r(v80, v106, v61);
						v108 = orr_r(v62, v80);
						(v68, v69) = (v108, v107);
						break 'b15;
					} else {
						(v68, v69) = (v62, v61);
						break 'b15;
					}
				}
			} else {
				(v68, v69) = (v62, v61);
				break 'b15;
			}
		}
		v70 = bic_r(v50, v68);
		v71 = any(&v70);
		if v71 {
			v112 = and_r(add_r(v51, splat(1u32 as u32)), splat(v36 as u32));
			if v71 {
				(v50, v51, v52, v53) = (v70, v112, v69, v68);
				continue 'l7;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i337f638fd39f0a44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>) {
	let mut v0: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v23 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v25 = add64(v23, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v27 = fla((fp as u64).wrapping_add(18944), 280);
	v28 = add64(v27, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33826cc5bcf28977(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = iccd6f69d0ddc8cf4(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33864e8f7f9d8e55(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v71: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v72: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v1);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((fp as u64).wrapping_add(8192), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((fp as u64).wrapping_add(39680), 368);
					v34 = fla((fp as u64).wrapping_add(51456), 368);
					v35 = (l64(a0)[first(&v24) & 15] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i507a4bfe338317b9(cx, fp.wrapping_add(75264), v24, a0, v32);
						v43 = fla((fp as u64).wrapping_add(93184), 368);
						cpyb((fp as u64).wrapping_add(51456), (fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					} else {
						i010efef4854d4ba8(cx, fp.wrapping_add(75264), v24, v35, v32);
						v47 = fla((fp as u64).wrapping_add(93184), 368);
						cpyb((fp as u64).wrapping_add(51456), (fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51456), &v24, 368);
				v51 = fla((fp as u64).wrapping_add(39984), 368);
				stj_u32(v24, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
				v53 = fla((fp as u64).wrapping_add(39960), 368);
				stj_u64(v24, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
				v55 = fla((fp as u64).wrapping_add(39944), 368);
				stj_u64(v24, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
				v57 = fla((fp as u64).wrapping_add(39952), 368);
				stj_u64(v24, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(63488), 4);
				v61 = fla((fp as u64).wrapping_add(19968), 4);
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v24, 368);
				v64 = iae82c4b4fca10182(cx, fp.wrapping_add(32768), v24, v31);
				(v66, v67, v68) = (v24, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(4294967295u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v80 = lda_u32(v19, v76);
									v81 = i619b1e4c01709e64(cx, fp.wrapping_add(32768), v76, a0, v80, v67, splat(2u32 as u32));
									v82 = eq64(v81, a3);
									v83 = v82;
									v84 = and_r(v76, v83);
									v85 = any(&v84);
									if v85 {
										v88 = lda_u32(v19, v84);
										v89 = i619b1e4c01709e64(cx, fp.wrapping_add(32768), v84, a0, v88, v67, splat(3u32 as u32));
										v91 = bsl_r(v84, eq64(v89, a4), v82);
										v94 = v91;
										break 'b17;
									} else {
										v94 = v82;
										break 'b17;
									}
								}
								v95 = v94;
								v96 = and_r(v76, v95);
								v98 = bsl_r(v96, add_r(v68, splat(1u32 as u32)), v68);
								v99 = bic_r(v76, v23);
								v100 = any(&v99);
								if v100 {
									v102 = iae82c4b4fca10182(cx, fp.wrapping_add(32768), v99, v31);
									(v66, v67, v68) = (v99, v102, v98);
									continue 'l9;
								} else {
									v71 = v98;
									break 'b14;
								}
							} else {
								v71 = v68;
								break 'b14;
							}
						} else {
							v71 = v68;
							break 'b14;
						}
					}
					v72 = bsl_r(v24, v71, splat(0u32 as u32));
					v29 = v72;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i028cb8118763e4ca(cx, fp.wrapping_add(0), v1, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3393178c14d374ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(R([{ let r = 0usize; vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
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
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3397c60f6b7065be(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib525f01daf49268b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33aa4cf09d500e52(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v52: u32;
	let mut v47: R<1>;
	let mut v53: i64;
	let mut v57: i64;
	let mut v58: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: i64;
	let mut v87: u64;
	let mut v88: i64;
	let mut v91: u64;
	let mut v92: i64;
	let mut v95: bool;
	let mut v96: R<1>;
	let mut v99: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (fp as u64).wrapping_add(37632);
		v22 = (fp as u64).wrapping_add(49408);
		i2e8ee27b6599c040(cx, fp.wrapping_add(73216), v4, a0, a1);
		v24 = (fp as u64).wrapping_add(91136);
		core::ptr::copy((v24 as u64) as *const u8, (v21 as u64) as *mut u8, 368);
		v27 = (fp as u64).wrapping_add(37936);
		(((v27 as u64)) as *mut u32).write_unaligned(1u32);
		v29 = (fp as u64).wrapping_add(37912);
		(((v29 as u64)) as *mut u64).write_unaligned(0u64);
		v31 = (fp as u64).wrapping_add(37896);
		(((v31 as u64)) as *mut i64).write_unaligned(v20);
		v33 = (fp as u64).wrapping_add(61440);
		v35 = (fp as u64).wrapping_add(18176);
		core::ptr::copy((v21 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v38 = id4e0f8910de60798(cx, fp.wrapping_add(31232), v4, v18);
		if ((v38 != 4294967295u32)) {
			(v41, v42, v43) = (v38, v10, v17);
			'l3: loop {
				v52 = 1u32;
				'l5: loop {
					'b10: {
						v53 = ic8a6fca43431f4dc(cx, fp.wrapping_add(31232), v4, a0, a1, v41, v52);
						v57 = (((a2.wrapping_add((((v52 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v58 = (v53 == v57);
						v59 = bic_r(v4, v42);
						v60 = any(&v59);
						if v60 {
							v64 = v52.wrapping_add(1u32);
							if v60 {
								'b15: {
									v67 = (v64 < 4u32);
									if v67 {
										v70 = if any(&v59) { v58 } else { v67 };
										v73 = v70;
										break 'b15;
									} else {
										v73 = v67;
										break 'b15;
									}
								}
								if v73 {
									v52 = v64;
									continue 'l5;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b16: {
						if ((!v58)) {
							(v79, v80) = (v42, v43);
							break 'b16;
						} else {
							if v60 {
								v84 = ic8a6fca43431f4dc(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v84 as u32)));
								v87 = a3.wrapping_add(4u64);
								v88 = ic8a6fca43431f4dc(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 5u32);
								(((v87 as u64)) as *mut u32).write_unaligned(((v88 as u32)));
								v91 = a3.wrapping_add(8u64);
								v92 = ic8a6fca43431f4dc(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 6u32);
								(((v91 as u64)) as *mut u32).write_unaligned(((v92 as u32)));
								v95 = if any(&v59) { true } else { v43 };
								v96 = orr_r(v42, v59);
								(v79, v80) = (v96, v95);
								break 'b16;
							} else {
								(v79, v80) = (v42, v43);
								break 'b16;
							}
						}
					}
					v81 = bic_r(v4, v79);
					v82 = any(&v81);
					if v82 {
						v99 = id4e0f8910de60798(cx, fp.wrapping_add(31232), v81, v18);
						if v82 {
							if ((v99 != 4294967295u32)) {
								(v41, v42, v43) = (v99, v79, v80);
								continue 'l3;
							} else {
								(v45, v46) = (v79, v80);
								break 'b4;
							}
						} else {
							(v45, v46) = (v79, v80);
							break 'b4;
						}
					} else {
						(v45, v46) = (v79, v80);
						break 'b4;
					}
				}
			}
		} else {
			(v45, v46) = (v10, v17);
			break 'b4;
		}
	}
	v47 = bic_r(v4, v45);
	return (if any(&v47) { false } else { v46 });
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33e4e133c6b660f6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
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
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i340691974b6c2403(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i062b9311e6e55566(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i340ee579ce5c1c25(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0eea429a56e75f92(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34451a7278878ad4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = ie319f9fccfae339a(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 16]; if b != 0 { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3517e77d84dbd3f5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i90641e664f2175d7(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i354a1a284628e55f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3599846889776303(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i359b985cbf317e5a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c51610b1f0e311(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i45ab440744a97d32(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3605ef1166ac6c32(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3618b0345a45211f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `src_diff`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3634729603dede7e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: i32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v81: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v63: R<1>;
	let mut v79: R<1>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64_o(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32_o(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((fp as u64).wrapping_add(7168), 4);
				v81 = (fp as u64).wrapping_add(7168);
				v37 = fla((fp as u64).wrapping_add(7424), 1);
				v38 = fla((fp as u64).wrapping_add(10240), 80);
				i0697d9780cbeb26e(cx, fp.wrapping_add(13312), v33, a0, a1, v81, v37);
				v40 = fla((fp as u64).wrapping_add(29696), 80);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(29696), &v33, 80);
				v43 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v45 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v47 = cne_r(ld_u8(((fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v48 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v49 = v48;
				v50 = bic_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b12: {
						v56 = v47;
						v57 = and_r(v50, v56);
						v58 = bic_r(v50, v56);
						v59 = any(&v57);
						if v59 {
							v65 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v66 = sub_r(v65, v45);
							v68 = lda_u64_o(add64(v43, splat64(600u64 as u64)), v57);
							v74 = lda_u32_o(add64(v43, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 1])))), v57);
							v77 = v74;
							break 'b12;
						} else {
							v77 = splat(v7 as u32);
							break 'b12;
						}
					}
					v79 = bsl_r(v50, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
					v62 = v79;
					break 'b11;
				} else {
					v62 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v63 = bsl_r(v33, v62, v32);
			v54 = v63;
			break 'b8;
		} else {
			v54 = v32;
			break 'b8;
		}
	}
	return v54;
}

