//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15f1b2760d79a584(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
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
		v42 = i66bf22d8191d49a1(cx, fp.wrapping_add(37376), v3, v33, v41);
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
						v76 = i741d2046e89f980d(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = i136a5158ff019922(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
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
									v103 = ibb64bfd190fd5795(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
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
										i74545e635a39fc7e(cx, fp.wrapping_add(46592), v139, a0, v121, v155.wrapping_sub(v156));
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
								v145 = i136a5158ff019922(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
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
							iae40b4611f985992(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76, v180.wrapping_sub(v181));
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v128, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v178, v42, v145);
							v186 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v128, v178);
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
															v224 = ie1cc73ac0cce6eaf(cx, fp.wrapping_add(37376), v213, a0, v121, v189);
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
													v232 = i1cfb8ba5e6d87154(cx, fp.wrapping_add(37376), v221, a0, a1, a2, v42, v76, v189);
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
																v254 = i2cc8079d93f80c7b(cx, fp.wrapping_add(37376), v250, a0, v33, v77, v42, v145, v76, v189, v177);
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
															v267 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v264, a0, a1, a2, v189, splat((1i64 as i32) as u32), a4, a5, v191);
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
												v275 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v245, v178);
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
											v285 = ifaa9766070cdaab6(cx, fp.wrapping_add(37376), v280, a0, a1, a2, v145, a3, a4, a5, v196);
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
					v294 = iad53dd0d90417a96(cx, fp.wrapping_add(37376), v88, v33, v293, v42);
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
						v310 = if04048f01abe6001(cx, fp.wrapping_add(37376), v297, v293, v294);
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
							v336 = i6c2029adf23c09f0(cx, fp.wrapping_add(45568), v316, a0, v335);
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
												v359 = i103b8b3bce299b15(cx, fp.wrapping_add(37376), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i8e0a2f35b434cb90(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, a2, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v372, a0, a1, a2, v340, v382, a4, a5, v342);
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
									i74545e635a39fc7e(cx, fp.wrapping_add(46592), v433, a0, v424, v438.wrapping_sub(v439));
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
								v456 = ib7b1c826b3710a04(cx, fp.wrapping_add(37376), v323, a0, a1);
								v457 = v455;
								v458 = i37c3515f4e7b9fd1(cx, fp.wrapping_add(37376), v323, v293, v457, v456);
								v459 = sub_r(R([vdupq_n_u32(0); 1]), v457);
								v460 = i37c3515f4e7b9fd1(cx, fp.wrapping_add(37376), v323, v293, v459, v456);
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
										ia4566d0e3873dd41(cx, fp.wrapping_add(37376), v472, a0, v424, v484.wrapping_sub(v485));
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v472, 368);
										v489 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v472, v482);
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
															v512 = i1cfb8ba5e6d87154(cx, fp.wrapping_add(37376), v508, a0, a1, a2, v42, v424, v493);
															v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
															v514 = v513;
															v515 = bic_r(v508, v514);
															v516 = any(&v515);
															if v516 {
																v519 = i74fa7229aeac08a7(cx, fp.wrapping_add(37376), v515, a0, a1, a2, v42, v493, (-1i64 as i32));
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
																v531 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v528, a0, a1, a2, v493, v459, a4, a5, v495);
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
															v545 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v538, v482);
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
									v548 = i103b8b3bce299b15(cx, fp.wrapping_add(37376), v479, a0);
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
											i74545e635a39fc7e(cx, fp.wrapping_add(46592), v555, a0, v430, v563.wrapping_sub(v564));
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
													v598 = ie1cc73ac0cce6eaf(cx, fp.wrapping_add(37376), v587, a0, v430, v573);
													v599 = ceq_r(v598, R([vdupq_n_u32(0); 1]));
													v600 = v599;
													v601 = bic_r(v587, v600);
													v602 = any(&v601);
													if v602 {
														v604 = i1cfb8ba5e6d87154(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v42, v430, v573);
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
														v614 = i74fa7229aeac08a7(cx, fp.wrapping_add(37376), v611, a0, a1, a2, v42, v573, (1i64 as i32));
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
														v626 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v623, a0, a1, a2, v573, v457, a4, a5, v575);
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
															i74545e635a39fc7e(cx, fp.wrapping_add(37376), v668, a0, v656, v673.wrapping_sub(v674));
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
																		i74545e635a39fc7e(cx, fp.wrapping_add(37376), v706, a0, v693, v712.wrapping_sub(v713));
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v706, 80);
																		v718 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v719 = bsl_r(v706, v718, v694);
																		v720 = i13888049e247ea3d(cx, fp.wrapping_add(37376), v706, v710);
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
																							v749 = i9c444ac7aed260b4(cx, fp.wrapping_add(37376), v738, splat64(a0 as u64), v710, splat(v724 as u32));
																							v750 = ceq_r(v749, splat(4294967295u32 as u32));
																							v752 = orr_r(v750, cge_r(v749, v447));
																							v753 = v752;
																							v754 = bic_r(v738, v753);
																							v755 = any(&v754);
																							if v755 {
																								v757 = ie1cc73ac0cce6eaf(cx, fp.wrapping_add(37376), v754, a0, v719, v749);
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
																								v767 = i1cfb8ba5e6d87154(cx, fp.wrapping_add(37376), v764, a0, a1, a2, v42, v424, v749);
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
																								v777 = i74fa7229aeac08a7(cx, fp.wrapping_add(37376), v774, a0, a1, a2, v42, v749, (-1i64 as i32));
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
																								v789 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v786, a0, a1, a2, v749, v459, a4, a5, v726);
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
																		v834 = ia4fb51f66cb67dbc(cx, fp.wrapping_add(37376), v823, a0, v424, v809);
																		v835 = ceq_r(v834, R([vdupq_n_u32(0); 1]));
																		v836 = v835;
																		v837 = bic_r(v823, v836);
																		v838 = any(&v837);
																		if v838 {
																			v840 = ia4fb51f66cb67dbc(cx, fp.wrapping_add(37376), v837, a0, v430, v809);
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
																			v849 = i1c98c2903a0f3cb4(cx, fp.wrapping_add(37376), v846, a0, a1, a2, v42, v424, v809);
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
																			v859 = id5367464cbf6b3b3(cx, fp.wrapping_add(37376), v856, a0, a1, a2, v42, v809, (-1i64 as i32));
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
																			v871 = iff525950b18c3dde(cx, fp.wrapping_add(37376), v868, a0, a1, a2, splat(v809 as u32), v459, a4, a5, v811);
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

/// `k0_regex`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1600e6ff1bb4d25a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v68: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: i64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: i64;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: u64;
	let mut v122: i64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: i64;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: i64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v188: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v279: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v232: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v269: i64;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: i64;
	let mut v274: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = if09143b51b7966d8(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
		v32 = cne_r(v30, splat(4294967295u32 as u32));
		v33 = and_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v36 = a0.wrapping_add(8u64);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v38 = a0.wrapping_add(40u64);
			v39 = (((v36 as u64)) as *const u64).read_unaligned();
			v40 = ie5a3c5463386e54b(cx, fp.wrapping_add(7680), v33, v37, v38, v39, v30);
			(v64, v65, v66, v67) = (v33, v40, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v68 = any(&v64);
				if v68 {
					v71 = cne_r(v65, splat(4294967295u32 as u32));
					v72 = and_r(v64, v71);
					v73 = any(&v72);
					if v73 {
						v76 = i5f38ff0823a771e4(cx, fp.wrapping_add(6656), v72, a0, v65);
						v77 = v76;
						v78 = and_r(v72, v77);
						v80 = ceq_r(v66, splat(0u32 as u32));
						v81 = and_r(v78, v80);
						v82 = bsl_r(v81, v65, v67);
						v84 = bsl_r(v78, add_r(v66, splat(1u32 as u32)), v66);
						if v73 {
							v87 = ic7cffc1bc0392afa(cx, fp.wrapping_add(6656), v72, a0, v30, v65);
							(v64, v65, v66, v67) = (v72, v87, v84, v82);
							continue 'l3;
						} else {
							(v43, v44) = (v84, v82);
							break 'b4;
						}
					} else {
						(v43, v44) = (v66, v67);
						break 'b4;
					}
				} else {
					(v43, v44) = (v66, v67);
					break 'b4;
				}
			}
		} else {
			(v43, v44) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v45 = ne64(a5, splat64((0i64 as i64) as u64));
		v46 = v45;
		v47 = and_r(v2, v46);
		v49 = (((base_on(&v47, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v50 = eq64(a5, splat64(v49 as u64));
		v51 = v50;
		v52 = bic_r(v47, v51);
		v53 = a0.wrapping_add(256u64);
		v54 = (((base_on(&v52, (v53 as u64)) as u64)) as *const i64).read_unaligned();
		v55 = eq64(a5, splat64(v54 as u64));
		v60 = and_r(v45, orr_r(v50, and_r(v55, ceq_r(v43, splat(3u32 as u32)))));
		v61 = and_r(v2, v60);
		v62 = any(&v61);
		if v62 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v61)] as u32));
			(v93, v94) = (v61, 19u32);
			break 'b11;
		} else {
			(v93, v94) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v95 = bic_r(v2, v93);
		v96 = any(&v95);
		if v96 {
			'b19: {
				v98 = ceq_r(v44, splat(4294967295u32 as u32));
				v99 = v98;
				v100 = bic_r(v95, v99);
				v101 = any(&v100);
				if v101 {
					v106 = fla((fp as u64).wrapping_add(3072), 24);
					v107 = i7272dee86f3d45d9(cx, fp.wrapping_add(6656), v100, splat64(a0 as u64), v44, v106);
					v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 1])), v98);
					v112 = v109;
					break 'b19;
				} else {
					v112 = v98;
					break 'b19;
				}
			}
			v113 = v112;
			v114 = and_r(v95, v113);
			v115 = bsl_r(v114, splat(4294967295u32 as u32), splat(v94 as u32));
			v116 = orr_r(v93, v114);
			v117 = bic_r(v95, v116);
			v118 = any(&v117);
			if v118 {
				'b24: {
					v120 = and_r(v117, v46);
					v121 = a0.wrapping_add(248u64);
					v122 = (((base_on(&v120, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v123 = eq64(a5, splat64(v122 as u64));
					v124 = v123;
					v125 = bic_r(v120, v124);
					v126 = (((base_on(&v125, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v129 = and_r(v45, orr_r(v123, eq64(a5, splat64(v126 as u64))));
					v130 = v129;
					v131 = and_r(v117, v130);
					v132 = any(&v131);
					if v132 {
						v135 = fla((fp as u64).wrapping_add(3072), 24);
						v136 = i6a0530366d567275(cx, fp.wrapping_add(6656), v131, v135);
						v137 = bsl_r(v131, v136, v129);
						v140 = v137;
						break 'b24;
					} else {
						v140 = v129;
						break 'b24;
					}
				}
				'b27: {
					v141 = v140;
					v142 = and_r(v117, v141);
					v143 = any(&v142);
					if v143 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v142)] as u32));
						v146 = bsl_r(v142, splat(20u32 as u32), v115);
						v147 = orr_r(v116, v142);
						(v150, v151) = (v147, v146);
						break 'b27;
					} else {
						(v150, v151) = (v116, v115);
						break 'b27;
					}
				}
				v152 = bic_r(v117, v150);
				v153 = any(&v152);
				if v153 {
					v155 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
					v157 = orr_r(v155, eq64(a5, splat64((0i64 as i64) as u64)));
					v158 = v157;
					v159 = bic_r(v152, v158);
					v160 = (((base_on(&v159, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v161 = ne64(a5, splat64(v160 as u64));
					v162 = v161;
					v163 = and_r(v159, v162);
					v164 = (((base_on(&v163, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v168 = orr_r(v157, and_r(v161, ne64(a5, splat64(v164 as u64))));
					v169 = and_r(v152, v168);
					v170 = bsl_r(v169, splat(4294967295u32 as u32), v151);
					v171 = orr_r(v150, v169);
					v172 = bic_r(v152, v171);
					v173 = any(&v172);
					if v173 {
						v176 = a0.wrapping_add(8u64);
						v177 = (((v176 as u64)) as *const u64).read_unaligned();
						v178 = a0.wrapping_add(40u64);
						v179 = (((v176 as u64)) as *const u64).read_unaligned();
						v180 = iaf7bd6b79040a85a(cx, fp.wrapping_add(6656), v172, v177, v178, v179, a2);
						v181 = add_r(a2, splat(1u32 as u32));
						(v184, v185) = (v172, v181);
						'l32: loop {
							'b37: {
								v186 = any(&v184);
								if v186 {
									v191 = clt_r(v185, v180);
									v192 = and_r(v184, v191);
									v193 = any(&v192);
									if v193 {
										'b42: {
											v196 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7680), v192, a0, v185);
											v199 = cne_r(and_r(v196, splat(65535u32 as u32)), splat(42u32 as u32));
											v200 = and_r(v192, v199);
											v201 = bic_r(v192, v200);
											v202 = bic_r(v201, v171);
											v203 = any(&v202);
											if v203 {
												v206 = fla((fp as u64).wrapping_add(3072), 24);
												v207 = fla((fp as u64).wrapping_add(4608), 24);
												v208 = (fp as u64).wrapping_add(4608);
												v209 = (fp as u64).wrapping_add(8192);
												i233f28a619269064(cx, fp.wrapping_add(6656), v202, a0, v185, v208.wrapping_sub(v209));
												v212 = ia2aca6876f86e59c(cx, fp.wrapping_add(6656), v202, v206, v207);
												v214 = ceq_r(v212, splat(4294967295u32 as u32));
												v215 = and_r(v202, v214);
												v216 = orr_r(v200, v215);
												v217 = bic_r(v202, v216);
												v218 = bic_r(v217, v171);
												v219 = any(&v218);
												if v219 {
													(v227, v228, v229) = (v218, v181, splat(if false { u32::MAX } else { 0 }));
													'l43: loop {
														'b50: {
															v230 = any(&v227);
															if v230 {
																v238 = clt_r(v228, v185);
																v241 = and_r(v238, ceq_r(v229, R([vdupq_n_u32(0); 1])));
																v242 = and_r(v227, v241);
																v243 = any(&v242);
																if v243 {
																	'b55: {
																		v246 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7680), v242, a0, v228);
																		v248 = ceq_r(and_r(v246, splat(65535u32 as u32)), splat(42u32 as u32));
																		v249 = v248;
																		v250 = and_r(v242, v249);
																		v251 = any(&v250);
																		if v251 {
																			v254 = iaa64c152b94178e4(cx, fp.wrapping_add(6656), v250, a0, v228);
																			v255 = iaa64c152b94178e4(cx, fp.wrapping_add(6656), v250, a0, v185);
																			v257 = bsl_r(v250, eq64(v254, v255), v248);
																			v260 = v257;
																			break 'b55;
																		} else {
																			v260 = v248;
																			break 'b55;
																		}
																	}
																	v261 = bsl_r(v242, v260, v229);
																	v262 = bic_r(v242, v171);
																	v263 = any(&v262);
																	if v263 {
																		v265 = add_r(v228, splat(1u32 as u32));
																		(v227, v228, v229) = (v262, v265, v261);
																		continue 'l43;
																	} else {
																		v232 = v261;
																		break 'b50;
																	}
																} else {
																	v232 = v229;
																	break 'b50;
																}
															} else {
																v232 = v229;
																break 'b50;
															}
														}
														v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
														v235 = and_r(v218, v234);
														v236 = any(&v235);
														if v236 {
															v269 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
															v270 = cat_w(a2, R([vdupq_n_u32(0); 1]));
															v271 = sx64(a3);
															v272 = ((-1i64 as i32) as i64);
															v274 = cat_w(add_r(v43, v212), R([vdupq_n_u32(0); 1]));
															i5efd22c8d47d109c(cx, fp.wrapping_add(6656), v235, a1, 2u32, splat64(v269 as u64), v270, v271, splat64(v272 as u64), v274, cat_w(v185, R([vdupq_n_u32(0); 1])));
															break 'b42;
														} else {
															break 'b42;
														}
													}
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										}
										v222 = bic_r(v192, v171);
										v223 = any(&v222);
										if v223 {
											v279 = add_r(v185, splat(1u32 as u32));
											(v184, v185) = (v222, v279);
											continue 'l32;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v188 = bsl_r(v172, splat(4294967295u32 as u32), v170);
							v104 = v188;
							break 'b18;
						}
					} else {
						v104 = v170;
						break 'b18;
					}
				} else {
					v104 = v151;
					break 'b18;
				}
			} else {
				v104 = v115;
				break 'b18;
			}
		} else {
			v104 = splat(v94 as u32);
			break 'b18;
		}
	}
	return v104;
}

/// `po_close`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1602b614d9b436bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v157: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v155: R<1>;
	v4 = k;
	v162 = fla((fp as u64).wrapping_add(0), 4);
	v163 = (fp as u64).wrapping_add(0);
	v164 = a2.wrapping_sub(v163);
	v165 = add64(v162, splat64(v164 as u64));
	v166 = fla((fp as u64).wrapping_add(0), 4);
	v167 = (fp as u64).wrapping_add(0);
	v168 = a3.wrapping_sub(v167);
	v169 = add64(v166, splat64(v168 as u64));
	v170 = fla((fp as u64).wrapping_add(0), 4);
	v171 = (fp as u64).wrapping_add(0);
	v172 = a4.wrapping_sub(v171);
	v173 = add64(v170, splat64(v172 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v73 = ic1da5be53c75b76a(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(8 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i1c5220952255195e(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v104 = fla((fp as u64).wrapping_add(10496), 48);
									i4b0ecbcbf90b27de(cx, fp.wrapping_add(27136), v100, a0, a1, splat(v29 as u32), v103, v104);
									v107 = ld_u64(((fp as u64).wrapping_add(10496).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v110 = bsl_w(v100, v107, v31);
									v111 = bsl_r(v100, v109, v32);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v100, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v33);
									v116 = orr_r(v30, v114);
									v117 = bic_r(v100, v98);
									v118 = bic_r(v117, v116);
									v119 = any(&v118);
									if v119 {
										'b24: {
											v122 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v123 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v124 = i786e2f3e8e17a311(cx, fp.wrapping_add(14336), v118, v104, v122, v123);
											{ let v: R<2> = v124; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
											v126 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v127 = ge64(splat64(4294967295u64 as u64), v126);
											v130 = and_r(v127, ge64(splat64(4294967295u64 as u64), v110));
											v131 = and_r(v118, v130);
											v133 = shr64(mul64(v126, v110), (16u64 as u32) % 64);
											v134 = bic_r(v118, v98);
											v135 = bic_r(v134, v131);
											v136 = any(&v135);
											if v136 {
												v140 = ge64(v126, v110);
												v141 = bic_r(v135, v140);
												v142 = bsl_w(v141, v110, v126);
												v143 = bsl_w(v141, v126, v110);
												v145 = ia85e6cf51a4b2785(cx, fp.wrapping_add(15872), v135, shr64(v142, (16u64 as u32) % 64), v143);
												v146 = bsl_w(v135, v145, v133);
												v149 = v146;
												break 'b24;
											} else {
												v149 = v133;
												break 'b24;
											}
										}
										{ let v: R<2> = v149; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v151 = 1u64.wrapping_shl(v60 as u32);
										v152 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v152, splat64(v151 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v155 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v155);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v157 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v157, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `made_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i166ce5a3957c434d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v3 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), a2));
		v15 = add_r(v14, splat(8u32 as u32));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v15), 1);
		v19 = add_r(v14, splat(12u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
		v24 = ceq_r(v18, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(328u32 as u32), v18);
			v30 = add_r(v29, v22);
			v31 = fla((fp as u64).wrapping_add(3840), 24);
			zrob((fp as u64).wrapping_add(3840), &v26, 24);
			stj_u64(v26, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3840)).wrapping_add(j as u64 * 24)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(3848), 24);
			stj_u32(v26, v29, |j| (((fp as u64).wrapping_add(3848)).wrapping_add(j as u64 * 24)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(3852), 24);
			stj_u32(v26, v30, |j| (((fp as u64).wrapping_add(3852)).wrapping_add(j as u64 * 24)) as *mut u8);
			v38 = fla((fp as u64).wrapping_add(3856), 24);
			stj_u8(v26, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(3856)).wrapping_add(j as u64 * 24)) as *mut u8);
			v40 = fla((fp as u64).wrapping_add(4608), 4);
			v42 = fla((fp as u64).wrapping_add(1792), 4);
			cpy(l64(a3), at((fp as u64).wrapping_add(3840), iota(0), 24), &v26, 24);
			v45 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v48;
}

/// `ch_kderived`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1702ed2257ec142d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v10 = cne_r(a2, splat(4294967295u32 as u32));
		v13 = and_r(v10, clt_r(a3, splat(64u32 as u32)));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = add_r(add_r(a2, splat(2712u32 as u32)), a3);
		v20 = ldg_u8_o(base_on(&v14, 0u64.wrapping_add((a1 as u64))), ix_on(v14, v17), 1);
		v23 = and_r(cne_r(v20, splat(0u32 as u32)), splat(1));
		v24 = any(&v15);
		if v24 {
			v26 = i4da80409901c91b8(cx, fp.wrapping_add(8704), v15, a0, a4);
			v28 = bsl_r(v15, and_r(v26, splat(1)), v23);
			v31 = v28;
			break 'b3;
		} else {
			v31 = v23;
			break 'b3;
		}
	}
	return cne_r(v31, R([vdupq_n_u32(0); 1]));
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1718a9c1806b8f6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v18 = i03b0c6e547881bbf(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i376b86c8daa33700(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 32);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v30 = add64(v27, splat64(v29 as u64));
					v32 = i376b86c8daa33700(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					stj_u64(v1, v32, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v29 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 12);
				v44 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v42 as u32), v27, v43);
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v60 = i6c2029adf23c09f0(cx, fp.wrapping_add(9216), v48, a0, v59);
					v61 = fla((fp as u64).wrapping_add(8196), 12);
					v62 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i175e70350fa30a40(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32_o(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i2eaddde1c9e7a1e4(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `sk_group_steps`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1789a42b3611da7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<1>, a6: u32, a7: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v52: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v57: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v114: R<1>;
	let mut v83: R<1>;
	let mut v74: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v87: R<2>;
	let mut v93: bool;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v95: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v143: u32;
	let mut v109: R<2>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v21.0[r], v24.0[r]) }]);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = cne_r(v30, splat(0u32 as u32));
					v32 = v31;
					v33 = bic_r(v3, v32);
					v35 = bsl_r(v33, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v36 = (fp as u64).wrapping_add(3072);
					v37 = (fp as u64).wrapping_add(8704);
					id8ceff9b82f0a04b(cx, fp.wrapping_add(5120), v3, v35, a5, a6, a7, v36.wrapping_sub(v37));
					v40 = fla((fp as u64).wrapping_add(3072), 8);
					v41 = ld_u32(((fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v43 = cne_r(v41, splat(0u32 as u32));
					v44 = and_r(v3, v43);
					v45 = bic_r(v3, v43);
					v46 = ld_u32(((fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v48 = bsl_r(v45, v19, sub_r(v46, splat(1u32 as u32)));
					v49 = and_r(v3, v32);
					v50 = any(&v49);
					if v50 {
						v57 = cat_w(sub_r(v21, v48), R([vdupq_n_u32(0); 1]));
						(v68, v69, v70) = (v49, v57, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v71 = any(&v68);
								if v71 {
									v77 = ge64(v69, splat64(128u64 as u64));
									v78 = and_r(v68, v77);
									v79 = any(&v78);
									if v79 {
										v83 = bsl_r(v78, add_r(v70, splat(1u32 as u32)), v70);
										if v79 {
											v87 = bsl_w(v78, shr64(v69, (7u64 as u32) % 64), v69);
											(v68, v69, v70) = (v78, v87, v83);
											continue 'l7;
										} else {
											v73 = v83;
											break 'b15;
										}
									} else {
										v73 = v70;
										break 'b15;
									}
								} else {
									v73 = v70;
									break 'b15;
								}
							}
							v74 = cat_w(v30, R([vdupq_n_u32(0); 1]));
							(v90, v91, v92) = (v49, v74, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v93 = any(&v90);
									if v93 {
										v99 = ge64(v91, splat64(128u64 as u64));
										v100 = and_r(v90, v99);
										v101 = any(&v100);
										if v101 {
											v105 = bsl_r(v100, add_r(v92, splat(1u32 as u32)), v92);
											if v101 {
												v109 = bsl_w(v100, shr64(v91, (7u64 as u32) % 64), v91);
												(v90, v91, v92) = (v100, v109, v105);
												continue 'l19;
											} else {
												v95 = v105;
												break 'b27;
											}
										} else {
											v95 = v92;
											break 'b27;
										}
									} else {
										v95 = v92;
										break 'b27;
									}
								}
								v96 = add_r(v73, v95);
								v60 = v96;
								break 'b8;
							}
						}
					} else {
						v60 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v61 = bsl_r(v33, splat(0u32 as u32), v60);
					v62 = (fp as u64).wrapping_add(3840);
					v63 = (fp as u64).wrapping_add(8192);
					icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v3, v61, a5, a6, a7, v62.wrapping_sub(v63));
					v66 = (a2 != 0u64);
					if v66 {
						v114 = v31;
						break 'b16;
					} else {
						v114 = splat(if v66 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v115 = v114;
					v116 = and_r(v3, v115);
					v117 = any(&v116);
					if v117 {
						v119 = add_r(splat(a3 as u32), v20);
						v120 = fla((fp as u64).wrapping_add(3840), 8);
						v121 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v122 = add_r(v119, v121);
						v125 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v116, a2, v122, cat_w(sub_r(v21, v48), R([vdupq_n_u32(0); 1])));
						v127 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v116, a2, v125, cat_w(v30, R([vdupq_n_u32(0); 1])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v130 = fla((fp as u64).wrapping_add(3844), 8);
				v131 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v132 = add_r(v20, v131);
				v133 = fla((fp as u64).wrapping_add(3076), 8);
				v134 = ld_u32(((fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v136 = cne_r(v134, splat(0u32 as u32));
				v137 = and_r(v3, v136);
				v138 = ld_u32(((fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v140 = bsl_r(v137, sub_r(v138, splat(1u32 as u32)), v19);
				v141 = any(&v3);
				if v141 {
					v143 = v18.wrapping_add(a6);
					if v141 {
						if ((v143 < a1)) {
							(v18, v19, v20) = (v143, v140, v132);
							continue 'l3;
						} else {
							v52 = v132;
							break 'b4;
						}
					} else {
						v52 = v132;
						break 'b4;
					}
				} else {
					v52 = v132;
					break 'b4;
				}
			}
		} else {
			v52 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v52;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17a1e2434edb61cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v26: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = fla((fp as u64).wrapping_add(19968), 368);
			v19 = (fp as u64).wrapping_add(19968);
			v20 = (fp as u64).wrapping_add(63488);
			i5ef533751258b67e(cx, fp.wrapping_add(32768), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v24 = i8af6f65f4756175c(cx, fp.wrapping_add(32768), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = i4145d414ea34cd4f(cx, fp.wrapping_add(32768), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i4145d414ea34cd4f(cx, fp.wrapping_add(32768), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
								v48 = bsl_r(v42, eq64(v46, a4), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = i8af6f65f4756175c(cx, fp.wrapping_add(32768), v35, v17);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17c039e9b66e4d3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v43: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v41: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		i1a24eaf414c40895(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v3, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v43 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v36 = (((v27 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v41 = v38.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d6349f83e61d62(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d8d7660668804c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v5 = icf407f187bdb1c6c(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			if9fb45c3361d9b6d(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 7] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = i564fff0abb588b69(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1808618e1171e491(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180ea453fcc1b09f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v110: u64;
	let mut v115: u32;
	let mut v118: u32;
	let mut v120: bool;
	let mut v122: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: u64;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<2>;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i3da52405010071fc(cx, fp.wrapping_add(18944), v2, a0, v23);
	v25 = fla((fp as u64).wrapping_add(6912), 144);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	if9fb45c3361d9b6d(cx, fp.wrapping_add(18944), v2, a0, v27, v28.wrapping_sub(v29));
	v32 = fla((fp as u64).wrapping_add(11520), 80);
	v33 = (l64(v32)[first(&v2) & 7] as u64);
	core::ptr::copy((v33 as u64) as *const u8, (v28 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v28 as u64); 8], &v2, 80);
	v36 = fla((fp as u64).wrapping_add(7008), 144);
	v37 = (fp as u64).wrapping_add(6152);
	v38 = (((v37 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v38 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v41 = 0u32;
	'l1: loop {
		'b4: {
			v42 = add64(v25, splat64(80u64 as u64));
			v44 = ((v41 as u64)).wrapping_mul(4u64);
			v45 = add64(v42, splat64(v44 as u64));
			v46 = (((v37 as u64)) as *const u32).read_unaligned();
			if ((v41 < v46)) {
				v110 = (((v20 as u64)) as *const u64).read_unaligned();
				v115 = (((v110.wrapping_shr(((16u32.wrapping_mul(v41) as u64)) as u32) as u32)) & 65535u32);
				v118 = v115;
				break 'b4;
			} else {
				v118 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v118 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v44 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v120 = any(&v2);
			if v120 {
				v122 = v41.wrapping_add(1u32);
				if v120 {
					if ((v122 < 4u32)) {
						v41 = v122;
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
		v49 = fla((fp as u64).wrapping_add(7016), 144);
		v50 = (fp as u64).wrapping_add(6156);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v51 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(7048), 144);
		v54 = (((v50 as u64)) as *const u32).read_unaligned();
		v55 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v57 = fla((fp as u64).wrapping_add(19552), 104);
		v58 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v59 = add64(v55, splat64(80u64 as u64));
		v60 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v61 = i07e1feea40fd57a3(cx, fp.wrapping_add(23552), v2, v24, splat(v54 as u32), v60, v59);
		stj_u8(v2, and_r(cne_r(v61, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v64 = fla((fp as u64).wrapping_add(7020), 144);
		v65 = fla((fp as u64).wrapping_add(6960), 144);
		v66 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v67 = fla((fp as u64).wrapping_add(6956), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v66, v68), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(7024), 144);
		v72 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v72, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v77 = fla((fp as u64).wrapping_add(7028), 144);
		v79 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v79 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7032), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v84, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v87 = fla((fp as u64).wrapping_add(7036), 144);
		v88 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v89 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v91 = add_r(mul_r(splat(4u32 as u32), v89), splat(7u32 as u32));
		stj_u32(v2, add_r(v88, and_r(v91, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v96 = fla((fp as u64).wrapping_add(7040), 144);
		v97 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v98 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v97, mul_r(splat(8u32 as u32), v98)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(7044), 144);
		v103 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v103, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v106 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i182ec8666a6bef86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v120: R<1>;
	'b5: {
		v8 = k;
		v23 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))) }]);
		v24 = i51a5faa10482f3c5(cx, fp.wrapping_add(3584), v8, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i6c8307ce4e80357b(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i254147a8e8173894(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 2u32, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
						v43 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i0d4feb2425b5f3cc(cx, fp.wrapping_add(3584), v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

