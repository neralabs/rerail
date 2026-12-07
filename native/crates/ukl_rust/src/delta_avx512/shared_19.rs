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
pub(super) unsafe fn i38be094898901c7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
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
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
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
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v412: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: bool;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v359: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v181: u64;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v364: R<1>;
	let mut v415: R<1>;
	let mut v193: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v437: R<2>;
	let mut v438: u64;
	let mut v439: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v448: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v397: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v562: R<2>;
	let mut v563: u64;
	let mut v564: u64;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v560: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v577: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v595: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v545: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v657: bool;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v619: R<1>;
	let mut v672: R<2>;
	let mut v673: u64;
	let mut v674: u64;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v683: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v698: bool;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v808: R<1>;
	let mut v809: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v640: R<1>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: u64;
	let mut v713: u64;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v724: u32;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v813: bool;
	let mut v728: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v831: R<1>;
	let mut v746: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v772: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v859: R<1>;
	let mut v861: R<1>;
	let mut v864: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v782: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v885: u32;
	let mut v803: u32;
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
									v103 = i0f231ebd56f5287a(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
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
										v155 = (fp as u64).wrapping_add(43264);
										v156 = (fp as u64).wrapping_add(55296);
										ife9c4f19459aa930(cx, fp.wrapping_add(46592), v139, a0, v121, v155.wrapping_sub(v156));
										v160 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v161 = bsl_r(v139, v160, splat(0u32 as u32));
										v143 = v161;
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
									v164 = (((v66 as u64)) as *const u32).read_unaligned();
									v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), a1), splat(2u32 as u32))));
									v171 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v168), 1);
									v174 = bsl_r(v151, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v171.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v149);
									v177 = v174;
									break 'b42;
								} else {
									v177 = v149;
									break 'b42;
								}
							}
							v178 = fla((fp as u64).wrapping_add(12544), 368);
							v179 = fla((fp as u64).wrapping_add(24320), 368);
							v180 = (fp as u64).wrapping_add(24320);
							v181 = (fp as u64).wrapping_add(72192);
							ic1412b0ff6709cbf(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76, v180.wrapping_sub(v181));
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v128, 368);
							ia58b524e4b8d518a(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v178, v42, v145);
							v186 = ic972d4fdf4d330e0(cx, fp.wrapping_add(37376), v128, v178);
							(v188, v189, v190, v191, v192) = (v128, v186, v127, splat(0u32 as u32), v126);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v132);
												v208 = any(&v207);
												if v208 {
													'b80: {
														v211 = cge_r(v189, v144);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = idbd118cc60e7b784(cx, fp.wrapping_add(37376), v213, a0, v121, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 1])), v211);
															v229 = v226;
															break 'b80;
														} else {
															v229 = v211;
															break 'b80;
														}
													}
													v230 = bsl_r(v207, v229, v114);
													v217 = v230;
													break 'b74;
												} else {
													v217 = v114;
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
													v232 = i767d57124eb97dcf(cx, fp.wrapping_add(37376), v221, a0, a1, a2, v42, v76, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b104: {
															v248 = cne_r(v145, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i46cd236ddf042b5c(cx, fp.wrapping_add(37376), v250, a0, v33, v77, v42, v145, v76, v189, v177);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 1])), v248);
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
															v267 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v264, a0, a1, a2, v189, splat((1i64 as i32) as u32), a4, a5, v191);
															v268 = bsl_r(v264, v267, v191);
															if a3 {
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
												v275 = ic972d4fdf4d330e0(cx, fp.wrapping_add(37376), v245, v178);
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
								v198 = bic_r(v128, v195);
								v199 = any(&v198);
								if v199 {
									'b83: {
										v279 = cne_r(v145, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = ia9f73bc90f313689(cx, fp.wrapping_add(37376), v280, a0, a1, a2, v145, a3, a4, a5, v196);
											v288 = v285;
											break 'b83;
										} else {
											v288 = splat(v15 as u32);
											break 'b83;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v85, v86, v87) = (v291, v290, v196);
									break 'b8;
								} else {
									(v85, v86, v87) = (v195, v197, v196);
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
					v293 = a0.wrapping_add(200u64);
					v294 = i8db82a96d881f4f6(cx, fp.wrapping_add(37376), v88, v33, v293, v42);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v88, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37384);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = i3618b0345a45211f(cx, fp.wrapping_add(37376), v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v86);
						v315 = orr_r(v85, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43040);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v328 as u64))) as *const u32, v331.0[r], v316.0[r]) }]);
							v336 = i67af165203c5a94a(cx, fp.wrapping_add(45568), v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v87, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i5cbde5dde234a015(cx, fp.wrapping_add(37376), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i03151f94d4193658(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, a2, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v372, a0, a1, a2, v340, v382, a4, a5, v342);
													v384 = bsl_r(v372, v383, v342);
													if a3 {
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
							(v320, v321, v322) = (v315, v314, v87);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v85, v86, v87);
						break 'b23;
					}
				}
				v323 = bic_r(v88, v320);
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
						v61 = v415;
						break 'b5;
					} else {
						if v324 {
							'b63: {
								v418 = mul_r(splat(8u32 as u32), v42);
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
									v438 = (fp as u64).wrapping_add(43264);
									v439 = (fp as u64).wrapping_add(55296);
									ife9c4f19459aa930(cx, fp.wrapping_add(46592), v433, a0, v424, v438.wrapping_sub(v439));
									v443 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v444 = bsl_r(v433, v443, splat(0u32 as u32));
									v447 = v444;
									break 'b63;
								} else {
									v447 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v448 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v323, v49), 1);
								v452 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v448.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v453 = bic_r(v323, v452);
								v455 = bsl_r(v453, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v456 = i033b37ff8bac50dc(cx, fp.wrapping_add(37376), v323, a0, a1);
								v457 = v455;
								v458 = i354a1a284628e55f(cx, fp.wrapping_add(37376), v323, v293, v457, v456);
								v459 = sub_r(R([vdupq_n_u32(0); 1]), v457);
								v460 = i354a1a284628e55f(cx, fp.wrapping_add(37376), v323, v293, v459, v456);
								v462 = ceq_r(v430, splat(4294967295u32 as u32));
								v463 = and_r(v323, v462);
								v464 = any(&v463);
								if v464 {
									v468 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 1])));
									v469 = and_r(v463, v468);
									v470 = bsl_r(v469, splat(0u32 as u32), v321);
									v471 = orr_r(v320, v469);
									v472 = bic_r(v463, v471);
									v473 = any(&v472);
									if v473 {
										v482 = fla((fp as u64).wrapping_add(12800), 368);
										v483 = fla((fp as u64).wrapping_add(24576), 368);
										v484 = (fp as u64).wrapping_add(24576);
										v485 = (fp as u64).wrapping_add(55296);
										i71e49366a8f72fa2(cx, fp.wrapping_add(37376), v472, a0, v424, v484.wrapping_sub(v485));
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v472, 368);
										v489 = ic972d4fdf4d330e0(cx, fp.wrapping_add(37376), v472, v482);
										(v492, v493, v494, v495, v496) = (v472, v489, v471, v322, v470);
										'l84: loop {
											'b100: {
												v497 = any(&v492);
												if v497 {
													v507 = cne_r(v493, splat(4294967295u32 as u32));
													v508 = and_r(v492, v507);
													v509 = any(&v508);
													if v509 {
														'b110: {
															v512 = i767d57124eb97dcf(cx, fp.wrapping_add(37376), v508, a0, a1, a2, v42, v424, v493);
															v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
															v514 = v513;
															v515 = bic_r(v508, v514);
															v516 = any(&v515);
															if v516 {
																v519 = ia1ae3022a8537553(cx, fp.wrapping_add(37376), v515, a0, a1, a2, v42, v493, (-1i64 as i32));
																v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 1])), v513);
																v524 = v521;
																break 'b110;
															} else {
																v524 = v513;
																break 'b110;
															}
														}
														'b122: {
															v525 = v524;
															v526 = and_r(v508, v525);
															v527 = bic_r(v508, v526);
															v528 = bic_r(v527, v494);
															v529 = any(&v528);
															if v529 {
																v531 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v528, a0, a1, a2, v493, v459, a4, a5, v495);
																v532 = bsl_r(v528, v531, v495);
																if a3 {
																	v541 = bsl_r(v528, v531, v496);
																	v542 = orr_r(v494, v528);
																	(v535, v536, v537) = (v542, v532, v541);
																	break 'b122;
																} else {
																	(v535, v536, v537) = (v494, v532, v496);
																	break 'b122;
																}
															} else {
																(v535, v536, v537) = (v494, v495, v496);
																break 'b122;
															}
														}
														v538 = bic_r(v508, v535);
														v539 = any(&v538);
														if v539 {
															v545 = ic972d4fdf4d330e0(cx, fp.wrapping_add(37376), v538, v482);
															(v492, v493, v494, v495, v496) = (v538, v545, v535, v536, v537);
															continue 'l84;
														} else {
															(v499, v500, v501) = (v535, v536, v537);
															break 'b100;
														}
													} else {
														(v499, v500, v501) = (v494, v495, v496);
														break 'b100;
													}
												} else {
													(v499, v500, v501) = (v494, v495, v496);
													break 'b100;
												}
											}
											v502 = bic_r(v472, v499);
											v503 = bsl_r(v502, v500, v501);
											v504 = orr_r(v499, v502);
											(v476, v477, v478) = (v504, v500, v503);
											break 'b79;
										}
									} else {
										(v476, v477, v478) = (v471, v322, v470);
										break 'b79;
									}
								} else {
									(v476, v477, v478) = (v320, v322, v321);
									break 'b79;
								}
							}
							v479 = bic_r(v323, v476);
							v480 = any(&v479);
							if v480 {
								'b103: {
									v548 = i5cbde5dde234a015(cx, fp.wrapping_add(37376), v479, a0);
									v549 = v458;
									v550 = and_r(v479, v549);
									v551 = bic_r(v479, v549);
									v552 = any(&v550);
									if v552 {
										v555 = bic_r(v550, v462);
										v556 = any(&v555);
										if v556 {
											v562 = fla((fp as u64).wrapping_add(43264), 80);
											v563 = (fp as u64).wrapping_add(43264);
											v564 = (fp as u64).wrapping_add(55296);
											ife9c4f19459aa930(cx, fp.wrapping_add(46592), v555, a0, v430, v563.wrapping_sub(v564));
											v568 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v569 = bsl_r(v555, v568, splat(0u32 as u32));
											v559 = v569;
											break 'b103;
										} else {
											v559 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v559 = splat(v15 as u32);
										break 'b103;
									}
								}
								v560 = bsl_r(v551, v447, v559);
								(v572, v573, v574, v575, v576) = (v479, v447, v476, v477, v478);
								'l107: loop {
									'b119: {
										v577 = any(&v572);
										if v577 {
											v586 = clt_r(v573, v560);
											v587 = and_r(v572, v586);
											v588 = any(&v587);
											if v588 {
												'b129: {
													if ((v548 != 0u64)) {
														{ let b = bits(&v587); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v598 = idbd118cc60e7b784(cx, fp.wrapping_add(37376), v587, a0, v430, v573);
													v599 = ceq_r(v598, R([vdupq_n_u32(0); 1]));
													v600 = v599;
													v601 = bic_r(v587, v600);
													v602 = any(&v601);
													if v602 {
														v604 = i767d57124eb97dcf(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v42, v430, v573);
														v606 = bsl_r(v601, ceq_r(v604, R([vdupq_n_u32(0); 1])), v599);
														v609 = v606;
														break 'b135;
													} else {
														v609 = v599;
														break 'b135;
													}
												}
												'b143: {
													v610 = v609;
													v611 = bic_r(v587, v610);
													v612 = any(&v611);
													if v612 {
														v614 = ia1ae3022a8537553(cx, fp.wrapping_add(37376), v611, a0, a1, a2, v42, v573, (1i64 as i32));
														v616 = bsl_r(v611, ceq_r(v614, R([vdupq_n_u32(0); 1])), v609);
														v619 = v616;
														break 'b143;
													} else {
														v619 = v609;
														break 'b143;
													}
												}
												'b152: {
													v620 = v619;
													v621 = and_r(v587, v620);
													v622 = bic_r(v587, v621);
													v623 = bic_r(v622, v574);
													v624 = any(&v623);
													if v624 {
														v626 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v623, a0, a1, a2, v573, v457, a4, a5, v575);
														v627 = bsl_r(v623, v626, v575);
														if a3 {
															v636 = bsl_r(v623, v626, v576);
															v637 = orr_r(v574, v623);
															(v630, v631, v632) = (v637, v627, v636);
															break 'b152;
														} else {
															(v630, v631, v632) = (v574, v627, v576);
															break 'b152;
														}
													} else {
														(v630, v631, v632) = (v574, v575, v576);
														break 'b152;
													}
												}
												v633 = bic_r(v587, v630);
												v634 = any(&v633);
												if v634 {
													v640 = add_r(v573, splat(1u32 as u32));
													(v572, v573, v574, v575, v576) = (v633, v640, v630, v631, v632);
													continue 'l107;
												} else {
													(v579, v580, v581) = (v630, v631, v632);
													break 'b119;
												}
											} else {
												(v579, v580, v581) = (v574, v575, v576);
												break 'b119;
											}
										} else {
											(v579, v580, v581) = (v574, v575, v576);
											break 'b119;
										}
									}
									v582 = bic_r(v479, v579);
									v583 = any(&v582);
									if v583 {
										v645 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 1])));
										v646 = and_r(v582, v645);
										v647 = bsl_r(v646, v580, v581);
										v648 = orr_r(v579, v646);
										v649 = bic_r(v582, v648);
										v650 = any(&v649);
										if v650 {
											(v655, v656) = (v649, v430);
											'l134: loop {
												'b142: {
													v657 = any(&v655);
													if v657 {
														v664 = cne_r(v656, splat(4294967295u32 as u32));
														v667 = and_r(v664, cne_r(v656, v424));
														v668 = and_r(v655, v667);
														v669 = any(&v668);
														if v669 {
															v672 = fla((fp as u64).wrapping_add(13312), 80);
															v673 = (fp as u64).wrapping_add(13312);
															v674 = (fp as u64).wrapping_add(46080);
															ife9c4f19459aa930(cx, fp.wrapping_add(37376), v668, a0, v656, v673.wrapping_sub(v674));
															v678 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v679 = bsl_r(v668, v678, v656);
															v680 = bic_r(v668, v648);
															(v655, v656) = (v680, v679);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v660 = ceq_r(v656, v424);
													v661 = and_r(v649, v660);
													v662 = any(&v661);
													if v662 {
														v683 = bsl_r(v661, v430, v656);
														(v692, v693, v694, v695, v696, v697) = (v661, v683, splat(v15 as u32), v648, v580, v647);
														'l148: loop {
															'b161: {
																v698 = any(&v692);
																if v698 {
																	v705 = cne_r(v693, v424);
																	v706 = and_r(v692, v705);
																	v707 = any(&v706);
																	if v707 {
																		v710 = fla((fp as u64).wrapping_add(13312), 80);
																		v711 = fla((fp as u64).wrapping_add(15872), 80);
																		v712 = (fp as u64).wrapping_add(15872);
																		v713 = (fp as u64).wrapping_add(46080);
																		ife9c4f19459aa930(cx, fp.wrapping_add(37376), v706, a0, v693, v712.wrapping_sub(v713));
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v706, 80);
																		v718 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v719 = bsl_r(v706, v718, v694);
																		v720 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(37376), v706, v710);
																		(v723, v724, v725, v726, v727) = (v706, 0u32, v695, v696, v697);
																		'l163: loop {
																			'b173: {
																				v728 = any(&v723);
																				if v728 {
																					v737 = clt_r(splat(v724 as u32), v720);
																					v738 = and_r(v723, v737);
																					v739 = any(&v738);
																					if v739 {
																						'b179: {
																							if ((v548 != 0u64)) {
																								{ let b = bits(&v738); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v749 = ieb39edfc00e0012d(cx, fp.wrapping_add(37376), v738, splat64(a0 as u64), v710, splat(v724 as u32));
																							v750 = ceq_r(v749, splat(4294967295u32 as u32));
																							v752 = orr_r(v750, cge_r(v749, v447));
																							v753 = v752;
																							v754 = bic_r(v738, v753);
																							v755 = any(&v754);
																							if v755 {
																								v757 = idbd118cc60e7b784(cx, fp.wrapping_add(37376), v754, a0, v719, v749);
																								v759 = bsl_r(v754, ceq_r(v757, R([vdupq_n_u32(0); 1])), v752);
																								v762 = v759;
																								break 'b185;
																							} else {
																								v762 = v752;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v763 = v762;
																							v764 = bic_r(v738, v763);
																							v765 = any(&v764);
																							if v765 {
																								v767 = i767d57124eb97dcf(cx, fp.wrapping_add(37376), v764, a0, a1, a2, v42, v424, v749);
																								v769 = bsl_r(v764, ceq_r(v767, R([vdupq_n_u32(0); 1])), v762);
																								v772 = v769;
																								break 'b191;
																							} else {
																								v772 = v762;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v773 = v772;
																							v774 = bic_r(v738, v773);
																							v775 = any(&v774);
																							if v775 {
																								v777 = ia1ae3022a8537553(cx, fp.wrapping_add(37376), v774, a0, a1, a2, v42, v749, (-1i64 as i32));
																								v779 = bsl_r(v774, ceq_r(v777, R([vdupq_n_u32(0); 1])), v772);
																								v782 = v779;
																								break 'b197;
																							} else {
																								v782 = v772;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v783 = v782;
																							v784 = and_r(v738, v783);
																							v785 = bic_r(v738, v784);
																							v786 = bic_r(v785, v725);
																							v787 = any(&v786);
																							if v787 {
																								v789 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v786, a0, a1, a2, v749, v459, a4, a5, v726);
																								v790 = bsl_r(v786, v789, v726);
																								if a3 {
																									v799 = bsl_r(v786, v789, v727);
																									v800 = orr_r(v725, v786);
																									(v793, v794, v795) = (v800, v790, v799);
																									break 'b207;
																								} else {
																									(v793, v794, v795) = (v725, v790, v727);
																									break 'b207;
																								}
																							} else {
																								(v793, v794, v795) = (v725, v726, v727);
																								break 'b207;
																							}
																						}
																						v796 = bic_r(v738, v793);
																						v797 = any(&v796);
																						if v797 {
																							v803 = v724.wrapping_add(1u32);
																							(v723, v724, v725, v726, v727) = (v796, v803, v793, v794, v795);
																							continue 'l163;
																						} else {
																							(v730, v731, v732) = (v793, v794, v795);
																							break 'b173;
																						}
																					} else {
																						(v730, v731, v732) = (v725, v726, v727);
																						break 'b173;
																					}
																				} else {
																					(v730, v731, v732) = (v725, v726, v727);
																					break 'b173;
																				}
																			}
																			v733 = bic_r(v706, v730);
																			v734 = bsl_r(v733, v719, v693);
																			(v692, v693, v694, v695, v696, v697) = (v733, v734, v719, v730, v731, v732);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v700 = bic_r(v661, v695);
															v701 = bsl_r(v700, v696, v697);
															v702 = orr_r(v695, v700);
															(v686, v687, v688) = (v702, v696, v701);
															break 'b149;
														}
													} else {
														(v686, v687, v688) = (v648, v580, v647);
														break 'b149;
													}
												}
												v689 = bic_r(v649, v686);
												v690 = any(&v689);
												if v690 {
													(v808, v809, v810, v811, v812) = (v689, 0u32, v686, v687, v688);
													'l162: loop {
														'b170: {
															v813 = any(&v808);
															if v813 {
																v822 = clt_r(splat(v809 as u32), v447);
																v823 = and_r(v808, v822);
																v824 = any(&v823);
																if v824 {
																	'b178: {
																		if ((v548 != 0u64)) {
																			{ let b = bits(&v823); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v834 = i2ae95981e1303843(cx, fp.wrapping_add(37376), v823, a0, v424, v809);
																		v835 = ceq_r(v834, R([vdupq_n_u32(0); 1]));
																		v836 = v835;
																		v837 = bic_r(v823, v836);
																		v838 = any(&v837);
																		if v838 {
																			v840 = i2ae95981e1303843(cx, fp.wrapping_add(37376), v837, a0, v430, v809);
																			v841 = bsl_r(v837, v840, v835);
																			v844 = v841;
																			break 'b184;
																		} else {
																			v844 = v835;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v845 = v844;
																		v846 = bic_r(v823, v845);
																		v847 = any(&v846);
																		if v847 {
																			v849 = i3387d56fb1185f7d(cx, fp.wrapping_add(37376), v846, a0, a1, a2, v42, v424, v809);
																			v851 = bsl_r(v846, ceq_r(v849, R([vdupq_n_u32(0); 1])), v844);
																			v854 = v851;
																			break 'b190;
																		} else {
																			v854 = v844;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v855 = v854;
																		v856 = bic_r(v823, v855);
																		v857 = any(&v856);
																		if v857 {
																			v859 = i856826999eb8bd73(cx, fp.wrapping_add(37376), v856, a0, a1, a2, v42, v809, (-1i64 as i32));
																			v861 = bsl_r(v856, ceq_r(v859, R([vdupq_n_u32(0); 1])), v854);
																			v864 = v861;
																			break 'b196;
																		} else {
																			v864 = v854;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v865 = v864;
																		v866 = and_r(v823, v865);
																		v867 = bic_r(v823, v866);
																		v868 = bic_r(v867, v810);
																		v869 = any(&v868);
																		if v869 {
																			v871 = i1768254718fc8eee(cx, fp.wrapping_add(37376), v868, a0, a1, a2, splat(v809 as u32), v459, a4, a5, v811);
																			v872 = bsl_r(v868, v871, v811);
																			if a3 {
																				v881 = bsl_r(v868, v871, v812);
																				v882 = orr_r(v810, v868);
																				(v875, v876, v877) = (v882, v872, v881);
																				break 'b204;
																			} else {
																				(v875, v876, v877) = (v810, v872, v812);
																				break 'b204;
																			}
																		} else {
																			(v875, v876, v877) = (v810, v811, v812);
																			break 'b204;
																		}
																	}
																	v878 = bic_r(v823, v875);
																	v879 = any(&v878);
																	if v879 {
																		v885 = v809.wrapping_add(1u32);
																		(v808, v809, v810, v811, v812) = (v878, v885, v875, v876, v877);
																		continue 'l162;
																	} else {
																		(v815, v816, v817) = (v875, v876, v877);
																		break 'b170;
																	}
																} else {
																	(v815, v816, v817) = (v810, v811, v812);
																	break 'b170;
																}
															} else {
																(v815, v816, v817) = (v810, v811, v812);
																break 'b170;
															}
														}
														v818 = bic_r(v689, v815);
														v819 = bsl_r(v818, v816, v817);
														v61 = v819;
														break 'b5;
													}
												} else {
													v61 = v688;
													break 'b5;
												}
											}
										} else {
											v61 = v647;
											break 'b5;
										}
									} else {
										v61 = v581;
										break 'b5;
									}
								}
							} else {
								v61 = v478;
								break 'b5;
							}
						} else {
							v61 = v321;
							break 'b5;
						}
					}
				} else {
					v61 = v321;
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38eb2617c2b822c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39037198aaa1e02c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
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
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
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
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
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
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = id8e6cd37c12444da(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392039b1d8e282d3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v93: R<2>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: u32;
	let mut v84: R<1>;
	v2 = k;
	v12 = 0u32;
	v13 = fla((fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(1280)) as *mut u32; let v: R<1> = v15; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((fp as u64).wrapping_add(1536), 4);
				v32 = i47fbb3695130869a(cx, fp.wrapping_add(3072), v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)) as *const u32).add(16 * r)) }]);
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))) }]), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = id3c63ca5a0079aac(cx, fp.wrapping_add(4096), v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = id3c63ca5a0079aac(cx, fp.wrapping_add(4096), v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = id3c63ca5a0079aac(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v93;
	}
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392beee02bd683da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: u32;
	let mut v34: u32;
	let mut v43: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v23 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((a2 < 64u32)) {
			v30 = (((v15.wrapping_add(((v17.wrapping_add(1960u32).wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
			v31 = (v30 as u32);
			v34 = v31;
			break 'b3;
		} else {
			v34 = 255u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v34 != 255u32)) {
			v43 = splat(v34 as u32);
			break 'b6;
		} else {
			v38 = icc820c665532a549(cx, fp.wrapping_add(10240), v0, a0, a1, a2);
			v39 = i31ef6102826fb309(cx, fp.wrapping_add(17920), v0, a0, v23, v38, 2u32);
			v40 = i31ef6102826fb309(cx, fp.wrapping_add(17920), v0, a0, v23, v38, 3u32);
			v41 = i5d172aeb50a981e9(cx, fp.wrapping_add(10240), v0, a0, v19, v21, v39, v40);
			v43 = v41;
			break 'b6;
		}
	}
	return v43;
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i394d4acc05af6ff6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v164: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v189: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v191: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v192: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v297: bool;
	let mut v236: R<1>;
	let mut v244: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v335: R<1>;
	let mut v348: bool;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v410: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v371: bool;
	let mut v411: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v413: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v441: R<1>;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v456: R<2>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<2>;
	let mut v465: u64;
	let mut v470: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v527: R<2>;
	let mut v528: u64;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v473: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v535: u64;
	let mut v536: u64;
	let mut v540: u64;
	let mut v541: u64;
	let mut v555: bool;
	let mut v545: R<2>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v557: R<1>;
	let mut v485: u32;
	let mut v573: R<2>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v587: u32;
	let mut v588: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v589: bool;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v591: R<1>;
	let mut v606: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v615: u64;
	let mut v620: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v623: u32;
	let mut v630: R<1>;
	let mut v631: u32;
	let mut v632: R<2>;
	let mut v628: R<1>;
	let mut v633: bool;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v635: R<2>;
	let mut v656: u32;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v636: R<2>;
	let mut v638: R<1>;
	let mut v653: u32;
	v11 = k;
	v32 = 0u32;
	v33 = 0u64;
	v38 = false;
	v43 = 0u64;
	v45 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v11, v45, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v59 = any(&v47);
		if v59 {
			v62 = cne_r(v48, splat(4294967295u32 as u32));
			v63 = and_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				'b8: {
					v67 = fla((fp as u64).wrapping_add(768), 80);
					v68 = (l64(a0)[first(&v63) & 15] as u64);
					v70 = eq64(a0, splat64(v68 as u64));
					v71 = bic_r(v63, v70);
					v72 = any(&v71);
					if v72 {
						v75 = (fp as u64).wrapping_add(768);
						v76 = (fp as u64).wrapping_add(18432);
						i83ee3fcd87a51726(cx, fp.wrapping_add(9728), v63, a0, v48, v75.wrapping_sub(v76));
						break 'b8;
					} else {
						v80 = (fp as u64).wrapping_add(768);
						v81 = (fp as u64).wrapping_add(18432);
						ife9c4f19459aa930(cx, fp.wrapping_add(9728), v63, v68, v48, v80.wrapping_sub(v81));
						break 'b8;
					}
				}
				v86 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v88 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v90 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v92 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v94 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v96 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v98 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v100 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v102 = cne_r(ld_u8(((fp as u64).wrapping_add(768).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v103 = bsl_w(v63, v86, v49);
				v104 = bsl_w(v63, v88, v50);
				v105 = bsl_w(v63, v90, v51);
				v106 = bsl_r(v63, v92, v52);
				v107 = bsl_r(v63, v94, v53);
				v108 = bsl_r(v63, v96, v54);
				v109 = bsl_r(v63, v98, v55);
				v110 = bsl_r(v63, v100, v56);
				v111 = bsl_r(v63, v102, v57);
				v112 = sub_r(v108, v107);
				cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(768), iota(0), 80), &v63, 80);
				v116 = ceq_r(v112, splat(0u32 as u32));
				v117 = and_r(v63, v116);
				v118 = bic_r(v63, v117);
				v119 = any(&v118);
				if v119 {
					'b15: {
						v121 = v111;
						v122 = and_r(v118, v121);
						v123 = any(&v122);
						if v123 {
							'b16: {
								v126 = add64(a0, splat64(304u64 as u64));
								v127 = lda_u32(v126, v122);
								v129 = cne_r(v127, splat(0u32 as u32));
								v130 = and_r(v122, v129);
								v131 = bic_r(v122, v129);
								v132 = any(&v130);
								if v132 {
									v141 = lda_u64(add64(a0, splat64(280u64 as u64)), v130);
									v149 = lda_u64(add64(v103, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v141, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
									v152 = v149;
									break 'b16;
								} else {
									v152 = splat64(v33 as u64);
									break 'b16;
								}
							}
							v153 = bsl_w(v131, splat64(0u64 as u64), v152);
							v155 = eq64(v153, splat64(0u64 as u64));
							v156 = and_r(v122, v155);
							v158 = bsl_r(v156, add_r(v58, v112), v58);
							v159 = orr_r(v117, v156);
							v160 = bic_r(v122, v159);
							v161 = any(&v160);
							if v161 {
								v164 = lda_u32(add64(v103, splat64(632u64 as u64)), v160);
								v171 = mul64(shr64(add64(add64(v153, mul64(splat64(4u64 as u64), add64(cat_w(v164, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v172 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v160, a0, 0u32);
								v183 = lda_u32(add64(v103, add64(v153, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v172, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v164)), R([vdupq_n_u32(0); 1])))), v160);
								(v186, v187, v188) = (v160, v183, v158);
								'l23: loop {
									'b31: {
										v189 = any(&v186);
										if v189 {
											v195 = cne_r(v187, splat(0u32 as u32));
											v196 = and_r(v186, v195);
											v197 = any(&v196);
											if v197 {
												'b40: {
													v201 = sub_r(add_r(v107, v187), splat(1u32 as u32));
													v202 = lda_u32(v126, v196);
													v203 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v196, a0, v67, v201, v202);
													v204 = ceq_r(v203, splat((0i64 as i32) as u32));
													v205 = v204;
													v206 = and_r(v196, v205);
													v207 = any(&v206);
													if v207 {
														'b42: {
															v210 = fla((fp as u64).wrapping_add(9984), 80);
															cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(768), &v206, 80);
															v212 = add64(a0, splat64(352u64 as u64));
															v213 = lda_u32(v212, v206);
															v214 = cne_r(v213, splat(4294967295u32 as u32));
															v215 = v214;
															v216 = and_r(v206, v215);
															v217 = any(&v216);
															if v217 {
																v226 = lda_u32(v212, v216);
																v227 = i68e35512911ef231(cx, fp.wrapping_add(13312), v216, v210, v201, v226);
																v229 = lda_u64(add64(a0, splat64(360u64 as u64)), v216);
																v231 = bsl_r(v216, ge64s(v227, v229), v214);
																v234 = v231;
																break 'b42;
															} else {
																v234 = v214;
																break 'b42;
															}
														}
														v236 = bsl_r(v206, ceq_r(v234, R([vdupq_n_u32(0); 1])), v204);
														v220 = v236;
														break 'b40;
													} else {
														v220 = v204;
														break 'b40;
													}
												}
												v221 = v220;
												v222 = and_r(v196, v221);
												v224 = bsl_r(v222, add_r(v188, splat(1u32 as u32)), v188);
												if v197 {
													v244 = lda_u32(add64(v103, add64(v171, cat_w(mul_r(splat(4u32 as u32), sub_r(v187, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v196);
													(v186, v187, v188) = (v196, v244, v224);
													continue 'l23;
												} else {
													v191 = v224;
													break 'b31;
												}
											} else {
												v191 = v188;
												break 'b31;
											}
										} else {
											v191 = v188;
											break 'b31;
										}
									}
									v192 = orr_r(v159, v160);
									(v135, v136) = (v192, v191);
									break 'b15;
								}
							} else {
								(v135, v136) = (v159, v158);
								break 'b15;
							}
						} else {
							(v135, v136) = (v117, v58);
							break 'b15;
						}
					}
					v137 = bic_r(v118, v135);
					v138 = any(&v137);
					if v138 {
						'b24: {
							v247 = add64(a0, splat64(304u64 as u64));
							v248 = lda_u32(v247, v137);
							v249 = cne_r(v248, splat(0u32 as u32));
							v250 = v249;
							v251 = and_r(v137, v250);
							v252 = any(&v251);
							if v252 {
								v255 = i3ebf691150abcae3(cx, fp.wrapping_add(9728), v251, a0, v48);
								v257 = bsl_r(v251, ceq_r(v255, R([vdupq_n_u32(0); 1])), v249);
								v260 = v257;
								break 'b24;
							} else {
								v260 = v249;
								break 'b24;
							}
						}
						v261 = v260;
						v262 = and_r(v137, v261);
						v263 = orr_r(v135, v262);
						v264 = bic_r(v137, v263);
						v265 = any(&v264);
						if v265 {
							v267 = i5736da0d989f7eb4(cx, fp.wrapping_add(9728), v264, a0, v67);
							v268 = v267;
							v269 = and_r(v264, v268);
							v270 = add64(a0, splat64(332u64 as u64));
							v271 = lda_u32(v270, v269);
							v272 = add64(a0, splat64(328u64 as u64));
							v273 = lda_u32(v272, v269);
							v276 = bsl_r(v269, add_r(v136, sub_r(v271, v273)), v136);
							v277 = orr_r(v263, v269);
							v278 = bic_r(v264, v277);
							v279 = any(&v278);
							if v279 {
								v282 = lda_u32(v247, v278);
								v284 = ceq_r(v282, splat(0u32 as u32));
								v285 = and_r(v278, v284);
								v287 = bsl_r(v285, add_r(v276, v112), v276);
								v288 = orr_r(v277, v285);
								v289 = bic_r(v278, v288);
								v290 = any(&v289);
								if v290 {
									(v295, v296) = (v289, splat(0u32 as u32));
									'l41: loop {
										'b49: {
											v297 = any(&v295);
											if v297 {
												'b50: {
													v305 = lda_u32(v247, v295);
													v306 = clt_r(v296, v305);
													v308 = and_r(v306, clt_r(v296, v110));
													v309 = v308;
													v310 = and_r(v295, v309);
													v311 = any(&v310);
													if v311 {
														v316 = lda_u8(add64(v104, cat_w(v296, R([vdupq_n_u32(0); 1]))), v310);
														v317 = v316;
														v319 = lda_u64(add64(a0, splat64(280u64 as u64)), v310);
														v326 = bsl_r(v310, ceq_r(v317, and_r((lo::<1, 2>(shrv64(v319, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v296), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v308);
														v329 = v326;
														break 'b50;
													} else {
														v329 = v308;
														break 'b50;
													}
												}
												v330 = v329;
												v331 = and_r(v295, v330);
												v332 = any(&v331);
												if v332 {
													v335 = bsl_r(v331, add_r(v296, splat(1u32 as u32)), v296);
													(v295, v296) = (v331, v335);
													continue 'l41;
												} else {
													break 'b49;
												}
											} else {
												break 'b49;
											}
										}
										'b56: {
											v299 = lda_u32(v247, v289);
											v301 = ceq_r(v296, v299);
											v302 = and_r(v289, v301);
											v303 = any(&v302);
											if v303 {
												(v345, v346, v347) = (v302, v107, v108);
												'l55: loop {
													'b63: {
														v348 = any(&v345);
														if v348 {
															v351 = clt_r(v346, v347);
															v352 = and_r(v345, v351);
															v353 = any(&v352);
															if v353 {
																v357 = R([{ let r = 0usize; vshlq_u32(add_r(v346, v347).0[r], vdupq_n_s32(-1)) }]);
																v358 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v352, a0, v67, v357, v296);
																v360 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v358.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																v361 = and_r(v352, v360);
																v362 = bic_r(v352, v360);
																v364 = bsl_r(v361, add_r(v357, splat(1u32 as u32)), v346);
																v365 = bsl_r(v362, v357, v347);
																(v345, v346, v347) = (v352, v364, v365);
																continue 'l55;
															} else {
																(v368, v369, v370) = (v302, v346, v108);
																break 'b63;
															}
														} else {
															(v368, v369, v370) = (v302, v346, v108);
															break 'b63;
														}
													}
													'l63: loop {
														'b71: {
															v371 = any(&v368);
															if v371 {
																v379 = clt_r(v369, v370);
																v380 = and_r(v368, v379);
																v381 = any(&v380);
																if v381 {
																	v385 = R([{ let r = 0usize; vshlq_u32(add_r(v369, v370).0[r], vdupq_n_s32(-1)) }]);
																	v386 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v380, a0, v67, v385, v296);
																	v388 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v386.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																	v389 = and_r(v380, v388);
																	v390 = bic_r(v380, v388);
																	v392 = bsl_r(v389, add_r(v385, splat(1u32 as u32)), v369);
																	v393 = bsl_r(v390, v385, v370);
																	(v368, v369, v370) = (v380, v392, v393);
																	continue 'l63;
																} else {
																	break 'b71;
																}
															} else {
																break 'b71;
															}
														}
														v375 = bsl_r(v302, add_r(v287, sub_r(v369, v346)), v287);
														v376 = orr_r(v288, v302);
														(v340, v341) = (v376, v375);
														break 'b56;
													}
												}
											} else {
												(v340, v341) = (v288, v287);
												break 'b56;
											}
										}
										v342 = bic_r(v289, v340);
										v343 = any(&v342);
										if v343 {
											v396 = fla((fp as u64).wrapping_add(9728), 80);
											cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
											v398 = fla((fp as u64).wrapping_add(9792), 80);
											v399 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v400 = v399;
											v401 = bic_r(v342, v400);
											v402 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
											v404 = lda_u32(add64(v402, splat64(36u64 as u64)), v401);
											v405 = bsl_r(v401, v404, splat(0u32 as u32));
											(v408, v409, v410) = (v342, 0u32, splat(4294967295u32 as u32));
											'l64: loop {
												'b74: {
													v411 = any(&v408);
													if v411 {
														v415 = clt_r(splat(v409 as u32), v405);
														v418 = and_r(v415, ceq_r(v410, splat(4294967295u32 as u32)));
														v419 = and_r(v408, v418);
														v420 = any(&v419);
														if v420 {
															v423 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v419, v67, v409);
															v425 = lda_u32(add64(v423, splat64(4u64 as u64)), v419);
															v426 = ceq_r(v425, splat(2u32 as u32));
															v427 = v426;
															v428 = and_r(v419, v427);
															v430 = lda_u32(add64(v423, splat64(0u64 as u64)), v428);
															v431 = lda_u32(v247, v428);
															v433 = and_r(v426, cge_r(v430, v431));
															(v436, v437, v438) = (v419, 0u32, v433);
															'l75: loop {
																'b84: {
																	v439 = any(&v436);
																	if v439 {
																		v448 = lda_u32(v247, v436);
																		v451 = and_r(clt_r(splat(v437 as u32), v448), v438);
																		v452 = and_r(v436, v451);
																		v453 = any(&v452);
																		if v453 {
																			v456 = add64(v423, splat64(8u64 as u64));
																			v460 = lda_u16(add64(v456, splat64(((2u32.wrapping_mul(v437) as u64)) as u64)), v452);
																			v461 = v460;
																			v463 = lda_u64(add64(a0, splat64(280u64 as u64)), v452);
																			v465 = (4u32.wrapping_mul(v437) as u64);
																			v470 = bsl_r(v452, ceq_r(v461, and_r((lo::<1, 2>(shr64(v463, (v465 as u32) % 64))), splat(15u32 as u32))), v438);
																			if v453 {
																				v473 = v437.wrapping_add(1u32);
																				(v436, v437, v438) = (v452, v473, v470);
																				continue 'l75;
																			} else {
																				v441 = v470;
																				break 'b84;
																			}
																		} else {
																			v441 = v438;
																			break 'b84;
																		}
																	} else {
																		v441 = v438;
																		break 'b84;
																	}
																}
																'b95: {
																	v443 = ceq_r(v441, R([vdupq_n_u32(0); 1]));
																	v444 = and_r(v419, v443);
																	v445 = bic_r(v419, v444);
																	v446 = any(&v445);
																	if v446 {
																		ibc55280b5356279e(cx, fp.wrapping_add(9728), v445, a0, v423);
																		v477 = lda_u32(v270, v445);
																		v478 = lda_u32(v272, v445);
																		v480 = bsl_r(v445, sub_r(v477, v478), v410);
																		v483 = v480;
																		break 'b95;
																	} else {
																		v483 = v410;
																		break 'b95;
																	}
																}
																if v420 {
																	v485 = v409.wrapping_add(1u32);
																	(v408, v409, v410) = (v419, v485, v483);
																	continue 'l64;
																} else {
																	v413 = v483;
																	break 'b74;
																}
															}
														} else {
															v413 = v410;
															break 'b74;
														}
													} else {
														v413 = v410;
														break 'b74;
													}
												}
												if v343 {
													'b87: {
														v488 = ceq_r(v413, splat(4294967295u32 as u32));
														v489 = v488;
														v490 = and_r(v342, v489);
														v491 = lda_u32(v247, v490);
														v493 = and_r(v488, ceq_r(v491, splat(1u32 as u32)));
														v495 = and_r(v493, ne64(v105, splat64(0u64 as u64)));
														v498 = and_r(v495, cne_r(v106, splat(2u32 as u32)));
														v499 = and_r(v342, v498);
														v500 = any(&v499);
														if v500 {
															v504 = lda_u64(add64(a0, splat64(280u64 as u64)), v499);
															v508 = i6706a8d0c988bf7b(cx, fp.wrapping_add(9728), v499, v105, and_r((lo::<1, 2>(shr64(v504, (0u64 as u32) % 64))), splat(15u32 as u32)));
															v510 = v508;
															v512 = ne64(v510, splat64(0u64 as u64));
															v513 = and_r(v499, v512);
															v514 = any(&v513);
															if v514 {
																'b96: {
																	v527 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v513, a0, 0u32);
																	v528 = (l64(v510)[first(&v513) & 15] as u64);
																	v530 = eq64(v510, splat64(v528 as u64));
																	v531 = bic_r(v513, v530);
																	v532 = any(&v531);
																	if v532 {
																		v535 = (fp as u64).wrapping_add(8192);
																		v536 = (fp as u64).wrapping_add(11264);
																		i92eee3acbb2bf8c7(cx, fp.wrapping_add(9728), v513, v510, v527, v535.wrapping_sub(v536));
																		break 'b96;
																	} else {
																		v540 = (fp as u64).wrapping_add(8192);
																		v541 = (fp as u64).wrapping_add(11264);
																		i57fd8cb2a6bb4c43(cx, fp.wrapping_add(9728), v513, v528, v527, v540.wrapping_sub(v541));
																		break 'b96;
																	}
																}
																v545 = fla((fp as u64).wrapping_add(8196), 8);
																v546 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																v547 = fla((fp as u64).wrapping_add(8192), 8);
																v548 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																v550 = bsl_r(v513, sub_r(v546, v548), v413);
																v517 = v550;
																break 'b87;
															} else {
																v517 = v413;
																break 'b87;
															}
														} else {
															v517 = v413;
															break 'b87;
														}
													}
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
													v519 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v520 = v519;
													v521 = bic_r(v342, v520);
													v522 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v524 = lda_u32(add64(v522, splat64(36u64 as u64)), v521);
													v525 = bsl_r(v521, v524, splat(0u32 as u32));
													(v552, v553, v554) = (v342, 0u32, v517);
													'l94: loop {
														'b103: {
															v555 = any(&v552);
															if v555 {
																v565 = clt_r(splat(v553 as u32), v525);
																v568 = and_r(v565, ceq_r(v554, splat(4294967295u32 as u32)));
																v569 = and_r(v552, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v569, v67, v553);
																	v575 = lda_u32(add64(v573, splat64(4u64 as u64)), v569);
																	v576 = ceq_r(v575, splat(0u32 as u32));
																	v577 = v576;
																	v578 = and_r(v569, v577);
																	v580 = lda_u32(add64(v573, splat64(0u64 as u64)), v578);
																	v581 = lda_u32(v247, v578);
																	v583 = and_r(v576, ceq_r(v580, v581));
																	(v586, v587, v588) = (v569, 0u32, v583);
																	'l104: loop {
																		'b109: {
																			v589 = any(&v586);
																			if v589 {
																				v598 = lda_u32(v247, v586);
																				v601 = and_r(clt_r(splat(v587 as u32), v598), v588);
																				v602 = and_r(v586, v601);
																				v603 = any(&v602);
																				if v603 {
																					v606 = add64(v573, splat64(8u64 as u64));
																					v610 = lda_u16(add64(v606, splat64(((2u32.wrapping_mul(v587) as u64)) as u64)), v602);
																					v611 = v610;
																					v613 = lda_u64(add64(a0, splat64(280u64 as u64)), v602);
																					v615 = (4u32.wrapping_mul(v587) as u64);
																					v620 = bsl_r(v602, ceq_r(v611, and_r((lo::<1, 2>(shr64(v613, (v615 as u32) % 64))), splat(15u32 as u32))), v588);
																					if v603 {
																						v623 = v587.wrapping_add(1u32);
																						(v586, v587, v588) = (v602, v623, v620);
																						continue 'l104;
																					} else {
																						v591 = v620;
																						break 'b109;
																					}
																				} else {
																					v591 = v588;
																					break 'b109;
																				}
																			} else {
																				v591 = v588;
																				break 'b109;
																			}
																		}
																		'b115: {
																			v593 = ceq_r(v591, R([vdupq_n_u32(0); 1]));
																			v594 = and_r(v569, v593);
																			v595 = bic_r(v569, v594);
																			v596 = any(&v595);
																			if v596 {
																				(v630, v631, v632) = (v595, 0u32, splat64(2611923443488327891u64 as u64));
																				'l114: loop {
																					'b122: {
																						v633 = any(&v630);
																						if v633 {
																							v640 = lda_u32(v247, v630);
																							v642 = clt_r(splat(v631 as u32), v640);
																							v643 = and_r(v630, v642);
																							v644 = any(&v643);
																							if v644 {
																								v647 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v643, a0, v631);
																								v649 = ia36bd51a904162b8(cx, fp.wrapping_add(9728), v643, v103, 0u32, v632, v647);
																								v650 = bsl_w(v643, v649, v632);
																								if v644 {
																									v653 = v631.wrapping_add(1u32);
																									(v630, v631, v632) = (v643, v653, v650);
																									continue 'l114;
																								} else {
																									v635 = v650;
																									break 'b122;
																								}
																							} else {
																								v635 = v632;
																								break 'b122;
																							}
																						} else {
																							v635 = v632;
																							break 'b122;
																						}
																					}
																					v636 = ibcbd3c16d4f7898b(cx, fp.wrapping_add(9728), v595, v103, 0u32, v553, v635);
																					v638 = bsl_r(v595, (lo::<1, 2>(v636)), v554);
																					v628 = v638;
																					break 'b115;
																				}
																			} else {
																				v628 = v554;
																				break 'b115;
																			}
																		}
																		if v570 {
																			v656 = v553.wrapping_add(1u32);
																			(v552, v553, v554) = (v569, v656, v628);
																			continue 'l94;
																		} else {
																			v557 = v628;
																			break 'b103;
																		}
																	}
																} else {
																	v557 = v554;
																	break 'b103;
																}
															} else {
																v557 = v554;
																break 'b103;
															}
														}
														v559 = ceq_r(v557, splat(4294967295u32 as u32));
														v560 = bic_r(v342, v559);
														v563 = bsl_r(v342, add_r(v341, bsl_r(v560, v557, v112)), v341);
														(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v563);
														continue 'l1;
													}
												} else {
													(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
													continue 'l1;
												}
											}
										} else {
											(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
											continue 'l1;
										}
									}
								} else {
									(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v287);
									continue 'l1;
								}
							} else {
								(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v276);
								continue 'l1;
							}
						} else {
							(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
							continue 'l1;
						}
					} else {
						(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
						continue 'l1;
					}
				} else {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v58);
					continue 'l1;
				}
			} else {
				return v58;
			}
		} else {
			return v58;
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i394f35d1ca0542d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i8db82a96d881f4f6(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395af60ea4b35964(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i2086c84b783bc46a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i72a9fac2c2b46659(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39a75eb41d0a554b(cx: Cx) {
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
	id3cb48769f2f94f7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_segments`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39cdc4e433e2e718(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v136: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32_o(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32_o(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32_o(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v29);
			v45 = i448fd235fd1cece9(cx, fp.wrapping_add(10752), v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32_o(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v94);
									v115 = i448fd235fd1cece9(cx, fp.wrapping_add(10752), v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v100);
						v129 = ib01273b6f1bc5b3b(cx, fp.wrapping_add(10752), v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v136 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v132, v136, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r])) }]);
				v78 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r])) }]);
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v139 = lda_u64(a1, v81);
					{ let mut b = bits(&v81); if b != 0 { let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v144 = lda_u64(a1, v66);
			v146 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v150 = add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v151 = v77;
			v152 = bic_r(v66, v151);
			v153 = v78;
			v154 = bic_r(v152, v153);
			sta_u32_o(v150, v66, bsl_r(v152, bsl_r(v154, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d6aae5bdb6e912(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i922f5364bad5fde4(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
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

