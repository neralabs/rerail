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
pub(super) unsafe fn i6d1964bc5e2f295a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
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
						v76 = i17db41554e1bf16f(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = i8de5b872963b02e8(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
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
									v103 = ieb7bb1a092f0a4b0(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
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
										v155 = (fp as u64).wrapping_add(43264);
										v156 = (fp as u64).wrapping_add(55296);
										i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v139, a0, v121, v155.wrapping_sub(v156));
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
								v145 = i8de5b872963b02e8(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v164 = (((v66 as u64)) as *const u32).read_unaligned();
									v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), a1), splat(2u32 as u32))));
									v171 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v168), 1);
									v174 = bsl_r(v151, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v171.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v149);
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
							id20bf6306b7b4077(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76, v180.wrapping_sub(v181));
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v128, 368);
							ia58b524e4b8d518a(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v178, v42, v145);
							v186 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v128, v178);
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
															v224 = i2f85c897948dcc26(cx, fp.wrapping_add(37376), v213, a0, v121, v189);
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
													v232 = i0a504a3abd86ada1(cx, fp.wrapping_add(37376), v221, a0, a1, a2, v42, v76, v189);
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
																v254 = ibce0285cdaf9f13c(cx, fp.wrapping_add(37376), v250, a0, v33, v77, v42, v145, v76, v189, v177);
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
												v275 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v245, v178);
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
											v285 = i6b4b46fea3a3983d(cx, fp.wrapping_add(37376), v280, a0, a1, a2, v145, a3, a4, a5, v196);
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
					v294 = i199fc06f841c2929(cx, fp.wrapping_add(37376), v88, v33, v293, v42);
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
							v335 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v328 as u64))) as *const u32, v331.0[r], v316.0[r])));
							v336 = ic40392be0397b996(cx, fp.wrapping_add(45568), v316, a0, v335);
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
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i1ec232f3b9dd5265(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, a2, v336, v340);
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
									i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v433, a0, v424, v438.wrapping_sub(v439));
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
								v452 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v448.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v453 = bic_r(v323, v452);
								v455 = bsl_r(v453, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v456 = ie9f16dfec087d74b(cx, fp.wrapping_add(37376), v323, a0, a1);
								v457 = v455;
								v458 = i66e29d176e430b41(cx, fp.wrapping_add(37376), v323, v293, v457, v456);
								v459 = sub_r(R([vdupq_n_u32(0); 1]), v457);
								v460 = i66e29d176e430b41(cx, fp.wrapping_add(37376), v323, v293, v459, v456);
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
										v489 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v472, v482);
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
															v512 = i0a504a3abd86ada1(cx, fp.wrapping_add(37376), v508, a0, a1, a2, v42, v424, v493);
															v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
															v514 = v513;
															v515 = bic_r(v508, v514);
															v516 = any(&v515);
															if v516 {
																v519 = i31303ce8561aeeaf(cx, fp.wrapping_add(37376), v515, a0, a1, a2, v42, v493, (-1i64 as i32));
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
															v545 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v538, v482);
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
											i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v555, a0, v430, v563.wrapping_sub(v564));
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
														{ let b = bits(&v587); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v598 = i2f85c897948dcc26(cx, fp.wrapping_add(37376), v587, a0, v430, v573);
													v599 = ceq_r(v598, R([vdupq_n_u32(0); 1]));
													v600 = v599;
													v601 = bic_r(v587, v600);
													v602 = any(&v601);
													if v602 {
														v604 = i0a504a3abd86ada1(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v42, v430, v573);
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
														v614 = i31303ce8561aeeaf(cx, fp.wrapping_add(37376), v611, a0, a1, a2, v42, v573, (1i64 as i32));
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
															i93a0aee9a71cb20b(cx, fp.wrapping_add(37376), v668, a0, v656, v673.wrapping_sub(v674));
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
																		i93a0aee9a71cb20b(cx, fp.wrapping_add(37376), v706, a0, v693, v712.wrapping_sub(v713));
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
																								{ let b = bits(&v738); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v749 = ic347e9b566a33743(cx, fp.wrapping_add(37376), v738, splat64(a0 as u64), v710, splat(v724 as u32));
																							v750 = ceq_r(v749, splat(4294967295u32 as u32));
																							v752 = orr_r(v750, cge_r(v749, v447));
																							v753 = v752;
																							v754 = bic_r(v738, v753);
																							v755 = any(&v754);
																							if v755 {
																								v757 = i2f85c897948dcc26(cx, fp.wrapping_add(37376), v754, a0, v719, v749);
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
																								v767 = i0a504a3abd86ada1(cx, fp.wrapping_add(37376), v764, a0, a1, a2, v42, v424, v749);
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
																								v777 = i31303ce8561aeeaf(cx, fp.wrapping_add(37376), v774, a0, a1, a2, v42, v749, (-1i64 as i32));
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
																			{ let b = bits(&v823); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v834 = i35c14d00ba7d9a9e(cx, fp.wrapping_add(37376), v823, a0, v424, v809);
																		v835 = ceq_r(v834, R([vdupq_n_u32(0); 1]));
																		v836 = v835;
																		v837 = bic_r(v823, v836);
																		v838 = any(&v837);
																		if v838 {
																			v840 = i35c14d00ba7d9a9e(cx, fp.wrapping_add(37376), v837, a0, v430, v809);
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
																			v849 = i7572d4a6e21867b7(cx, fp.wrapping_add(37376), v846, a0, a1, a2, v42, v424, v809);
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
																			v859 = i75a1505a78dc7c45(cx, fp.wrapping_add(37376), v856, a0, a1, a2, v42, v809, (-1i64 as i32));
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

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d25a6fc0119ac0a(cx: Cx) {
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
	i5da89c84b2713793(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d30feef41b49391(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = iacc4f86672539c16(cx, fp.wrapping_add(3072), v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d354e0c00cc40a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>, a4: u64) {
	let mut v2: R<1>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v9: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b3: {
		v2 = k;
		v138 = fla((fp as u64).wrapping_add(0), 4);
		v139 = (fp as u64).wrapping_add(0);
		v140 = a2.wrapping_sub(v139);
		v141 = add64(v138, splat64(v140 as u64));
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(7680), 80);
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			v27 = (fp as u64).wrapping_add(7680);
			v28 = (fp as u64).wrapping_add(27648);
			icc402c2985a8e6cf(cx, fp.wrapping_add(18944), v2, a0, v19, v27.wrapping_sub(v28));
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(7680);
			v33 = (fp as u64).wrapping_add(27648);
			i93a0aee9a71cb20b(cx, fp.wrapping_add(18944), v2, v21, v19, v32.wrapping_sub(v33));
			break 'b3;
		}
	}
	v37 = add64(v20, splat64(16u64 as u64));
	v38 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = add64(v20, splat64(44u64 as u64));
	v40 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = add64(v20, splat64(48u64 as u64));
	v42 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = add64(v20, splat64(52u64 as u64));
	v44 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v46, v47, v48, v49, v50, v51, v52, v53) = (v2, v42, v40, a1, 0u32, v38, v9, v44);
	'l4: loop {
		'b9: {
			v54 = sub_r(v47, v48);
			v55 = ieb6d156634dc6044(cx, fp.wrapping_add(18944), v46, v20);
			v56 = add_r(v54, v55);
			v57 = clt_r(v49, v56);
			v58 = v57;
			v59 = bic_r(v46, v58);
			v60 = v50.wrapping_add(1u32);
			v62 = lda_u32(add64(a0, splat64(204u64 as u64)), v59);
			v65 = orr_r(v57, ceq_r(splat(v60 as u32), v62));
			v66 = and_r(v46, v65);
			v67 = any(&v66);
			if v67 {
				'b10: {
					sta_u8(a3, v66, and_r(cge_r(v49, v54), splat(1)));
					v71 = cne_r(lda_u8(a3, v66), R([vdupq_n_u32(0); 1]));
					v72 = v71;
					v73 = and_r(v66, v72);
					v74 = bic_r(v66, v72);
					v75 = any(&v73);
					if v75 {
						v83 = lda_u32(add64(v51, splat64(8u64 as u64)), v73);
						v86 = i7dee85b540141b25(cx, fp.wrapping_add(20480), v73, v51, 0u32, sub_r(add_r(v83, v49), v54), splat(1u32 as u32), 0u64);
						v88 = lo::<1, 2>(v86);
						v91 = v88;
						break 'b10;
					} else {
						v91 = splat(v17 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v74, add_r(v48, v49), v91); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v66, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v95 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(7680), &v66, 80);
				v98 = orr_r(v52, v66);
				v78 = v98;
				break 'b9;
			} else {
				v78 = v52;
				break 'b9;
			}
		}
		'b15: {
			v79 = bic_r(v46, v78);
			v80 = any(&v79);
			if v80 {
				'b16: {
					v101 = bsl_r(v79, sub_r(v49, v56), v49);
					v102 = (l64(a0)[first(&v79) & 15] as u64);
					v104 = eq64(a0, splat64(v102 as u64));
					v105 = bic_r(v79, v104);
					v106 = any(&v105);
					if v106 {
						v115 = (fp as u64).wrapping_add(7680);
						v116 = (fp as u64).wrapping_add(27648);
						icc402c2985a8e6cf(cx, fp.wrapping_add(18944), v79, a0, v53, v115.wrapping_sub(v116));
						break 'b16;
					} else {
						v120 = (fp as u64).wrapping_add(7680);
						v121 = (fp as u64).wrapping_add(27648);
						i93a0aee9a71cb20b(cx, fp.wrapping_add(18944), v79, v102, v53, v120.wrapping_sub(v121));
						break 'b16;
					}
				}
				v125 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v127 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v129 = bsl_w(v79, v125, v51);
				v130 = bsl_r(v79, v126, v48);
				v131 = bsl_r(v79, v127, v47);
				v132 = bsl_r(v79, v128, v53);
				(v109, v110, v111, v112, v113) = (v131, v130, v101, v129, v132);
				break 'b15;
			} else {
				(v109, v110, v111, v112, v113) = (v47, v48, v49, v51, v53);
				break 'b15;
			}
		}
		if v80 {
			if v80 {
				(v46, v47, v48, v49, v50, v51, v52, v53) = (v79, v109, v110, v111, v60, v112, v78, v113);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dcdfcc3fcabae4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v14 = fla((fp as u64).wrapping_add(7168), 480);
		v15 = fla((fp as u64).wrapping_add(22528), 216);
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			v22 = (fp as u64).wrapping_add(22528);
			v23 = (fp as u64).wrapping_add(68608);
			i3c1b79316a637309(cx, fp.wrapping_add(52736), v1, a0, v22.wrapping_sub(v23));
			break 'b3;
		} else {
			v27 = (fp as u64).wrapping_add(22528);
			v28 = (fp as u64).wrapping_add(68608);
			ie8013e8ca1aa963c(cx, fp.wrapping_add(52736), v1, v16, v27.wrapping_sub(v28));
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v34 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v35 = lo::<1, 2>(v34);
		v36 = add64(v14, splat64(232u64 as u64));
		v37 = fla((fp as u64).wrapping_add(29440), 248);
		v38 = (l64(a1)[first(&v1) & 15] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v19, v41);
		v43 = any(&v42);
		if v43 {
			v45 = (fp as u64).wrapping_add(29440);
			v46 = (fp as u64).wrapping_add(70144);
			ib2b6ecb5de3410a6(cx, fp.wrapping_add(52736), v1, a0, a1, v45.wrapping_sub(v46));
			break 'b6;
		} else {
			v50 = (fp as u64).wrapping_add(29440);
			v51 = (fp as u64).wrapping_add(70144);
			ic104f4a27500b312(cx, fp.wrapping_add(52736), v1, v16, v38, v50.wrapping_sub(v51));
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v56 = i2518744a83e6cff4(cx, fp.wrapping_add(52736), v1, v36);
	v60 = lda_u32_o(add64(a1, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	(v62, v63) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v64 = any(&v62);
			if v64 {
				v83 = clt_r(v63, v56);
				v84 = and_r(v62, v83);
				v85 = any(&v84);
				if v85 {
					v89 = bsl_r(v84, mul_r(v63, splat(2u32 as u32)), v63);
					(v62, v63) = (v84, v89);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v66 = fla((fp as u64).wrapping_add(37376), 480);
		v67 = add64(splat64(a2 as u64), v66);
		v68 = add64(v67, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v35, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v60, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v63, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e103ad7cef8841e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v62: R<1>;
	'b3: {
		v0 = k;
		v9 = i5639a323a141b7da(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			i8c3dd98f5f0c0434(cx, fp.wrapping_add(5632), v0, a0, a1, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			ie83cc3f6c0d37728(cx, fp.wrapping_add(5632), v0, v13, a1, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = i898113fe8f89b44d(cx, fp.wrapping_add(5632), v43, a0, a1);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = i3d4f42815007b05d(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e441da38af196c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v35: R<2>;
	let mut v36: i64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<2>;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u64;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v181: R<2>;
	let mut v185: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v188: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	v4 = k;
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 16], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 16], &v4, 16);
	v54 = add64(a1, splat64(20u64 as u64));
	v55 = lda_u32(v54, v4);
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = lda_u32(v54, v57);
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = lda_u32(add64(a1, splat64(24u64 as u64)), v83);
					v90 = lda_u32(add64(a1, splat64(28u64 as u64)), v83);
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = lda_u32(v54, v83);
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 1]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 16);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					stj_u64(v83, v110, |j| (((fp as u64).wrapping_add(18432)).wrapping_add(j as u64 * 16)) as *mut u8);
					v112 = fla((fp as u64).wrapping_add(18440), 16);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					stj_u64(v83, v116, |j| (((fp as u64).wrapping_add(18440)).wrapping_add(j as u64 * 16)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(18944), 16);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					stj_u64(v83, v122, |j| (((fp as u64).wrapping_add(18944)).wrapping_add(j as u64 * 16)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(18952), 16);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					stj_u64(v83, v128, |j| (((fp as u64).wrapping_add(18952)).wrapping_add(j as u64 * 16)) as *mut u8);
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 16);
					v158 = (fp as u64).wrapping_add(19712);
					v159 = (fp as u64).wrapping_add(23040);
					ibf9fc258d988533f(cx, fp.wrapping_add(21504), v83, v38, v106, v158.wrapping_sub(v159));
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(19712), iota(0), 16), &v83, 16);
					v163 = fla((fp as u64).wrapping_add(20224), 16);
					v164 = (fp as u64).wrapping_add(20224);
					i9dc4917ae8444e1b(cx, fp.wrapping_add(21504), v83, v48, v118, v164.wrapping_sub(v159));
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(20224), iota(0), 16), &v83, 16);
					v170 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v171 = cat_w(v98, R([vdupq_n_u32(0); 1]));
					v172 = v105;
					v174 = sub64(v172, v101);
					v175 = { let w0 = l64(v174); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v181 = bsl_w(v83, add64(v59, mul64(v171, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v175))), R([vdupq_n_u32(0); 1])))), v59);
					v185 = bsl_r(v83, orr_r(v64, cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v64);
					if v84 {
						v188 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v188, v181, v170, v146, v151, v156, v185);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v181, v170, v156, v185);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = lda_u32(v54, v4);
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v191 = i61ebde67620a9498(cx, fp.wrapping_add(21504), v76, a0, a1, splat(0u32 as u32));
				v192 = bsl_w(v76, v191, splat64((0i64 as i64) as u64));
				v195 = v192;
				break 'b11;
			} else {
				v195 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v196 = lda_u32(v54, v4);
			v198 = ceq_r(v196, splat(0u32 as u32));
			v199 = bic_r(v4, v198);
			v200 = any(&v199);
			if v200 {
				v202 = lda_u32(v54, v199);
				v204 = i61ebde67620a9498(cx, fp.wrapping_add(21504), v199, a0, a1, sub_r(v202, splat(1u32 as u32)));
				v205 = lda_u32(v54, v199);
				v206 = icfbf7f474f2b147a(cx, fp.wrapping_add(21504), v199, v195, v204, v205);
				v207 = bsl_w(v199, v206, splat64((0i64 as i64) as u64));
				v210 = v207;
				break 'b14;
			} else {
				v210 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 1]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v68);
		v220 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v221 = fla((fp as u64).wrapping_add(13096), 88);
		v222 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v220, v4, v222);
		v226 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v227 = fla((fp as u64).wrapping_add(13104), 88);
		v228 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v226, v4, v228);
		v232 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v233 = fla((fp as u64).wrapping_add(13112), 88);
		v234 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v232, v4, v234);
		v238 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v239 = fla((fp as u64).wrapping_add(13120), 88);
		v240 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v238, v4, v240);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v195);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v210);
		v268 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v269 = v72;
		v270 = bic_r(v4, v269);
		sta_u32_o(v268, v4, bsl_r(v270, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `wave_map_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e5df0e5118642af(cx: Cx) {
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
	i58184c2ca556fa42(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e9c97a3f2dcd3d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	'b5: {
		v5 = k;
		v145 = fla((fp as u64).wrapping_add(0), 4);
		v146 = (fp as u64).wrapping_add(0);
		v147 = a2.wrapping_sub(v146);
		v148 = add64(v145, splat64(v147 as u64));
		v20 = i5639a323a141b7da(cx, fp.wrapping_add(5120), v5, a0, a1);
		v23 = cne_r(and_r(v20, splat(65535u32 as u32)), splat(44u32 as u32));
		v24 = and_r(v5, v23);
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla((fp as u64).wrapping_add(1536), 24);
				v29 = (l64(a0)[first(&v25) & 15] as u64);
				v31 = eq64(a0, splat64(v29 as u64));
				v32 = bic_r(v25, v31);
				v33 = any(&v32);
				if v33 {
					v38 = (fp as u64).wrapping_add(1536);
					v39 = (fp as u64).wrapping_add(5632);
					i8c3dd98f5f0c0434(cx, fp.wrapping_add(4096), v25, a0, a1, v38.wrapping_sub(v39));
					break 'b6;
				} else {
					v43 = (fp as u64).wrapping_add(1536);
					v44 = (fp as u64).wrapping_add(5632);
					ie83cc3f6c0d37728(cx, fp.wrapping_add(4096), v25, v29, a1, v43.wrapping_sub(v44));
					break 'b6;
				}
			}
			v49 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v51 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v53 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v54 = clt_r(v51, v53);
			v55 = v54;
			v56 = and_r(v25, v55);
			v58 = add64(v49, cat_w(v51, R([vdupq_n_u32(0); 1])));
			v59 = lda_u8(v58, v56);
			v62 = and_r(v54, ceq_r(v59, splat((45i64 as i32) as u32)));
			v63 = lda_u8(v58, v56);
			v65 = ceq_r(v63, splat((45i64 as i32) as u32));
			v66 = v65;
			v67 = bic_r(v56, v66);
			v68 = lda_u8(v58, v67);
			v73 = and_r(v54, orr_r(v65, ceq_r(v68, splat((43i64 as i32) as u32))));
			v74 = and_r(v25, v73);
			v76 = bsl_r(v74, add_r(v51, splat(1u32 as u32)), v51);
			v78 = ceq_r(v76, v53);
			v79 = and_r(v25, v78);
			v80 = orr_r(v24, v79);
			v81 = bic_r(v25, v80);
			v82 = any(&v81);
			if v82 {
				v84 = v62;
				v85 = bic_r(v81, v84);
				v86 = bsl_w(v85, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v89, v90, v91, v92, v93) = (v81, v76, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v80);
				'l9: loop {
					'b14: {
						v94 = any(&v89);
						if v94 {
							v103 = clt_r(v90, v53);
							v104 = and_r(v89, v103);
							v105 = any(&v104);
							if v105 {
								v110 = lda_u8(add64(v49, cat_w(v90, R([vdupq_n_u32(0); 1]))), v104);
								v112 = sub_r(v110, splat(48u32 as u32));
								v113 = cgt_r(v112, splat(9u32 as u32));
								v114 = v113;
								v115 = bic_r(v104, v114);
								v116 = cat_w(v112, R([vdupq_n_u32(0); 1]));
								v117 = sub64(v86, v116);
								v121 = orr_r(v113, lt64(({ let w0 = l64(v117); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v91));
								v122 = and_r(v104, v121);
								v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v92);
								v124 = orr_r(v93, v122);
								v125 = bic_r(v104, v124);
								v128 = bsl_w(v125, add64(mul64(v91, splat64(10u64 as u64)), v116), v91);
								v129 = any(&v125);
								if v129 {
									v133 = bsl_r(v125, add_r(v90, splat(1u32 as u32)), v90);
									(v89, v90, v91, v92, v93) = (v125, v133, v128, v123, v124);
									continue 'l9;
								} else {
									(v96, v97, v98) = (v124, v128, v123);
									break 'b14;
								}
							} else {
								(v96, v97, v98) = (v93, v91, v92);
								break 'b14;
							}
						} else {
							(v96, v97, v98) = (v93, v91, v92);
							break 'b14;
						}
					}
					v99 = bic_r(v81, v96);
					v100 = any(&v99);
					if v100 {
						v136 = bic_r(v99, v84);
						v138 = sub64(splat64(0u64 as u64), v97);
						{ let v: R<2> = bsl_w(v136, v97, v138); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v147 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v99, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v147 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v147 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v99, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v147 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v142 = bsl_r(v99, splat(if true { u32::MAX } else { 0 }), v98);
						v36 = v142;
						break 'b5;
					} else {
						v36 = v98;
						break 'b5;
					}
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e9d45f64999e195(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	v1 = k;
	v24 = (!63u32);
	v27 = add64(a0, splat64(((((623u32 & v24)) as u64)) as u64));
	v30 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v31 = mul_r(splat(4u32 as u32), a1);
	v34 = and_r(add_r(add_r(splat(64u32 as u32), v31), splat(63u32 as u32)), splat(v24 as u32));
	v37 = and_r(add_r(add_r(v34, v31), splat(63u32 as u32)), splat(v24 as u32));
	v40 = and_r(add_r(add_r(v37, v31), splat(63u32 as u32)), splat(v24 as u32));
	v42 = mul_r(splat(4u32 as u32), add_r(v30, splat(1u32 as u32)));
	v45 = and_r(add_r(add_r(v40, v42), splat(63u32 as u32)), splat(v24 as u32));
	v48 = and_r(add_r(add_r(v45, v42), splat(63u32 as u32)), splat(v24 as u32));
	v51 = and_r(add_r(add_r(v48, v31), splat(63u32 as u32)), splat(v24 as u32));
	v54 = and_r(add_r(add_r(v51, v31), splat(63u32 as u32)), splat(v24 as u32));
	v57 = and_r(add_r(add_r(v54, v31), splat(63u32 as u32)), splat(v24 as u32));
	v59 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v62 = and_r(add_r(add_r(v57, v59), splat(63u32 as u32)), splat(v24 as u32));
	v65 = and_r(add_r(add_r(v62, v31), splat(63u32 as u32)), splat(v24 as u32));
	v68 = and_r(add_r(add_r(v65, v59), splat(63u32 as u32)), splat(v24 as u32));
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, v27, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v30, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v34, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v37, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v40, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v45, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v48, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v54, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v57, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v62, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v65, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `phase_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eb9555adb2f7463(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v37); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i2518744a83e6cff4(cx, fp.wrapping_add(16896), v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32_o(add64(v25, v35), v44);
				v84 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i2a48215f9d11599b(cx, fp.wrapping_add(16896), v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i1b83606d16d627f7(cx, fp.wrapping_add(18432), v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = ib62efb389e93b82f(cx, fp.wrapping_add(16896), v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = ib62efb389e93b82f(cx, fp.wrapping_add(16896), v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64_o(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 1]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64_o(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6edf19e9c2d056ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f009eab1afeddd8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v16: i64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v16 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = i71850855403f92ef(cx, fp.wrapping_add(19968), v3, a0, v14, v16, a2);
		v19 = i93d4b83cbc554c13(cx, fp.wrapping_add(19968), v3, a0, v12, v18, 4u32);
		v21 = (((v17.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v23 = ne64(v19, splat64(((v21 as i64)) as u64));
		v24 = v23;
		v25 = and_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			v29 = (((v17.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v32 = bsl_r(v25, ne64(v19, splat64(((v29 as i64)) as u64)), v23);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v23;
			break 'b3;
		}
	}
	'b6: {
		v36 = v35;
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v41 = (((v17.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v44 = bsl_r(v37, ne64(v19, splat64(((v41 as i64)) as u64)), v35);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v35;
			break 'b6;
		}
	}
	return v47;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f4b73abca4242f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ibf8df15c78b477b5(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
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
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fe75966d662e33c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64_o(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = ibf86343aaae0c354(cx, fp.wrapping_add(1024), v63, v66, v68, and_r((lo::<1, 2>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = ifb0ebf1c9554a379(cx, fp.wrapping_add(0), v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i706bd244971c1808(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		i458d3238ee242809(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

