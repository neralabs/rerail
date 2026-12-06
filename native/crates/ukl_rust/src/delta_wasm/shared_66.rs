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
pub(super) unsafe fn idec81ac2ec5e6d8e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32) -> R<2> {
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
	let mut v293: u64;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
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
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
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
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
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
	let mut v164: u32;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v359: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v181: u64;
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
	let mut v438: u64;
	let mut v439: u64;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v448: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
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
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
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
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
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
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v275: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v562: R<4>;
	let mut v563: u64;
	let mut v564: u64;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v560: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v577: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v595: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v545: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v657: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: bool;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v672: R<4>;
	let mut v673: u64;
	let mut v674: u64;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v683: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v698: bool;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v808: R<2>;
	let mut v809: u32;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v640: R<2>;
	let mut v710: R<4>;
	let mut v711: R<4>;
	let mut v712: u64;
	let mut v713: u64;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v813: bool;
	let mut v728: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v831: R<2>;
	let mut v746: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v864: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v782: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v796: R<2>;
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
									v103 = i868f1b1b7e43a2ac(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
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
										i561c043f70141061(cx, fp.wrapping_add(46592), v139, a0, v121, v155.wrapping_sub(v156));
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
								v145 = i3778900c04f4c6f8(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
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
							i9135dc5bd113cd1a(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76, v180.wrapping_sub(v181));
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v128, 368);
							id2e2e50250340105(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v178, v42, v145);
							v186 = i2e1b802965550f52(cx, fp.wrapping_add(37376), v128, v178);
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
															v224 = iaecd900e66460b89(cx, fp.wrapping_add(37376), v213, a0, v121, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 2])), v211);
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
													v232 = i47a21ce72afec416(cx, fp.wrapping_add(37376), v221, a0, a1, a2, v42, v76, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 2]));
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
																v254 = i2a427ca23d6fc537(cx, fp.wrapping_add(37376), v250, a0, v33, v77, v42, v145, v76, v189, v177);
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
															v267 = i2381d96141d03433(cx, fp.wrapping_add(37376), v264, a0, a1, a2, v189, splat((1i64 as i32) as u32), a4, a5, v191);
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
												v275 = i2e1b802965550f52(cx, fp.wrapping_add(37376), v245, v178);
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
											v285 = i34cab23dee57cbc0(cx, fp.wrapping_add(37376), v280, a0, a1, a2, v145, a3, a4, a5, v196);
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
					v294 = if0755a05b8d2ce1e(cx, fp.wrapping_add(37376), v88, v33, v293, v42);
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
						v310 = ia2a2cc97e7eb1a01(cx, fp.wrapping_add(37376), v297, v293, v294);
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
							v335 = ldg_u32_o((0u64.wrapping_add((v328 as u64))) as *const u8, ix_on(v316, v331), 4);
							v336 = i874e2f824ac30ba5(cx, fp.wrapping_add(45568), v316, a0, v335);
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
												v359 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i388e886ad99f37a2(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, a2, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 2]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 2])))), v372);
													v383 = i2381d96141d03433(cx, fp.wrapping_add(37376), v372, a0, a1, a2, v340, v382, a4, a5, v342);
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
									i561c043f70141061(cx, fp.wrapping_add(46592), v433, a0, v424, v438.wrapping_sub(v439));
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
								v456 = iad0407cd213d8566(cx, fp.wrapping_add(37376), v323, a0, a1);
								v457 = v455;
								v458 = ie926b55f59809d7e(cx, fp.wrapping_add(37376), v323, v293, v457, v456);
								v459 = sub_r(R([vdupq_n_u32(0); 2]), v457);
								v460 = ie926b55f59809d7e(cx, fp.wrapping_add(37376), v323, v293, v459, v456);
								v462 = ceq_r(v430, splat(4294967295u32 as u32));
								v463 = and_r(v323, v462);
								v464 = any(&v463);
								if v464 {
									v468 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 2])));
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
										i98dbc7ce6baf89b5(cx, fp.wrapping_add(37376), v472, a0, v424, v484.wrapping_sub(v485));
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v472, 368);
										v489 = i2e1b802965550f52(cx, fp.wrapping_add(37376), v472, v482);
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
															v512 = i47a21ce72afec416(cx, fp.wrapping_add(37376), v508, a0, a1, a2, v42, v424, v493);
															v513 = ceq_r(v512, R([vdupq_n_u32(0); 2]));
															v514 = v513;
															v515 = bic_r(v508, v514);
															v516 = any(&v515);
															if v516 {
																v519 = i3c20b9dc95ce0a37(cx, fp.wrapping_add(37376), v515, a0, a1, a2, v42, v493, (-1i64 as i32));
																v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 2])), v513);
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
																v531 = i2381d96141d03433(cx, fp.wrapping_add(37376), v528, a0, a1, a2, v493, v459, a4, a5, v495);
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
															v545 = i2e1b802965550f52(cx, fp.wrapping_add(37376), v538, v482);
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
									v548 = i4405edcdb8ec60ea(cx, fp.wrapping_add(37376), v479, a0);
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
											i561c043f70141061(cx, fp.wrapping_add(46592), v555, a0, v430, v563.wrapping_sub(v564));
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
														{ let b = bits(&v587); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v598 = iaecd900e66460b89(cx, fp.wrapping_add(37376), v587, a0, v430, v573);
													v599 = ceq_r(v598, R([vdupq_n_u32(0); 2]));
													v600 = v599;
													v601 = bic_r(v587, v600);
													v602 = any(&v601);
													if v602 {
														v604 = i47a21ce72afec416(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v42, v430, v573);
														v606 = bsl_r(v601, ceq_r(v604, R([vdupq_n_u32(0); 2])), v599);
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
														v614 = i3c20b9dc95ce0a37(cx, fp.wrapping_add(37376), v611, a0, a1, a2, v42, v573, (1i64 as i32));
														v616 = bsl_r(v611, ceq_r(v614, R([vdupq_n_u32(0); 2])), v609);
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
														v626 = i2381d96141d03433(cx, fp.wrapping_add(37376), v623, a0, a1, a2, v573, v457, a4, a5, v575);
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
										v645 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 2])));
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
															i561c043f70141061(cx, fp.wrapping_add(37376), v668, a0, v656, v673.wrapping_sub(v674));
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
																		i561c043f70141061(cx, fp.wrapping_add(37376), v706, a0, v693, v712.wrapping_sub(v713));
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v706, 80);
																		v718 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v719 = bsl_r(v706, v718, v694);
																		v720 = i19b045b2055f7c62(cx, fp.wrapping_add(37376), v706, v710);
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
																								{ let b = bits(&v738); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v749 = if90f2807a3aa2f71(cx, fp.wrapping_add(37376), v738, splat64(a0 as u64), v710, splat(v724 as u32));
																							v750 = ceq_r(v749, splat(4294967295u32 as u32));
																							v752 = orr_r(v750, cge_r(v749, v447));
																							v753 = v752;
																							v754 = bic_r(v738, v753);
																							v755 = any(&v754);
																							if v755 {
																								v757 = iaecd900e66460b89(cx, fp.wrapping_add(37376), v754, a0, v719, v749);
																								v759 = bsl_r(v754, ceq_r(v757, R([vdupq_n_u32(0); 2])), v752);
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
																								v767 = i47a21ce72afec416(cx, fp.wrapping_add(37376), v764, a0, a1, a2, v42, v424, v749);
																								v769 = bsl_r(v764, ceq_r(v767, R([vdupq_n_u32(0); 2])), v762);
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
																								v777 = i3c20b9dc95ce0a37(cx, fp.wrapping_add(37376), v774, a0, a1, a2, v42, v749, (-1i64 as i32));
																								v779 = bsl_r(v774, ceq_r(v777, R([vdupq_n_u32(0); 2])), v772);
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
																								v789 = i2381d96141d03433(cx, fp.wrapping_add(37376), v786, a0, a1, a2, v749, v459, a4, a5, v726);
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
																			{ let b = bits(&v823); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v834 = ic6b9863de6605d1f(cx, fp.wrapping_add(37376), v823, a0, v424, v809);
																		v835 = ceq_r(v834, R([vdupq_n_u32(0); 2]));
																		v836 = v835;
																		v837 = bic_r(v823, v836);
																		v838 = any(&v837);
																		if v838 {
																			v840 = ic6b9863de6605d1f(cx, fp.wrapping_add(37376), v837, a0, v430, v809);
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
																			v849 = iccef704936da337b(cx, fp.wrapping_add(37376), v846, a0, a1, a2, v42, v424, v809);
																			v851 = bsl_r(v846, ceq_r(v849, R([vdupq_n_u32(0); 2])), v844);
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
																			v859 = iaa217832ebba2922(cx, fp.wrapping_add(37376), v856, a0, a1, a2, v42, v809, (-1i64 as i32));
																			v861 = bsl_r(v856, ceq_r(v859, R([vdupq_n_u32(0); 2])), v854);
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
																			v871 = i2381d96141d03433(cx, fp.wrapping_add(37376), v868, a0, a1, a2, splat(v809 as u32), v459, a4, a5, v811);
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

/// `cands_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idecee5f973e2e0a6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v28: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v31: u64;
	let mut v32: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v52: R<2>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v42: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v54: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v70: bool;
	let mut v65: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v109: R<2>;
	let mut v107: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (v15 == 4294967295u32);
		if v18 {
			v28 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b8: {
				v21 = fla((fp as u64).wrapping_add(19200), 80);
				v22 = (l64(a0)[first(&v0) & 7] as u64);
				v24 = eq64(a0, splat64(v22 as u64));
				v25 = bic_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v31 = (fp as u64).wrapping_add(19200);
					v32 = (fp as u64).wrapping_add(31232);
					i2e24687f1d87f898(cx, fp.wrapping_add(22528), v0, a0, splat(v15 as u32), v31.wrapping_sub(v32));
					break 'b8;
				} else {
					v36 = (fp as u64).wrapping_add(19200);
					v37 = (fp as u64).wrapping_add(31232);
					i9beb6ed61c631ff2(cx, fp.wrapping_add(22528), v0, v22, v15, v36.wrapping_sub(v37));
					break 'b8;
				}
			}
			v42 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v28 = v42;
			break 'b3;
		}
	}
	'b9: {
		if ((v17 == 4294967295u32)) {
			v52 = splat(0u32 as u32);
			break 'b9;
		} else {
			'b13: {
				v45 = fla((fp as u64).wrapping_add(19200), 80);
				v46 = (l64(a0)[first(&v0) & 7] as u64);
				v48 = eq64(a0, splat64(v46 as u64));
				v49 = bic_r(v0, v48);
				v50 = any(&v49);
				if v50 {
					v54 = (fp as u64).wrapping_add(19200);
					v55 = (fp as u64).wrapping_add(31232);
					i2e24687f1d87f898(cx, fp.wrapping_add(22528), v0, a0, splat(v17 as u32), v54.wrapping_sub(v55));
					break 'b13;
				} else {
					v59 = (fp as u64).wrapping_add(19200);
					v60 = (fp as u64).wrapping_add(31232);
					i9beb6ed61c631ff2(cx, fp.wrapping_add(22528), v0, v46, v17, v59.wrapping_sub(v60));
					break 'b13;
				}
			}
			v65 = ld_u32(((fp as u64).wrapping_add(19200).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v52 = v65;
			break 'b9;
		}
	}
	(v67, v68, v69) = (v0, splat(v17 as u32), splat(0u32 as u32));
	'l12: loop {
		'b18: {
			v70 = any(&v67);
			if v70 {
				v73 = cne_r(v68, splat(4294967295u32 as u32));
				v76 = and_r(v73, cne_r(v68, splat(v15 as u32)));
				v77 = and_r(v67, v76);
				v78 = any(&v77);
				if v78 {
					'b23: {
						v81 = fla((fp as u64).wrapping_add(7168), 80);
						v82 = (l64(a0)[first(&v77) & 7] as u64);
						v84 = eq64(a0, splat64(v82 as u64));
						v85 = bic_r(v77, v84);
						v86 = any(&v85);
						if v86 {
							v89 = (fp as u64).wrapping_add(7168);
							v90 = (fp as u64).wrapping_add(22016);
							i2e24687f1d87f898(cx, fp.wrapping_add(13312), v77, a0, v68, v89.wrapping_sub(v90));
							break 'b23;
						} else {
							v94 = (fp as u64).wrapping_add(7168);
							v95 = (fp as u64).wrapping_add(22016);
							i561c043f70141061(cx, fp.wrapping_add(13312), v77, v82, v68, v94.wrapping_sub(v95));
							break 'b23;
						}
					}
					v100 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v101 = i19b045b2055f7c62(cx, fp.wrapping_add(13312), v77, v81);
					v103 = bsl_r(v77, add_r(v69, v101), v69);
					v104 = bsl_r(v77, v100, v68);
					(v67, v68, v69) = (v77, v104, v103);
					continue 'l12;
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		'b24: {
			if v18 {
				v109 = splat(if v18 { u32::MAX } else { 0 });
				break 'b24;
			} else {
				v107 = cne_r(v68, splat(v15 as u32));
				v109 = v107;
				break 'b24;
			}
		}
		'b27: {
			v110 = v109;
			v111 = and_r(v0, v110);
			v112 = bic_r(v0, v110);
			v113 = any(&v111);
			if v113 {
				v116 = cgt_r(v28, v52);
				v117 = bic_r(v111, v116);
				v118 = bsl_r(v117, v52, v28);
				v121 = v118;
				break 'b27;
			} else {
				v121 = splat(v9 as u32);
				break 'b27;
			}
		}
		v124 = bsl_r(v112, add_r(sub_r(v52, v28), v69), v121);
		v125 = fla((fp as u64).wrapping_add(12288), 24);
		v126 = add64(splat64(a2 as u64), v125);
		stj_u32(v0, splat(v15 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, splat(v17 as u32), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v28, |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u32(v0, v124, |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		stj_u8(v0, and_r(v109, splat(1)), |j| (((fp as u64).wrapping_add(12288).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 24)) as *mut u8);
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idedf697db5fa64ba(cx: Cx) {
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
	icbd0de194e5b9011(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ord_a0`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idf08181d112495aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idf76625f21ad061c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ia75d4123cbbbee01(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i90a681d5c3bdadea(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ie9d32a143a483f29(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_term`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idfc88b49300368f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = ic9cff2215b6a7135(cx, fp.wrapping_add(8704), v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = i4be116bb01a2f011(cx, fp.wrapping_add(8704), v26, a0, v29, v23, splat(2u32 as u32));
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = ic9cff2215b6a7135(cx, fp.wrapping_add(8704), v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = i4be116bb01a2f011(cx, fp.wrapping_add(8704), v45, a0, v51, v42, splat(2u32 as u32));
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = ic9cff2215b6a7135(cx, fp.wrapping_add(8704), v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = i4be116bb01a2f011(cx, fp.wrapping_add(8704), v69, a0, v73, v66, splat(2u32 as u32));
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = ic9cff2215b6a7135(cx, fp.wrapping_add(8704), v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idff7c0156381402a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie001b6e12121e229(cx: Cx) {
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
	i815ed52aa62ed85e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie02a0596c6be6543(cx: Cx) {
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
	i9abdd798e661a097(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie02ee593e2537723(cx: Cx) {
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
	i3cd82bb3bcc05b7f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie08f897db7031285(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i69392d04a6139d05(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = ib2db6f2c241a9775(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4446d731309987bd(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie097921b244d554d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i20b59d901d3af00d(cx, fp.wrapping_add(3584), v2, splat64(a0 as u64), a1, splat64(a2 as u64), a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a1)[first(&v67) & 7] as u64);
					v69 = (words2(v38)[first(&v67) & 7] as u32);
					v70 = i26812921695202d3(cx, fp.wrapping_add(3584), v67, a0, v68, a2, 4u32, v69);
					v71 = bsl_r(v67, splat(v70 as u32), v60);
					v72 = bic_r(v58, v67);
					(v58, v59, v60) = (v72, v67, v71);
					continue 'l3;
				} else {
					v74 = bsl_r(v44, v60, v41);
					v49 = v74;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0b68d1e8e9a32dd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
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

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0b70aab0ffe1762(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v12: R<2>;
	let mut v35: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: bool;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v94: u32;
	let mut v101: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v161: bool;
	let mut v115: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v165: u32;
	let mut v169: bool;
	let mut v172: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u64;
	let mut v144: i64;
	let mut v157: u32;
	let mut v176: u32;
	let mut v177: bool;
	let mut v187: bool;
	let mut v190: bool;
	let mut v193: u8;
	let mut v194: u32;
	let mut v196: u64;
	let mut v200: bool;
	let mut v203: bool;
	let mut v179: u32;
	let mut v183: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v211: bool;
	let mut v214: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: u32;
	let mut v218: u8;
	let mut v219: u32;
	let mut v221: u64;
	let mut v227: bool;
	let mut v230: bool;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v299: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v255: u64;
	let mut v259: u64;
	let mut v466: u32;
	let mut v268: i64;
	let mut v269: u64;
	let mut v270: u64;
	let mut v274: u64;
	let mut v276: i64;
	let mut v282: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v302: u32;
	let mut v303: R<2>;
	let mut v459: u32;
	let mut v460: u32;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v304: u64;
	let mut v306: u32;
	let mut v308: u32;
	let mut v309: bool;
	let mut v462: u32;
	let mut v463: i32;
	let mut v437: u32;
	let mut v313: bool;
	let mut v315: bool;
	let mut v477: u32;
	let mut v480: u32;
	let mut v481: u32;
	let mut v440: bool;
	let mut v322: u32;
	let mut v323: bool;
	let mut v326: bool;
	let mut v329: u32;
	let mut v330: bool;
	let mut v333: bool;
	let mut v443: u32;
	let mut v445: bool;
	let mut v448: bool;
	let mut v327: i32;
	let mut v317: i32;
	let mut v334: i32;
	let mut v318: bool;
	let mut v319: u32;
	let mut v320: bool;
	let mut v360: bool;
	let mut v336: u32;
	let mut v354: bool;
	let mut v337: u64;
	let mut v341: u16;
	let mut v342: u32;
	let mut v344: u64;
	let mut v350: bool;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v364: u32;
	let mut v381: R<2>;
	let mut v379: bool;
	let mut v367: u32;
	let mut v368: bool;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v371: bool;
	let mut v374: bool;
	let mut v429: u32;
	let mut v389: R<2>;
	let mut v414: u32;
	let mut v400: u64;
	let mut v394: u64;
	let mut v395: u32;
	let mut v401: u64;
	let mut v408: u32;
	let mut v412: R<2>;
	let mut v396: i64;
	let mut v398: u64;
	let mut v420: u32;
	let mut v423: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17408);
	ie8321b0922d21666(cx, fp.wrapping_add(8704), v12, a0, a1, v52.wrapping_sub(v53));
	v57 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = (((v52.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v52.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v52.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v65 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v52.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v52.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v73 = ((((v52.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v74 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v74 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v69);
	v80 = a0.wrapping_add(328u64);
	(((v80 as u64)) as *mut u32).write_unaligned(v65);
	v82 = a0.wrapping_add(332u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(320u64);
	(((v84 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v67 == v65)) {
		return ;
	} else {
		'b7: {
			v89 = a0.wrapping_add(304u64);
			v90 = (((v89 as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				v94 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v94 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v73 {
			v101 = (((v89 as u64)) as *const u32).read_unaligned();
			if ((v101 == 0u32)) {
				return ;
			} else {
				'b19: {
					v108 = a0.wrapping_add(280u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((((((v109.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v115 = (((v108 as u64)) as *const u64).read_unaligned();
						v123 = (((v57.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v115.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v126 = v123;
						break 'b19;
					} else {
						v126 = 0u64;
						break 'b19;
					}
				}
				if ((v126 == 0u64)) {
					return ;
				} else {
					v131 = (((v57.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v84 as u64)) as *mut u32).write_unaligned(3u32);
					v133 = a0.wrapping_add(344u64);
					v135 = (((v126 as u64)) as u64);
					(((v133 as u64)) as *mut u64).write_unaligned(v135.wrapping_add(4u64.wrapping_mul((((v131 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v144 = i68d48602704be2a7(cx, fp.wrapping_add(8704), v12, a0, 0u32);
					v157 = (((v57.wrapping_add(((v126.wrapping_add(((4u32.wrapping_mul(((((((((((((v144 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v131))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v80 as u64)) as *mut u32).write_unaligned(v157);
					(((v82 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v104 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v104 != 0u32)) {
					v161 = ib25e1d78ec0e4629(cx, fp.wrapping_add(8704), v12, a0, a1);
					if ((!v161)) {
						v165 = (((v80 as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(v165);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v169 = i940e83302ba63932(cx, fp.wrapping_add(8704), v12, a0, v52);
			if v169 {
				return ;
			} else {
				v172 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v172 == 0u32)) {
					return ;
				} else {
					'b28: {
						v176 = (((v89 as u64)) as *const u32).read_unaligned();
						v177 = (0u32 < v176);
						if v177 {
							v187 = (0u32 < v71);
							v190 = v187;
							break 'b28;
						} else {
							v190 = v177;
							break 'b28;
						}
					}
					'b31: {
						if v190 {
							v193 = (((v59.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v194 = (v193 as u32);
							v196 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v200 = (v194 == ((((v196.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v203 = v200;
							break 'b31;
						} else {
							v203 = v190;
							break 'b31;
						}
					}
					'b35: {
						if v203 {
							v179 = 0u32;
							'l34: loop {
								v180 = v179.wrapping_add(1u32);
								v181 = any(&v12);
								if v181 {
									'b44: {
										v207 = (((v89 as u64)) as *const u32).read_unaligned();
										v208 = (v180 < v207);
										if v208 {
											v211 = (v180 < v71);
											v214 = v211;
											break 'b44;
										} else {
											v214 = v208;
											break 'b44;
										}
									}
									'b56: {
										if v214 {
											v218 = (((v59.wrapping_add(((v180 as u64))) as u64)) as *const u8).read_unaligned();
											v219 = (v218 as u32);
											v221 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v227 = (v219 == ((((v221.wrapping_shr(((4u32.wrapping_mul(v180) as u64)) as u32) as u32)) & 15u32)));
											v230 = v227;
											break 'b56;
										} else {
											v230 = v214;
											break 'b56;
										}
									}
									if v230 {
										v179 = v180;
										continue 'l34;
									} else {
										v183 = v180;
										break 'b35;
									}
								} else {
									v183 = v180;
									break 'b35;
								}
							}
						} else {
							v183 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v184 = (((v89 as u64)) as *const u32).read_unaligned();
						if ((v183 < v184)) {
							(v234, v235) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v234 == 1u32)) {
											v244 = (((v89 as u64)) as *const u32).read_unaligned();
											if ((v244 == 1u32)) {
												if ((v61 != 0u64)) {
													if ((v63 != 2u32)) {
														v255 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v259 = id8beeaa530abdc1f(cx, fp.wrapping_add(8704), v12, v61, ((((v255.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v259 != 0u64)) {
															v268 = i68d48602704be2a7(cx, fp.wrapping_add(8704), v12, a0, 0u32);
															v269 = (fp as u64).wrapping_add(6400);
															v270 = (fp as u64).wrapping_add(10240);
															ic13a0051de06079a(cx, fp.wrapping_add(8704), v12, v259, v268, v269.wrapping_sub(v270));
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v274 = a0.wrapping_add(340u64);
															v276 = (v259.wrapping_add(136u64) as i64);
															(((v274 as u64)) as *mut u32).write_unaligned(((v276.wrapping_sub(((v61 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v282 = (((v269 as u64)) as *const u32).read_unaligned();
															(((v80 as u64)) as *mut u32).write_unaligned(v282);
															v284 = (fp as u64).wrapping_add(6404);
															v285 = (((v284 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v285);
															v287 = orr_r(v235, v12);
															v290 = v287;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									'b67: {
										v263 = (fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v263 as u64) as *mut u8, 80);
										v265 = (fp as u64).wrapping_add(8768);
										v266 = ((((v265 as u64)) as *const u8).read_unaligned() != 0);
										if v266 {
											v299 = 0u32;
											break 'b67;
										} else {
											v295 = (((v263 as u64)) as *const u64).read_unaligned();
											v297 = (((v295.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v299 = v297;
											break 'b67;
										}
									}
									if ((0u32 < v299)) {
										(v302, v303) = (0u32, v235);
										'l78: loop {
											'b100: {
												v304 = i1e69263c0adb85d7(cx, fp.wrapping_add(8704), v12, v52, v302);
												v306 = (((v304.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v308 = (((v304.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v309 = (v234 == 0u32);
												if v309 {
													'b95: {
														v313 = (v308 == 2u32);
														if v313 {
															v322 = (((v89 as u64)) as *const u32).read_unaligned();
															v323 = (v306 >= v322);
															v326 = v323;
															break 'b95;
														} else {
															v326 = v313;
															break 'b95;
														}
													}
													v327 = (v326 as i32);
													v317 = v327;
													break 'b100;
												} else {
													'b96: {
														v315 = (v308 == 0u32);
														if v315 {
															v329 = (((v89 as u64)) as *const u32).read_unaligned();
															v330 = (v306 == v329);
															v333 = v330;
															break 'b96;
														} else {
															v333 = v315;
															break 'b96;
														}
													}
													v334 = (v333 as i32);
													v317 = v334;
													break 'b100;
												}
											}
											'b107: {
												v318 = (v317 != 0);
												v319 = (((v89 as u64)) as *const u32).read_unaligned();
												v320 = (0u32 < v319);
												if v320 {
													v360 = v318;
													break 'b107;
												} else {
													v360 = v320;
													break 'b107;
												}
											}
											'b111: {
												if v360 {
													v336 = 0u32;
													'l110: loop {
														v337 = v304.wrapping_add(8u64);
														v341 = (((v337.wrapping_add(((2u32.wrapping_mul(v336) as u64))) as u64)) as *const u16).read_unaligned();
														v342 = (v341 as u32);
														v344 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v350 = (v342 == ((((v344.wrapping_shr(((4u32.wrapping_mul(v336) as u64)) as u32) as u32)) & 15u32)));
														v351 = bic_r(v12, v303);
														v352 = any(&v351);
														if v352 {
															v364 = v336.wrapping_add(1u32);
															if v352 {
																'b127: {
																	v367 = (((v89 as u64)) as *const u32).read_unaligned();
																	v368 = (v364 < v367);
																	if v368 {
																		v371 = if any(&v351) { v350 } else { v368 };
																		v374 = v371;
																		break 'b127;
																	} else {
																		v374 = v368;
																		break 'b127;
																	}
																}
																if v374 {
																	v336 = v364;
																	continue 'l110;
																} else {
																	v354 = v350;
																	break 'b111;
																}
															} else {
																v354 = v350;
																break 'b111;
															}
														} else {
															v354 = v350;
															break 'b111;
														}
													}
												} else {
													v354 = v318;
													break 'b111;
												}
											}
											'b118: {
												v355 = bic_r(v12, v303);
												if ((!v354)) {
													v381 = v303;
													break 'b118;
												} else {
													v379 = any(&v355);
													if v379 {
														if v309 {
															(((v84 as u64)) as *mut u32).write_unaligned(4u32);
															i11a55e2255178ba8(cx, fp.wrapping_add(8704), v355, a0, v304);
															v389 = orr_r(v303, v355);
															v381 = v389;
															break 'b118;
														} else {
															if v379 {
																'b140: {
																	if v379 {
																		v414 = (((v89 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v414)) {
																			(v394, v395) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v396 = i68d48602704be2a7(cx, fp.wrapping_add(8704), v355, a0, v395);
																				v398 = ibc8766e30ea2a0ed(cx, fp.wrapping_add(8704), v355, v57, 0u32, v394, ((v396 as u64)));
																				if v379 {
																					v420 = v395.wrapping_add(1u32);
																					if v379 {
																						v423 = (((v89 as u64)) as *const u32).read_unaligned();
																						if ((v420 < v423)) {
																							(v394, v395) = (v398, v420);
																							continue 'l141;
																						} else {
																							v400 = v398;
																							break 'b140;
																						}
																					} else {
																						v400 = v398;
																						break 'b140;
																					}
																				} else {
																					v400 = v398;
																					break 'b140;
																				}
																			}
																		} else {
																			v400 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v400 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v401 = ie1d2ed57a9c5adbc(cx, fp.wrapping_add(8704), v355, v57, 0u32, v302, v400);
																(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v302);
																(((v80 as u64)) as *mut u32).write_unaligned(((v401.wrapping_shr(32u64 as u32) as u32)));
																v408 = (((v80 as u64)) as *const u32).read_unaligned();
																(((v82 as u64)) as *mut u32).write_unaligned(v408.wrapping_add(((v401 as u32))));
																v412 = orr_r(v303, v355);
																v381 = v412;
																break 'b118;
															} else {
																v381 = v303;
																break 'b118;
															}
														}
													} else {
														v381 = v303;
														break 'b118;
													}
												}
											}
											v382 = bic_r(v12, v381);
											v383 = any(&v382);
											if v383 {
												v429 = v302.wrapping_add(1u32);
												if v383 {
													if ((v429 < v299)) {
														(v302, v303) = (v429, v381);
														continue 'l78;
													} else {
														v290 = v381;
														break 'b77;
													}
												} else {
													v290 = v381;
													break 'b77;
												}
											} else {
												v290 = v381;
												break 'b77;
											}
										}
									} else {
										v290 = v235;
										break 'b77;
									}
								}
								v291 = bic_r(v12, v290);
								v292 = any(&v291);
								if v292 {
									v437 = v234.wrapping_add(1u32);
									if v292 {
										'b99: {
											v440 = (v437 < 2u32);
											if v440 {
												v443 = (((v89 as u64)) as *const u32).read_unaligned();
												v445 = if any(&v291) { ((v183 < v443)) } else { v440 };
												v448 = v445;
												break 'b99;
											} else {
												v448 = v440;
												break 'b99;
											}
										}
										if v448 {
											(v234, v235) = (v437, v290);
											continue 'l42;
										} else {
											v238 = v290;
											break 'b43;
										}
									} else {
										v238 = v290;
										break 'b43;
									}
								} else {
									v238 = v290;
									break 'b43;
								}
							}
						} else {
							v238 = v35;
							break 'b43;
						}
					}
					v239 = bic_r(v12, v238);
					v240 = any(&v239);
					if v240 {
						if ((v183 == 0u32)) {
							return ;
						} else {
							if v240 {
								'b76: {
									if v240 {
										if ((v65 < v67)) {
											(v459, v460) = (v65, v67);
											'l79: loop {
												'b92: {
													v462 = v459.wrapping_add(v460).checked_div(2u32).unwrap_or(0);
													v463 = i3641076c5fafb3d3(cx, fp.wrapping_add(8704), v239, a0, v52, v462, v183);
													if ((v463 < (0i64 as i32))) {
														v477 = v462.wrapping_add(1u32);
														(v480, v481) = (v477, v460);
														break 'b92;
													} else {
														(v480, v481) = (v459, v462);
														break 'b92;
													}
												}
												if v240 {
													if ((v480 < v481)) {
														(v459, v460) = (v480, v481);
														continue 'l79;
													} else {
														v466 = v480;
														break 'b76;
													}
												} else {
													v466 = v480;
													break 'b76;
												}
											}
										} else {
											v466 = v65;
											break 'b76;
										}
									} else {
										v466 = v65;
										break 'b76;
									}
								}
								(((v84 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v183);
								(((v80 as u64)) as *mut u32).write_unaligned(v466);
								return ;
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie142352310a8d147(cx: Cx) {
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
	i520de61a8eab9c24(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_log2_q30`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie15757dc5dbf0ac9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie15d3e85dd103af0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v26: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v64: u32;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie19ea14ffbea8873(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

