//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_bound`, called.
pub(super) unsafe extern "C" fn idaa9f43c95795574(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe extern "C" fn idacb5530e66b43cd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v25: R<2>;
	let mut v56: R<2>;
	let mut v69: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<4>;
	let mut v97: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u64;
	let mut v198: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v195: u32;
	let mut v262: u64;
	let mut v263: bool;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v213: bool;
	let mut v219: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v216: R<2>;
	let mut v220: R<4>;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v291: bool;
	let mut v250: u32;
	let mut v293: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v298: u32;
	let mut v300: u32;
	let mut v306: u32;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v799: R<2>;
	let mut v800: u32;
	let mut v801: R<4>;
	let mut v804: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v323: bool;
	let mut v802: bool;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v325: R<2>;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v364: R<2>;
	let mut v819: R<2>;
	let mut v343: u32;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v810: R<2>;
	let mut v811: u32;
	let mut v812: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v980: R<2>;
	let mut v355: u32;
	let mut v361: u32;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v427: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v873: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v883: R<4>;
	let mut v975: u32;
	let mut v976: R<2>;
	let mut v402: R<2>;
	let mut v432: bool;
	let mut v428: R<2>;
	let mut v833: u32;
	let mut v840: u32;
	let mut v843: R<2>;
	let mut v846: R<2>;
	let mut v884: bool;
	let mut v977: u32;
	let mut v381: u32;
	let mut v387: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v886: u32;
	let mut v887: R<2>;
	let mut v888: R<4>;
	let mut v965: u32;
	let mut v987: bool;
	let mut v1004: R<2>;
	let mut v1071: u32;
	let mut v1072: R<4>;
	let mut v1074: R<4>;
	let mut v396: u32;
	let mut v397: u64;
	let mut v416: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: bool;
	let mut v851: u32;
	let mut v852: u32;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v991: u32;
	let mut v997: u64;
	let mut v1001: R<2>;
	let mut v1005: R<4>;
	let mut v1006: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: bool;
	let mut v412: u32;
	let mut v405: u64;
	let mut v406: u64;
	let mut v410: u32;
	let mut v419: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v900: u32;
	let mut v907: u32;
	let mut v910: R<2>;
	let mut v913: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<4>;
	let mut v1016: R<2>;
	let mut v1019: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1027: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<4>;
	let mut v1033: R<4>;
	let mut v1034: R<4>;
	let mut v1035: R<4>;
	let mut v1036: R<4>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1044: R<2>;
	let mut v1093: R<2>;
	let mut v1351: u64;
	let mut v1352: u64;
	let mut v414: R<2>;
	let mut v458: R<2>;
	let mut v459: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v861: u32;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1050: R<2>;
	let mut v1052: R<4>;
	let mut v1056: R<2>;
	let mut v1078: u32;
	let mut v1079: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: bool;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v474: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v1059: u32;
	let mut v1080: R<4>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<4>;
	let mut v1086: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: bool;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1174: u32;
	let mut v1175: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1182: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v1106: R<4>;
	let mut v1107: R<2>;
	let mut v1108: R<4>;
	let mut v1109: R<4>;
	let mut v1110: R<4>;
	let mut v1111: R<4>;
	let mut v1112: R<4>;
	let mut v1113: R<2>;
	let mut v1115: R<2>;
	let mut v1118: R<2>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v934: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v944: R<2>;
	let mut v945: R<4>;
	let mut v1119: u32;
	let mut v1184: u32;
	let mut v1185: R<2>;
	let mut v1186: R<4>;
	let mut v1343: u32;
	let mut v490: u32;
	let mut v566: u32;
	let mut v592: u64;
	let mut v593: bool;
	let mut v947: u32;
	let mut v948: u32;
	let mut v950: R<2>;
	let mut v951: u32;
	let mut v954: R<4>;
	let mut v1125: bool;
	let mut v1187: R<4>;
	let mut v1188: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v509: bool;
	let mut v597: R<2>;
	let mut v957: u32;
	let mut v1129: R<2>;
	let mut v1132: R<2>;
	let mut v1122: u32;
	let mut v1199: R<4>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1205: bool;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<4>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v513: bool;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: R<2>;
	let mut v605: u32;
	let mut v1134: R<2>;
	let mut v1136: u32;
	let mut v1143: u32;
	let mut v1144: u32;
	let mut v1148: u32;
	let mut v1149: bool;
	let mut v1215: R<4>;
	let mut v1216: R<2>;
	let mut v1217: R<4>;
	let mut v1218: R<4>;
	let mut v1219: R<4>;
	let mut v1220: R<4>;
	let mut v1221: R<4>;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1213: bool;
	let mut v558: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v524: u32;
	let mut v606: bool;
	let mut v1160: u32;
	let mut v1154: u32;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1230: bool;
	let mut v1252: u32;
	let mut v1256: R<2>;
	let mut v1257: R<4>;
	let mut v529: u32;
	let mut v532: u32;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v1155: u32;
	let mut v1156: u32;
	let mut v1157: u32;
	let mut v1158: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<4>;
	let mut v1234: R<2>;
	let mut v1237: R<2>;
	let mut v1239: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1246: R<2>;
	let mut v1249: R<4>;
	let mut v1259: R<2>;
	let mut v1261: u32;
	let mut v1268: u32;
	let mut v1269: u32;
	let mut v1273: u32;
	let mut v1274: bool;
	let mut v1277: u32;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v1282: u32;
	let mut v1335: u32;
	let mut v536: bool;
	let mut v629: u32;
	let mut v1283: u32;
	let mut v1284: u32;
	let mut v1285: u32;
	let mut v1288: u32;
	let mut v1294: u64;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1301: R<2>;
	let mut v1304: R<4>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v632: R<2>;
	let mut v633: u32;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v1307: u32;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v544: R<2>;
	let mut v636: u32;
	let mut v638: u32;
	let mut v643: u32;
	let mut v647: u32;
	let mut v648: bool;
	let mut v1312: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1317: u32;
	let mut v1323: u64;
	let mut v1327: R<2>;
	let mut v1328: R<2>;
	let mut v1330: R<2>;
	let mut v1332: R<4>;
	let mut v662: u32;
	let mut v786: u32;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v681: bool;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v685: bool;
	let mut v778: u32;
	let mut v687: u32;
	let mut v688: u32;
	let mut v690: R<2>;
	let mut v695: u32;
	let mut v696: u64;
	let mut v698: u32;
	let mut v703: u32;
	let mut v706: u32;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v717: R<2>;
	let mut v719: R<4>;
	let mut v722: R<2>;
	let mut v726: R<2>;
	let mut v730: R<2>;
	let mut v732: R<4>;
	let mut v749: R<2>;
	let mut v750: u32;
	let mut v751: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: u32;
	let mut v767: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v775: u32;
	v25 = k;
	v56 = R([vdupq_n_u32(0); 2]);
	v69 = 0u32;
	v88 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3 as u64)) as *const u32).read_unaligned();
	v92 = (fp as u64).wrapping_add(7936);
	v93 = (fp as u64).wrapping_add(49664);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(32768), v25[0], v25[1], v92.wrapping_sub(v93));
	v96 = fla((fp as u64).wrapping_add(7936), 176);
	v97 = (l64(v96)[first(&v25) & 7] as u64);
	core::ptr::copy((v97 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	v99 = i21caf6f2fed31640(cx, fp.wrapping_add(32768), v25[0], v25[1], a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = i7ae4700ab417ae6a(cx, fp.wrapping_add(32768), v25[0], v25[1], v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v88) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v90) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v91) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v25, v140);
			v142 = bic_r(v25, v141);
			v143 = any(&v142);
			if v143 {
				v146 = cne_r(v133, splat(0u32 as u32));
				v147 = and_r(v142, v146);
				v148 = orr_r(v141, v147);
				v149 = bic_r(v142, v148);
				v150 = any(&v149);
				if v150 {
					'b16: {
						v154 = (((v107.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v155 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v154);
						v157 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v158 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v157);
						v160 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v161 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v160);
						v163 = (((v107.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v164 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v163);
						v166 = (((v107.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v167 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v166);
						v169 = (((v107.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v170 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v169);
						v171 = (((v110 as u64)) as *const u32).read_unaligned();
						v173 = (((v110.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v177 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v178 = v107.wrapping_add(56u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v179);
						v181 = v107.wrapping_add(60u64);
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v182);
						v185 = (((v107.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v186 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v185);
						v187 = (fp as u64).wrapping_add(22784);
						v188 = (fp as u64).wrapping_add(36352);
						i081d401539a55405(cx, fp.wrapping_add(32768), v149[0], v149[1], v107, v180, v183, 5u32, v173, 2u32, v186, v187.wrapping_sub(v188));
						if v150 {
							if ((0u32 < v177)) {
								(v193, v194) = (0u32, splat(0u32 as u32));
								'l17: loop {
									'b25: {
										v195 = i20f49fc1ce9d7c95(cx, fp.wrapping_add(32768), v149[0], v149[1], v155, v164, v167, v193, v171, v173);
										if ((v195 != 4294967295u32)) {
											v213 = i8ea474eead518ade(cx, fp.wrapping_add(32768), v149[0], v149[1], v155, v164, v167, v193, v171);
											if v213 {
												v216 = add_r(v194, splat(1u32 as u32));
												v219 = v216;
												break 'b25;
											} else {
												v219 = v194;
												break 'b25;
											}
										} else {
											v219 = v194;
											break 'b25;
										}
									}
									'b32: {
										v220 = fla((fp as u64).wrapping_add(26880), 24);
										v221 = (l64(v220)[first(&v149) & 7] as u64);
										v222 = ib736664202ff488b(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v155, v158, v161, v164, v187, v167, v170, v193, v171, v173, v221);
										v223 = (v222 != 4294967295u32);
										if v223 {
											v225 = fla((fp as u64).wrapping_add(26884), 24);
											v226 = ld_u32(((fp as u64).wrapping_add(26884)) as *const u8, iota(0), 24);
											v227 = (((fp as u64).wrapping_add(26884).wrapping_add(first(&v149) as u64 * 24)) as *const u32).read_unaligned();
											v228 = fla((fp as u64).wrapping_add(33792), 1);
											v229 = fla((fp as u64).wrapping_add(34560), 8);
											v230 = fla((fp as u64).wrapping_add(34048), 1);
											v231 = fla((fp as u64).wrapping_add(34816), 8);
											v232 = fla((fp as u64).wrapping_add(34304), 1);
											v233 = (l64(v228)[first(&v149) & 7] as u64);
											v234 = (l64(v229)[first(&v149) & 7] as u64);
											v235 = (l64(v230)[first(&v149) & 7] as u64);
											v236 = (l64(v231)[first(&v149) & 7] as u64);
											v237 = (l64(v232)[first(&v149) & 7] as u64);
											v238 = i2ec1c52ed924adfc(cx, fp.wrapping_add(35840), v149[0], v149[1], v170, v222, v227, v175, v233, v234, v235, v236, v237);
											v239 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
											v240 = ((((fp as u64).wrapping_add(34304).wrapping_add(first(&v149) as u64 * 1)) as *const u8).read_unaligned() != 0);
											v241 = bsl_r(v149, splat(if v240 { u32::MAX } else { 0 }), splat(if v223 { u32::MAX } else { 0 }));
											v244 = v241;
											break 'b32;
										} else {
											v244 = splat(if v223 { u32::MAX } else { 0 });
											break 'b32;
										}
									}
									v245 = v244;
									v246 = and_r(v149, v245);
									v248 = bsl_r(v246, add_r(v219, splat(1u32 as u32)), v219);
									if v150 {
										v250 = v193.wrapping_add(1u32);
										if v150 {
											if ((v250 < v177)) {
												(v193, v194) = (v250, v248);
												continue 'l17;
											} else {
												v198 = v248;
												break 'b16;
											}
										} else {
											v198 = v248;
											break 'b16;
										}
									} else {
										v198 = v248;
										break 'b16;
									}
								}
							} else {
								v198 = splat(0u32 as u32);
								break 'b16;
							}
						} else {
							v198 = splat(0u32 as u32);
							break 'b16;
						}
					}
					'b22: {
						v199 = (((v178 as u64)) as *const u32).read_unaligned();
						v200 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v149[0], v149[1], v92, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v262 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 2])))[first(&v205) & 7] as u64);
							v263 = i03eb0679bee478b4(cx, fp.wrapping_add(32768), v205[0], v205[1], v118, 14u32, v262);
							v265 = bsl_r(v205, splat(if ((!v263)) { u32::MAX } else { 0 }), v203);
							v268 = v265;
							break 'b22;
						} else {
							v268 = v203;
							break 'b22;
						}
					}
					v269 = v268;
					v270 = and_r(v149, v269);
					v271 = orr_r(v148, v270);
					v272 = bic_r(v149, v271);
					v273 = any(&v272);
					if v273 {
						'b35: {
							v275 = (((v178 as u64)) as *const u32).read_unaligned();
							v276 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v272[0], v272[1], v92, v275);
							v278 = (((v276.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v278 != 0u32)) {
								v282 = v276.wrapping_add(360u64);
								v283 = (((v282 as u64)) as *const u32).read_unaligned();
								if ((v283 == 0u32)) {
									'b45: {
										if v273 {
											(v293, v294, v295, v296) = (v272, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l44: loop {
												'b56: {
													v298 = v173.wrapping_mul(8u32).wrapping_add(v294);
													v300 = (((base_on(&v293, (v164.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v306 = (((base_on(&v293, (v164.wrapping_add(((v300.wrapping_add(128u32.wrapping_mul(v298)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													if ((!((v306 != 0u32)))) {
														(v317, v318) = (v295, v296);
														break 'b56;
													} else {
														v323 = any(&v293);
														if v323 {
															v325 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v295);
															v330 = (((v107.wrapping_add((((5u32.wrapping_add(v294) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v331 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v293[0], v293[1], v92, v330);
															v333 = (((v331.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
															if ((v333 == 810440018u32)) {
																v338 = (((v331.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																v340 = bsl_r(v293, add_r(v296, splat(v338 as u32)), v296);
																(v317, v318) = (v325, v340);
																break 'b56;
															} else {
																(v317, v318) = (v325, v296);
																break 'b56;
															}
														} else {
															(v317, v318) = (v295, v296);
															break 'b56;
														}
													}
												}
												v319 = bic_r(v293, v271);
												v320 = any(&v319);
												if v320 {
													v343 = v294.wrapping_add(1u32);
													if v320 {
														if ((v343 < 8u32)) {
															(v293, v294, v295, v296) = (v319, v343, v317, v318);
															continue 'l44;
														} else {
															(v310, v311) = (v318, v317);
															break 'b45;
														}
													} else {
														(v310, v311) = (v318, v317);
														break 'b45;
													}
												} else {
													(v310, v311) = (v318, v317);
													break 'b45;
												}
											}
										} else {
											(v310, v311) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b45;
										}
									}
									v312 = bic_r(v272, v271);
									v313 = any(&v312);
									if v313 {
										'b71: {
											if v313 {
												v369 = v164.wrapping_add(320u64);
												v370 = (((v369 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v370)) {
													(v353, v354) = (0u32, v310);
													'l79: loop {
														'b104: {
															v355 = 8u32.wrapping_mul(v353);
															v361 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((v361 != 4294967295u32)) {
																if ((v361.checked_div(8u32).unwrap_or(0) == v173)) {
																	v381 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v387 = (((v164.wrapping_add(((v381.wrapping_add(128u32.wrapping_mul(v361)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v387 != 0u32)) {
																		'b150: {
																			v396 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v397 = (fp as u64).wrapping_add(32768);
																			core::ptr::copy((v92 as u64) as *const u8, (v397 as u64) as *mut u8, 176);
																			if ((v396 == 4294967295u32)) {
																				v412 = 0u32;
																				break 'b150;
																			} else {
																				v405 = (fp as u64).wrapping_add(38656);
																				v406 = (fp as u64).wrapping_add(50688);
																				ide13e63d023e53ae(cx, fp.wrapping_add(41984), v312[0], v312[1], v397, v396, v405.wrapping_sub(v406));
																				v410 = (((v405.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v412 = v410;
																				break 'b150;
																			}
																		}
																		v414 = bsl_r(v312, add_r(v354, splat(v412 as u32)), v354);
																		v402 = v414;
																		break 'b104;
																	} else {
																		v402 = v354;
																		break 'b104;
																	}
																} else {
																	v402 = v354;
																	break 'b104;
																}
															} else {
																v402 = v354;
																break 'b104;
															}
														}
														if v313 {
															v416 = v353.wrapping_add(1u32);
															if v313 {
																v419 = (((v369 as u64)) as *const u32).read_unaligned();
																if ((v416 < v419)) {
																	(v353, v354) = (v416, v402);
																	continue 'l79;
																} else {
																	v364 = v402;
																	break 'b71;
																}
															} else {
																v364 = v402;
																break 'b71;
															}
														} else {
															v364 = v402;
															break 'b71;
														}
													}
												} else {
													v364 = v310;
													break 'b71;
												}
											} else {
												v364 = v310;
												break 'b71;
											}
										}
										'b93: {
											v365 = v311;
											v366 = and_r(v312, v365);
											v367 = any(&v366);
											if v367 {
												(v430, v431) = (v366, splat(16u32 as u32));
												'l92: loop {
													'b122: {
														v432 = any(&v430);
														if v432 {
															v448 = clt_r(v431, mul_r(splat(2u32 as u32), v364));
															v449 = and_r(v430, v448);
															v450 = any(&v449);
															if v450 {
																v454 = bsl_r(v449, mul_r(v431, splat(2u32 as u32)), v431);
																v455 = bic_r(v449, v271);
																(v430, v431) = (v455, v454);
																continue 'l92;
															} else {
																break 'b122;
															}
														} else {
															break 'b122;
														}
													}
													'b155: {
														v434 = bic_r(v366, v271);
														v436 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v431));
														v437 = add_r(v436, splat(4u32 as u32));
														v438 = add_r(v437, splat(160u32 as u32));
														v440 = (((base_on(&v434, (v155.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
														v442 = (((base_on(&v434, (v155.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
														v443 = v440.wrapping_add(v442);
														v444 = any(&v434);
														if v444 {
															if ((0u32 < v443)) {
																(v458, v459, v460, v461) = (v434, 0u32, splat(0u32 as u32), v438);
																'l165: loop {
																	'b193: {
																		v462 = i5a40072aa96d4e53(cx, fp.wrapping_add(32768), v458[0], v458[1], v155, v459);
																		v464 = (((base_on(&v458, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																		v469 = (((base_on(&v458, (v155.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v473 = (((base_on(&v458, (v155.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v474 = any(&v458);
																		if v474 {
																			if ((1u32 < v473)) {
																				(v486, v487, v488, v489) = (v458, 1u32, v460, v461);
																				'l204: loop {
																					'b232: {
																						v490 = ic48a596a320651e5(cx, fp.wrapping_add(32768), v486[0], v486[1], v155, v164, v173, v459, v487);
																						if ((v490 == 0u32)) {
																							(v503, v504) = (v488, v489);
																							break 'b232;
																						} else {
																							v509 = ic046879144f227f5(cx, fp.wrapping_add(32768), v486[0], v486[1], v155, v164, v173, v459, v487, v490);
																							if ((!v509)) {
																								(v503, v504) = (v488, v489);
																								break 'b232;
																							} else {
																								v513 = any(&v486);
																								if v513 {
																									'b277: {
																										v521 = (((v107.wrapping_add((((5u32.wrapping_add(((v490.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v522 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v486[0], v486[1], v92, v521);
																										v524 = (((v522.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v524 == 810440018u32)) {
																											v529 = (((v522.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v532 = v529;
																											break 'b277;
																										} else {
																											v532 = 0u32;
																											break 'b277;
																										}
																									}
																									(v534, v535) = (v486, splat(16u32 as u32));
																									'l288: loop {
																										'b309: {
																											v536 = any(&v534);
																											if v536 {
																												v548 = clt_r(v535, splat(2u32.wrapping_mul(v532) as u32));
																												v549 = and_r(v534, v548);
																												v550 = any(&v549);
																												if v550 {
																													v554 = bsl_r(v549, mul_r(v535, splat(2u32 as u32)), v535);
																													v555 = bic_r(v549, v271);
																													(v534, v535) = (v555, v554);
																													continue 'l288;
																												} else {
																													break 'b309;
																												}
																											} else {
																												break 'b309;
																											}
																										}
																										v538 = bic_r(v486, v271);
																										v540 = bsl_r(v538, add_r(v488, splat(1u32 as u32)), v488);
																										v544 = bsl_r(v538, add_r(v489, mul_r(splat(4u32 as u32), add_r(v535, splat(v532 as u32)))), v489);
																										(v503, v504) = (v540, v544);
																										break 'b232;
																									}
																								} else {
																									(v503, v504) = (v488, v489);
																									break 'b232;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v486, v271);
																					v506 = any(&v505);
																					if v506 {
																						v558 = v487.wrapping_add(1u32);
																						if v506 {
																							if ((v558 < v473)) {
																								(v486, v487, v488, v489) = (v505, v558, v503, v504);
																								continue 'l204;
																							} else {
																								(v493, v494) = (v503, v504);
																								break 'b193;
																							}
																						} else {
																							(v493, v494) = (v503, v504);
																							break 'b193;
																						}
																					} else {
																						(v493, v494) = (v503, v504);
																						break 'b193;
																					}
																				}
																			} else {
																				(v493, v494) = (v460, v461);
																				break 'b193;
																			}
																		} else {
																			(v493, v494) = (v460, v461);
																			break 'b193;
																		}
																	}
																	v495 = bic_r(v458, v271);
																	v496 = any(&v495);
																	if v496 {
																		v566 = v459.wrapping_add(1u32);
																		if v496 {
																			if ((v566 < v443)) {
																				(v458, v459, v460, v461) = (v495, v566, v493, v494);
																				continue 'l165;
																			} else {
																				(v476, v477) = (v493, v494);
																				break 'b155;
																			}
																		} else {
																			(v476, v477) = (v493, v494);
																			break 'b155;
																		}
																	} else {
																		(v476, v477) = (v493, v494);
																		break 'b155;
																	}
																}
															} else {
																(v476, v477) = (splat(0u32 as u32), v438);
																break 'b155;
															}
														} else {
															(v476, v477) = (splat(0u32 as u32), v438);
															break 'b155;
														}
													}
													v478 = bic_r(v434, v271);
													v479 = any(&v478);
													if v479 {
														'b194: {
															v575 = cgt_r(v476, splat(8u32 as u32));
															v576 = and_r(v478, v575);
															v577 = any(&v576);
															if v577 {
																{ let mut b = bits(&v576); if b != 0 { let a = [(v276.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																(((v119 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v584 = orr_r(v271, v576);
																v587 = v584;
																break 'b194;
															} else {
																v587 = v271;
																break 'b194;
															}
														}
														v588 = bic_r(v478, v587);
														v589 = any(&v588);
														if v589 {
															v592 = (l64(cat_w(v477, R([vdupq_n_u32(0); 2])))[first(&v588) & 7] as u64);
															v593 = i03eb0679bee478b4(cx, fp.wrapping_add(32768), v588[0], v588[1], v118, 15u32, v592);
															if ((!v593)) {
																v597 = orr_r(v587, v588);
																v427 = v597;
																break 'b93;
															} else {
																if v589 {
																	v600 = (((v181 as u64)) as *const u32).read_unaligned();
																	v601 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v588[0], v588[1], v92, v600);
																	(v604, v605) = (v588, 0u32);
																	'l251: loop {
																		'b280: {
																			v606 = any(&v604);
																			if v606 {
																				v615 = clt_r(splat(v605 as u32), v431);
																				v616 = and_r(v604, v615);
																				v617 = any(&v616);
																				if v617 {
																					(((v601.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v605)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v625 = bic_r(v616, v587);
																					v626 = any(&v625);
																					if v626 {
																						v629 = v605.wrapping_add(1u32);
																						(v604, v605) = (v625, v629);
																						continue 'l251;
																					} else {
																						break 'b280;
																					}
																				} else {
																					break 'b280;
																				}
																			} else {
																				break 'b280;
																			}
																		}
																		'b302: {
																			(((v601.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v588)] as u32));
																			stg_u32_o((0u64.wrapping_add((v601 as u64))) as *mut u8, v436, 1, v588, v476);
																			if v589 {
																				if ((0u32 < v443)) {
																					(v632, v633, v634, v635) = (v588, 0u32, splat(0u32 as u32), v438);
																					'l310: loop {
																						'b321: {
																							v636 = i5a40072aa96d4e53(cx, fp.wrapping_add(32768), v632[0], v632[1], v155, v633);
																							v638 = (((base_on(&v632, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																							v643 = (((base_on(&v632, (v155.wrapping_add(((v638.wrapping_add(4u32.wrapping_mul(v636)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v647 = (((base_on(&v632, (v155.wrapping_add(((v643.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v648 = any(&v632);
																							if v648 {
																								if ((1u32 < v647)) {
																									(v658, v659, v660, v661) = (v632, 1u32, v634, v635);
																									'l324: loop {
																										'b331: {
																											v662 = ic48a596a320651e5(cx, fp.wrapping_add(32768), v658[0], v658[1], v155, v164, v173, v633, v659);
																											if ((v662 == 0u32)) {
																												(v675, v676) = (v660, v661);
																												break 'b331;
																											} else {
																												v681 = ic046879144f227f5(cx, fp.wrapping_add(32768), v658[0], v658[1], v155, v164, v173, v633, v659, v662);
																												if ((!v681)) {
																													(v675, v676) = (v660, v661);
																													break 'b331;
																												} else {
																													v685 = any(&v658);
																													if v685 {
																														'b346: {
																															v687 = v662.wrapping_sub(1u32);
																															v688 = (v687 & 255u32);
																															v690 = add_r(v437, mul_r(splat(20u32 as u32), v660));
																															v695 = (((v107.wrapping_add((((5u32.wrapping_add(v688) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v696 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v658[0], v658[1], v92, v695);
																															v698 = (((v696.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v698 == 810440018u32)) {
																																v703 = (((v696.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v706 = v703;
																																break 'b346;
																															} else {
																																v706 = 0u32;
																																break 'b346;
																															}
																														}
																														(v708, v709) = (v658, splat(16u32 as u32));
																														'l347: loop {
																															'b352: {
																																v710 = any(&v708);
																																if v710 {
																																	v739 = clt_r(v709, splat(2u32.wrapping_mul(v706) as u32));
																																	v740 = and_r(v708, v739);
																																	v741 = any(&v740);
																																	if v741 {
																																		v745 = bsl_r(v740, mul_r(v709, splat(2u32 as u32)), v709);
																																		v746 = bic_r(v740, v587);
																																		(v708, v709) = (v746, v745);
																																		continue 'l347;
																																	} else {
																																		break 'b352;
																																	}
																																} else {
																																	break 'b352;
																																}
																															}
																															v712 = bic_r(v658, v587);
																															v713 = add_r(v690, splat(0u32 as u32));
																															{ let i = words2(v713); stj_u32(v712, splat(v688 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v717 = add_r(v690, splat(4u32 as u32));
																															v719 = add64(splat64(v601 as u64), cat_w(v717, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v717); stj_u32(v712, splat(v687.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v722 = add_r(v690, splat(8u32 as u32));
																															{ let i = words2(v722); stj_u32(v712, v709, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v726 = add_r(v690, splat(12u32 as u32));
																															{ let i = words2(v726); stj_u32(v712, v661, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v730 = add_r(v690, splat(16u32 as u32));
																															v732 = add64(splat64(v601 as u64), cat_w(v730, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v730); stj_u32(v712, add_r(v661, mul_r(splat(4u32 as u32), v709)), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v749, v750) = (v712, 0u32);
																															'l353: loop {
																																'b358: {
																																	v751 = any(&v749);
																																	if v751 {
																																		v761 = clt_r(splat(v750 as u32), v709);
																																		v762 = and_r(v749, v761);
																																		v763 = any(&v762);
																																		if v763 {
																																			v766 = 4u32.wrapping_mul(v750);
																																			v767 = add_r(v661, splat(v766 as u32));
																																			{ let i = words2(v767); stj_u32(v762, splat(0u32 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v771 = bic_r(v762, v587);
																																			v772 = any(&v771);
																																			if v772 {
																																				v775 = v750.wrapping_add(1u32);
																																				(v749, v750) = (v771, v775);
																																				continue 'l353;
																																			} else {
																																				break 'b358;
																																			}
																																		} else {
																																			break 'b358;
																																		}
																																	} else {
																																		break 'b358;
																																	}
																																}
																																v756 = bsl_r(v712, add_r(v661, mul_r(splat(4u32 as u32), add_r(v709, splat(v706 as u32)))), v661);
																																v758 = bsl_r(v712, add_r(v660, splat(1u32 as u32)), v660);
																																(v675, v676) = (v758, v756);
																																break 'b331;
																															}
																														}
																													} else {
																														(v675, v676) = (v660, v661);
																														break 'b331;
																													}
																												}
																											}
																										}
																										v677 = bic_r(v658, v587);
																										v678 = any(&v677);
																										if v678 {
																											v778 = v659.wrapping_add(1u32);
																											if v678 {
																												if ((v778 < v647)) {
																													(v658, v659, v660, v661) = (v677, v778, v675, v676);
																													continue 'l324;
																												} else {
																													(v665, v666) = (v675, v676);
																													break 'b321;
																												}
																											} else {
																												(v665, v666) = (v675, v676);
																												break 'b321;
																											}
																										} else {
																											(v665, v666) = (v675, v676);
																											break 'b321;
																										}
																									}
																								} else {
																									(v665, v666) = (v634, v635);
																									break 'b321;
																								}
																							} else {
																								(v665, v666) = (v634, v635);
																								break 'b321;
																							}
																						}
																						v667 = bic_r(v632, v587);
																						v668 = any(&v667);
																						if v668 {
																							v786 = v633.wrapping_add(1u32);
																							if v668 {
																								if ((v786 < v443)) {
																									(v632, v633, v634, v635) = (v667, v786, v665, v666);
																									continue 'l310;
																								} else {
																									break 'b302;
																								}
																							} else {
																								break 'b302;
																							}
																						} else {
																							break 'b302;
																						}
																					}
																				} else {
																					break 'b302;
																				}
																			} else {
																				break 'b302;
																			}
																		}
																		v650 = bic_r(v588, v587);
																		v651 = any(&v650);
																		if v651 {
																			(((v282 as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v650)] as u32));
																			v427 = v587;
																			break 'b93;
																		} else {
																			v427 = v587;
																			break 'b93;
																		}
																	}
																} else {
																	v427 = v587;
																	break 'b93;
																}
															}
														} else {
															v427 = v587;
															break 'b93;
														}
													} else {
														v427 = v271;
														break 'b93;
													}
												}
											} else {
												v427 = v271;
												break 'b93;
											}
										}
										v428 = bic_r(v312, v427);
										(v289, v290) = (v428, v427);
										break 'b35;
									} else {
										(v289, v290) = (v312, v271);
										break 'b35;
									}
								} else {
									(v289, v290) = (v272, v271);
									break 'b35;
								}
							} else {
								(v289, v290) = (v272, v271);
								break 'b35;
							}
						}
						v291 = any(&v289);
						if v291 {
							'b55: {
								if v291 {
									(v799, v800, v801) = (v289, 0u32, splat64(0u64 as u64));
									'l54: loop {
										'b74: {
											v802 = any(&v799);
											if v802 {
												if ((0u32 < v177)) {
													(v810, v811, v812) = (v799, 0u32, splat(0u32 as u32));
													'l82: loop {
														'b107: {
															v813 = ide434aed0b0eb0e7(cx, fp.wrapping_add(32768), v810[0], v810[1], v92, v155, v158, v161, v164, v187, v167, v170, v811, v171, v173);
															v814 = cne_r(v813, splat(4294967295u32 as u32));
															v815 = v814;
															v816 = and_r(v810, v815);
															v817 = any(&v816);
															if v817 {
																v833 = i68bd8d8e7e511d7d(cx, fp.wrapping_add(34816), v816[0], v816[1], v155, v164, v167, v811, v171);
																v840 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v833).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v843 = bsl_r(v816, splat(if ((v840.checked_rem(8u32).unwrap_or(0) == v800)) { u32::MAX } else { 0 }), v814);
																v846 = v843;
																break 'b107;
															} else {
																v846 = v814;
																break 'b107;
															}
														}
														'b139: {
															v847 = v846;
															v848 = and_r(v810, v847);
															v849 = any(&v848);
															if v849 {
																v851 = (words2(v813)[first(&v848) & 7] as u32);
																v852 = iaf9e52f29bd837b4(cx, fp.wrapping_add(32768), v848[0], v848[1], v170, v851);
																v854 = bsl_r(v848, add_r(v812, splat(v852 as u32)), v812);
																v857 = v854;
																break 'b139;
															} else {
																v857 = v812;
																break 'b139;
															}
														}
														v858 = bic_r(v810, v290);
														v859 = any(&v858);
														if v859 {
															v861 = v811.wrapping_add(1u32);
															if v859 {
																if ((v861 < v177)) {
																	(v810, v811, v812) = (v858, v861, v857);
																	continue 'l82;
																} else {
																	v819 = v857;
																	break 'b74;
																}
															} else {
																v819 = v857;
																break 'b74;
															}
														} else {
															v819 = v857;
															break 'b74;
														}
													}
												} else {
													v819 = splat(0u32 as u32);
													break 'b74;
												}
											} else {
												v819 = splat(0u32 as u32);
												break 'b74;
											}
										}
										'b98: {
											v820 = bic_r(v799, v290);
											v822 = ceq_r(v819, splat(0u32 as u32));
											v823 = and_r(v820, v822);
											v824 = bic_r(v820, v823);
											v825 = bic_r(v824, v290);
											v826 = any(&v825);
											if v826 {
												v873 = (((v107.wrapping_add((((5u32.wrapping_add(v800) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v874 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v825[0], v825[1], v92, v873);
												v875 = (words2(v819)[first(&v825) & 7] as u32);
												v876 = i6199b5fa881817f1(cx, fp.wrapping_add(32768), v825[0], v825[1], v874, v875);
												v878 = ceq_r(v876, splat(4294967295u32 as u32));
												v879 = bic_r(v825, v878);
												v880 = bsl_r(v879, v876, splat(268435455u32 as u32));
												if v826 {
													if ((0u32 < v177)) {
														(v886, v887, v888) = (0u32, v880, v801);
														'l125: loop {
															'b158: {
																v889 = ide434aed0b0eb0e7(cx, fp.wrapping_add(32768), v825[0], v825[1], v92, v155, v158, v161, v164, v187, v167, v170, v886, v171, v173);
																v890 = ceq_r(v889, splat(4294967295u32 as u32));
																v891 = v890;
																v892 = bic_r(v825, v891);
																v893 = any(&v892);
																if v893 {
																	v900 = i68bd8d8e7e511d7d(cx, fp.wrapping_add(34816), v892[0], v892[1], v155, v164, v167, v886, v171);
																	v907 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v900).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v910 = bsl_r(v892, splat(if ((v907.checked_rem(8u32).unwrap_or(0) != v800)) { u32::MAX } else { 0 }), v890);
																	v913 = v910;
																	break 'b158;
																} else {
																	v913 = v890;
																	break 'b158;
																}
															}
															'b183: {
																v914 = v913;
																v915 = bic_r(v825, v914);
																v916 = any(&v915);
																if v916 {
																	v918 = (words2(v889)[first(&v915) & 7] as u32);
																	v919 = iaf9e52f29bd837b4(cx, fp.wrapping_add(32768), v915[0], v915[1], v170, v918);
																	v921 = bsl_r(v915, splat(if ((v919 == 0u32)) { u32::MAX } else { 0 }), v913);
																	v924 = v921;
																	break 'b183;
																} else {
																	v924 = v913;
																	break 'b183;
																}
															}
															'b211: {
																v925 = v924;
																v926 = and_r(v825, v925);
																v927 = bic_r(v825, v926);
																v928 = bic_r(v927, v290);
																v929 = any(&v928);
																if v929 {
																	v934 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v889), splat(3u32 as u32))));
																	{ let i = words2(v934); stj_u32(v928, v887, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v939 = cne_r(v887, splat(268435455u32 as u32));
																	v940 = and_r(v928, v939);
																	v941 = any(&v940);
																	if v941 {
																		v947 = (words2(v889)[first(&v940) & 7] as u32);
																		v948 = iaf9e52f29bd837b4(cx, fp.wrapping_add(32768), v940[0], v940[1], v170, v947);
																		v950 = bsl_r(v940, add_r(v887, splat(v948 as u32)), v887);
																		v951 = iaf9e52f29bd837b4(cx, fp.wrapping_add(32768), v940[0], v940[1], v170, v947);
																		v954 = bsl_w(v940, add64(v888, splat64(((v951 as u64)) as u64)), v888);
																		(v944, v945) = (v950, v954);
																		break 'b211;
																	} else {
																		(v944, v945) = (v887, v888);
																		break 'b211;
																	}
																} else {
																	(v944, v945) = (v887, v888);
																	break 'b211;
																}
															}
															if v826 {
																v957 = v886.wrapping_add(1u32);
																if v826 {
																	if ((v957 < v177)) {
																		(v886, v887, v888) = (v957, v944, v945);
																		continue 'l125;
																	} else {
																		v883 = v945;
																		break 'b98;
																	}
																} else {
																	v883 = v945;
																	break 'b98;
																}
															} else {
																v883 = v945;
																break 'b98;
															}
														}
													} else {
														v883 = v801;
														break 'b98;
													}
												} else {
													v883 = v801;
													break 'b98;
												}
											} else {
												v883 = v801;
												break 'b98;
											}
										}
										v884 = any(&v820);
										if v884 {
											v965 = v800.wrapping_add(1u32);
											if v884 {
												if ((v965 < 8u32)) {
													(v799, v800, v801) = (v820, v965, v883);
													continue 'l54;
												} else {
													v804 = v883;
													break 'b55;
												}
											} else {
												v804 = v883;
												break 'b55;
											}
										} else {
											v804 = v883;
											break 'b55;
										}
									}
								} else {
									v804 = splat64(0u64 as u64);
									break 'b55;
								}
							}
							v805 = bic_r(v289, v290);
							v806 = any(&v805);
							if v806 {
								'b87: {
									if v806 {
										if ((0u32 < v177)) {
											(v975, v976) = (0u32, splat(v202 as u32));
											'l99: loop {
												'b130: {
													v977 = i20f49fc1ce9d7c95(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v164, v167, v975, v171, v173);
													if ((v977 != 4294967295u32)) {
														v987 = i8ea474eead518ade(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v164, v167, v975, v171);
														if v987 {
															v991 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v997 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v991.wrapping_mul(v975).wrapping_add(3u32))) as u64)));
															(((v997 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v976))[last(&v805)] as u32));
															v1001 = bsl_r(v805, add_r(v976, splat(1u32 as u32)), v976);
															v1004 = v1001;
															break 'b130;
														} else {
															v1004 = v976;
															break 'b130;
														}
													} else {
														v1004 = v976;
														break 'b130;
													}
												}
												'b161: {
													v1005 = fla((fp as u64).wrapping_add(27392), 24);
													v1006 = { let c0: R<4> = splat64(v92 as u64); let c1: R<4> = splat64(v155 as u64); let c2: R<4> = splat64(v158 as u64); let c3: R<4> = splat64(v161 as u64); let c4: R<4> = splat64(v164 as u64); let c5: R<4> = splat64(v187 as u64); let c6: R<4> = splat64(v167 as u64); let c7: R<4> = splat64(v170 as u64); let c8: R<2> = splat(v975 as u32); i96ec289089ad4944(cx, fp.wrapping_add(32768), v805[0], v805[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], c8[0], c8[1], v171, v173, v1005[0], v1005[1], v1005[2], v1005[3]) };
													v1008 = ceq_r(v1006, splat(4294967295u32 as u32));
													v1009 = and_r(v805, v1008);
													v1010 = bic_r(v805, v1009);
													v1011 = bic_r(v1010, v290);
													v1012 = any(&v1011);
													if v1012 {
														v1014 = { let c0: R<4> = splat64(v170 as u64); if52a8bb1fb8a9c15(cx, fp.wrapping_add(32768), v1011[0], v1011[1], c0[0], c0[1], c0[2], c0[3], v1006[0], v1006[1]) };
														v1015 = fla((fp as u64).wrapping_add(27396), 24);
														v1016 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1019 = add_r(v1014, mul_r(splat(8u32 as u32), add_r(v1016, splat(9u32 as u32))));
														{ let i = words2(v1019); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1023 = { let c0: R<4> = splat64(v170 as u64); if52a8bb1fb8a9c15(cx, fp.wrapping_add(32768), v1011[0], v1011[1], c0[0], c0[1], c0[2], c0[3], v1006[0], v1006[1]) };
														v1024 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1027 = add_r(v1023, mul_r(splat(8u32 as u32), add_r(v1024, splat(10u32 as u32))));
														{ let i = words2(v1027); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1031 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1032 = fla((fp as u64).wrapping_add(33792), 1);
														v1033 = fla((fp as u64).wrapping_add(34560), 8);
														v1034 = fla((fp as u64).wrapping_add(34048), 1);
														v1035 = fla((fp as u64).wrapping_add(34816), 8);
														v1036 = fla((fp as u64).wrapping_add(34304), 1);
														v1037 = { let c0: R<4> = splat64(v170 as u64); ifdb8e950b37f113d(cx, fp.wrapping_add(35840), v1011[0], v1011[1], c0[0], c0[1], c0[2], c0[3], v1006[0], v1006[1], v1031[0], v1031[1], v175, v1032[0], v1032[1], v1032[2], v1032[3], v1033[0], v1033[1], v1033[2], v1033[3], v1034[0], v1034[1], v1034[2], v1034[3], v1035[0], v1035[1], v1035[2], v1035[3], v1036[0], v1036[1], v1036[2], v1036[3]) };
														v1038 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
														v1039 = v1038;
														v1040 = and_r(v1011, v1039);
														v1041 = any(&v1040);
														if v1041 {
															v1046 = { let c0: R<4> = splat64(v170 as u64); if52a8bb1fb8a9c15(cx, fp.wrapping_add(32768), v1040[0], v1040[1], c0[0], c0[1], c0[2], c0[3], v1006[0], v1006[1]) };
															v1047 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
															v1050 = add_r(v1046, mul_r(splat(8u32 as u32), add_r(v1047, splat(10u32 as u32))));
															v1052 = add64(splat64(v170 as u64), cat_w(v1050, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1050); stj_u64(v1040, cat_w(v1004, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1056 = bsl_r(v1040, add_r(v1004, splat(1u32 as u32)), v1004);
															v1044 = v1056;
															break 'b161;
														} else {
															v1044 = v1004;
															break 'b161;
														}
													} else {
														v1044 = v1004;
														break 'b161;
													}
												}
												if v806 {
													v1059 = v975.wrapping_add(1u32);
													if v806 {
														if ((v1059 < v177)) {
															(v975, v976) = (v1059, v1044);
															continue 'l99;
														} else {
															v980 = v1044;
															break 'b87;
														}
													} else {
														v980 = v1044;
														break 'b87;
													}
												} else {
													v980 = v1044;
													break 'b87;
												}
											}
										} else {
											v980 = splat(v202 as u32);
											break 'b87;
										}
									} else {
										v980 = splat(v202 as u32);
										break 'b87;
									}
								}
								if v806 {
									'b132: {
										(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v980)[last(&v805)] as u32));
										if v806 {
											(v1071, v1072) = (0u32, v804);
											'l131: loop {
												'b164: {
													if v806 {
														if ((0u32 < v177)) {
															(v1078, v1079) = (0u32, splat(0u32 as u32));
															'l174: loop {
																'b199: {
																	v1080 = fla((fp as u64).wrapping_add(27904), 24);
																	v1081 = { let c0: R<4> = splat64(v92 as u64); let c1: R<4> = splat64(v155 as u64); let c2: R<4> = splat64(v158 as u64); let c3: R<4> = splat64(v161 as u64); let c4: R<4> = splat64(v164 as u64); let c5: R<4> = splat64(v187 as u64); let c6: R<4> = splat64(v167 as u64); let c7: R<4> = splat64(v170 as u64); let c8: R<2> = splat(v1078 as u32); i96ec289089ad4944(cx, fp.wrapping_add(32768), v805[0], v805[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], c8[0], c8[1], v171, v173, v1080[0], v1080[1], v1080[2], v1080[3]) };
																	v1082 = cne_r(v1081, splat(4294967295u32 as u32));
																	v1083 = v1082;
																	v1084 = and_r(v805, v1083);
																	v1085 = fla((fp as u64).wrapping_add(27920), 24);
																	v1086 = ld_u32(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 24);
																	v1089 = and_r(v1082, ceq_r(v1086, splat(v1071 as u32)));
																	v1090 = and_r(v805, v1089);
																	v1091 = any(&v1090);
																	if v1091 {
																		v1106 = fla((fp as u64).wrapping_add(27908), 24);
																		v1107 = ld_u32(((fp as u64).wrapping_add(27908)) as *const u8, iota(0), 24);
																		v1108 = fla((fp as u64).wrapping_add(33792), 1);
																		v1109 = fla((fp as u64).wrapping_add(34560), 8);
																		v1110 = fla((fp as u64).wrapping_add(34048), 1);
																		v1111 = fla((fp as u64).wrapping_add(34816), 8);
																		v1112 = fla((fp as u64).wrapping_add(34304), 1);
																		v1113 = { let c0: R<4> = splat64(v170 as u64); ifdb8e950b37f113d(cx, fp.wrapping_add(35840), v1090[0], v1090[1], c0[0], c0[1], c0[2], c0[3], v1081[0], v1081[1], v1107[0], v1107[1], v175, v1108[0], v1108[1], v1108[2], v1108[3], v1109[0], v1109[1], v1109[2], v1109[3], v1110[0], v1110[1], v1110[2], v1110[3], v1111[0], v1111[1], v1111[2], v1111[3], v1112[0], v1112[1], v1112[2], v1112[3]) };
																		v1115 = bsl_r(v1090, add_r(v1079, v1113), v1079);
																		v1118 = v1115;
																		break 'b199;
																	} else {
																		v1118 = v1079;
																		break 'b199;
																	}
																}
																'b241: {
																	'b227: {
																		v1119 = i20f49fc1ce9d7c95(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v164, v167, v1078, v171, v173);
																		if ((v1119 == v1071)) {
																			v1125 = i8ea474eead518ade(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v164, v167, v1078, v171);
																			if ((!v1125)) {
																				v1129 = add_r(v1118, splat(1u32 as u32));
																				v1132 = v1129;
																				break 'b241;
																			} else {
																				break 'b227;
																			}
																		} else {
																			break 'b227;
																		}
																	}
																	v1122 = i0e41154ee14df17a(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v164, v167, v1078, v171, v173);
																	if ((v1122 == v1071)) {
																		'b269: {
																			v1134 = ib486364dcee444ee(cx, fp.wrapping_add(32768), v805[0], v805[1], v92, v155, v158, v161, v164, v187, v167, v170, v1078, v171, v173);
																			v1136 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																			v1143 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1136.wrapping_mul(v1078).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v1144 = ib7895ca422e7f5ad(cx, fp.wrapping_add(32768), v805[0], v805[1], v155, v1143, v171);
																			v1148 = (((v155.wrapping_add(((v1144.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v1149 = iba7d5b6a6325eb48(cx, fp.wrapping_add(33792), v805[0], v805[1], v155, v1144);
																			if v1149 {
																				v1154 = 1u32;
																				break 'b269;
																			} else {
																				v1154 = 0u32;
																				break 'b269;
																			}
																		}
																		v1155 = v1148.wrapping_sub(v1154);
																		v1156 = (words2(v1134)[first(&v805) & 7] as u32);
																		v1157 = ic5390c68dc4601dd(cx, fp.wrapping_add(32768), v805[0], v805[1], v170, v167, v1078, v1156, v1155);
																		v1158 = add_r(v1118, splat(v1157 as u32));
																		v1132 = v1158;
																		break 'b241;
																	} else {
																		v1132 = v1118;
																		break 'b241;
																	}
																}
																if v806 {
																	v1160 = v1078.wrapping_add(1u32);
																	if v806 {
																		if ((v1160 < v177)) {
																			(v1078, v1079) = (v1160, v1132);
																			continue 'l174;
																		} else {
																			v1093 = v1132;
																			break 'b164;
																		}
																	} else {
																		v1093 = v1132;
																		break 'b164;
																	}
																} else {
																	v1093 = v1132;
																	break 'b164;
																}
															}
														} else {
															v1093 = splat(0u32 as u32);
															break 'b164;
														}
													} else {
														v1093 = splat(0u32 as u32);
														break 'b164;
													}
												}
												'b190: {
													v1095 = ceq_r(v1093, splat(0u32 as u32));
													v1096 = and_r(v805, v1095);
													v1097 = bic_r(v805, v1096);
													v1098 = bic_r(v1097, v290);
													v1099 = any(&v1098);
													if v1099 {
														v1172 = (((v107.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v1173 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v1098[0], v1098[1], v92, v1172);
														v1174 = (words2(v1093)[first(&v1098) & 7] as u32);
														v1175 = i6199b5fa881817f1(cx, fp.wrapping_add(32768), v1098[0], v1098[1], v1173, v1174);
														v1177 = ceq_r(v1175, splat(4294967295u32 as u32));
														v1178 = bic_r(v1098, v1177);
														v1179 = bsl_r(v1178, v1175, splat(268435455u32 as u32));
														if v1099 {
															if ((0u32 < v177)) {
																(v1184, v1185, v1186) = (0u32, v1179, v1072);
																'l214: loop {
																	'b246: {
																		v1187 = fla((fp as u64).wrapping_add(28416), 24);
																		v1188 = { let c0: R<4> = splat64(v92 as u64); let c1: R<4> = splat64(v155 as u64); let c2: R<4> = splat64(v158 as u64); let c3: R<4> = splat64(v161 as u64); let c4: R<4> = splat64(v164 as u64); let c5: R<4> = splat64(v187 as u64); let c6: R<4> = splat64(v167 as u64); let c7: R<4> = splat64(v170 as u64); let c8: R<2> = splat(v1184 as u32); i96ec289089ad4944(cx, fp.wrapping_add(32768), v1098[0], v1098[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], c8[0], c8[1], v171, v173, v1187[0], v1187[1], v1187[2], v1187[3]) };
																		v1190 = cne_r(v1188, splat(4294967295u32 as u32));
																		v1191 = and_r(v1098, v1190);
																		v1192 = any(&v1191);
																		if v1192 {
																			'b258: {
																				v1199 = fla((fp as u64).wrapping_add(28432), 24);
																				v1200 = ld_u32(((fp as u64).wrapping_add(28432)) as *const u8, iota(0), 24);
																				v1202 = ceq_r(v1200, splat(v1071 as u32));
																				v1203 = and_r(v1191, v1202);
																				v1204 = bic_r(v1191, v1202);
																				v1205 = any(&v1203);
																				if v1205 {
																					v1215 = fla((fp as u64).wrapping_add(28420), 24);
																					v1216 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																					v1217 = fla((fp as u64).wrapping_add(33792), 1);
																					v1218 = fla((fp as u64).wrapping_add(34560), 8);
																					v1219 = fla((fp as u64).wrapping_add(34048), 1);
																					v1220 = fla((fp as u64).wrapping_add(34816), 8);
																					v1221 = fla((fp as u64).wrapping_add(34304), 1);
																					v1222 = { let c0: R<4> = splat64(v170 as u64); ifdb8e950b37f113d(cx, fp.wrapping_add(35840), v1203[0], v1203[1], c0[0], c0[1], c0[2], c0[3], v1188[0], v1188[1], v1216[0], v1216[1], v175, v1217[0], v1217[1], v1217[2], v1217[3], v1218[0], v1218[1], v1218[2], v1218[3], v1219[0], v1219[1], v1219[2], v1219[3], v1220[0], v1220[1], v1220[2], v1220[3], v1221[0], v1221[1], v1221[2], v1221[3]) };
																					v1225 = v1222;
																					break 'b258;
																				} else {
																					v1225 = splat(v69 as u32);
																					break 'b258;
																				}
																			}
																			v1226 = bsl_r(v1204, splat(0u32 as u32), v1225);
																			v1228 = cgt_r(v1226, splat(0u32 as u32));
																			v1229 = and_r(v1191, v1228);
																			v1230 = any(&v1229);
																			if v1230 {
																				v1232 = { let c0: R<4> = splat64(v170 as u64); if52a8bb1fb8a9c15(cx, fp.wrapping_add(32768), v1229[0], v1229[1], c0[0], c0[1], c0[2], c0[3], v1188[0], v1188[1]) };
																				v1233 = fla((fp as u64).wrapping_add(28420), 24);
																				v1234 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																				v1237 = add_r(v1232, mul_r(splat(8u32 as u32), add_r(v1234, splat(9u32 as u32))));
																				v1239 = add64(splat64(v170 as u64), cat_w(v1237, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1237); stj_u64(v1229, cat_w(v1185, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1243 = cne_r(v1185, splat(268435455u32 as u32));
																				v1244 = and_r(v1229, v1243);
																				v1246 = bsl_r(v1244, add_r(v1185, v1226), v1185);
																				v1249 = bsl_w(v1244, add64(v1186, cat_w(v1226, R([vdupq_n_u32(0); 2]))), v1186);
																				(v1208, v1209, v1210) = (v1191, v1246, v1249);
																				break 'b246;
																			} else {
																				(v1208, v1209, v1210) = (v1191, v1185, v1186);
																				break 'b246;
																			}
																		} else {
																			(v1208, v1209, v1210) = (v56, v1185, v1186);
																			break 'b246;
																		}
																	}
																	'b274: {
																		v1211 = bic_r(v1098, v1208);
																		v1212 = bic_r(v1211, v290);
																		v1213 = any(&v1212);
																		if v1213 {
																			'b285: {
																				v1252 = i0e41154ee14df17a(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v155, v164, v167, v1184, v171, v173);
																				if ((v1252 == v1071)) {
																					'b293: {
																						v1259 = ib486364dcee444ee(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v92, v155, v158, v161, v164, v187, v167, v170, v1184, v171, v173);
																						v1261 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1268 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1261.wrapping_mul(v1184).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1269 = ib7895ca422e7f5ad(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v155, v1268, v171);
																						v1273 = (((v155.wrapping_add(((v1269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1274 = iba7d5b6a6325eb48(cx, fp.wrapping_add(33792), v1212[0], v1212[1], v155, v1269);
																						if v1274 {
																							v1282 = 1u32;
																							break 'b293;
																						} else {
																							v1282 = 0u32;
																							break 'b293;
																						}
																					}
																					v1283 = v1273.wrapping_sub(v1282);
																					v1284 = (words2(v1259)[first(&v1212) & 7] as u32);
																					v1285 = ic5390c68dc4601dd(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v170, v167, v1184, v1284, v1283);
																					v1277 = v1285;
																					break 'b285;
																				} else {
																					v1277 = 0u32;
																					break 'b285;
																				}
																			}
																			if ((v1277 > 0u32)) {
																				v1288 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1294 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1288.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																				(((v1294 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																				v1298 = cne_r(v1209, splat(268435455u32 as u32));
																				v1299 = and_r(v1212, v1298);
																				v1301 = bsl_r(v1299, add_r(v1209, splat(v1277 as u32)), v1209);
																				v1304 = bsl_w(v1299, add64(v1210, splat64(((v1277 as u64)) as u64)), v1210);
																				(v1256, v1257) = (v1301, v1304);
																				break 'b274;
																			} else {
																				if v1213 {
																					v1307 = i20f49fc1ce9d7c95(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v155, v164, v167, v1184, v171, v173);
																					if ((v1307 != v1071)) {
																						(v1256, v1257) = (v1209, v1210);
																						break 'b274;
																					} else {
																						v1312 = i8ea474eead518ade(cx, fp.wrapping_add(32768), v1212[0], v1212[1], v155, v164, v167, v1184, v171);
																						if v1312 {
																							(v1256, v1257) = (v1209, v1210);
																							break 'b274;
																						} else {
																							if v1213 {
																								v1317 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																								v1323 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1317.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																								(((v1323 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																								v1327 = cne_r(v1209, splat(268435455u32 as u32));
																								v1328 = and_r(v1212, v1327);
																								v1330 = bsl_r(v1328, add_r(v1209, splat(1u32 as u32)), v1209);
																								v1332 = bsl_w(v1328, add64(v1210, splat64(1u64 as u64)), v1210);
																								(v1256, v1257) = (v1330, v1332);
																								break 'b274;
																							} else {
																								(v1256, v1257) = (v1209, v1210);
																								break 'b274;
																							}
																						}
																					}
																				} else {
																					(v1256, v1257) = (v1209, v1210);
																					break 'b274;
																				}
																			}
																		} else {
																			(v1256, v1257) = (v1209, v1210);
																			break 'b274;
																		}
																	}
																	if v1099 {
																		v1335 = v1184.wrapping_add(1u32);
																		if v1099 {
																			if ((v1335 < v177)) {
																				(v1184, v1185, v1186) = (v1335, v1256, v1257);
																				continue 'l214;
																			} else {
																				v1182 = v1257;
																				break 'b190;
																			}
																		} else {
																			v1182 = v1257;
																			break 'b190;
																		}
																	} else {
																		v1182 = v1257;
																		break 'b190;
																	}
																}
															} else {
																v1182 = v1072;
																break 'b190;
															}
														} else {
															v1182 = v1072;
															break 'b190;
														}
													} else {
														v1182 = v1072;
														break 'b190;
													}
												}
												if v806 {
													v1343 = v1071.wrapping_add(1u32);
													if v806 {
														if ((v1343 < 8u32)) {
															(v1071, v1072) = (v1343, v1182);
															continue 'l131;
														} else {
															v1074 = v1182;
															break 'b132;
														}
													} else {
														v1074 = v1182;
														break 'b132;
													}
												} else {
													v1074 = v1182;
													break 'b132;
												}
											}
										} else {
											v1074 = v804;
											break 'b132;
										}
									}
									if v806 {
										v1351 = v276.wrapping_add(344u64);
										v1352 = (((v1351 as u64)) as *const u64).read_unaligned();
										(((v1351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1352 as u64), v1074))[last(&v805)] as u64));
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
						} else {
							return ;
						}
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
}

/// `seq_val`, called.
pub(super) unsafe extern "C" fn idad67682b2b21ec5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v9 = 0i64;
		v10 = i275fe7d6697307e5(cx, fp.wrapping_add(13824), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v11 = lda_u32(a1, v1);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(a1, splat64(8u64 as u64));
				v19 = lda_u32(v18, v14);
				v20 = lda_u32(v18, v14);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = lda_u32(a1, v23);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v28);
					v39 = { let c0: R<2> = add_r(v37, a2); let c1: R<2> = splat(0u32 as u32); iff42f3be10bc96c4(cx, fp.wrapping_add(27648), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = { let c0: R<4> = bsl_w(v29, splat64((0i64 as i64) as u64), v42); i88c90ebe276945d4(cx, fp.wrapping_add(13824), v14[0], v14[1], v19[0], v19[1], v10[0], v10[1], v10[2], v10[3], c0[0], c0[1], c0[2], c0[3]) };
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe extern "C" fn idae0948d29f92e3b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a2 as u64); i8e485749cf658853(cx, fp.wrapping_add(4096), v16[0], v16[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a1[2], a1[3], c1[0], c1[1], c1[2], c1[3], 0u32, v19[0], v19[1]) };
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `perm_span`, called.
pub(super) unsafe extern "C" fn idaf7e791a8657261(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v20: i64;
	let mut v24: i64;
	let mut v28: i64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v36: R<4>;
	let mut v40: u32;
	'b5: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = a0.wrapping_add(72u64);
		v10 = i36a504a97ad5d0f2(cx, fp.wrapping_add(2048), v2[0], v2[1], v8, a1);
		v11 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v11 as u64) as *mut u8, 0, 8);
		(((v11 as u64)) as *mut u32).write_unaligned(0u32);
		v14 = (fp as u64).wrapping_add(1284);
		(((v14 as u64)) as *mut u32).write_unaligned(0u32);
		v17 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v10 < v17)) {
			v20 = if19625d069180a4e(cx, fp.wrapping_add(2048), v2[0], v2[1], v8, v10);
			if ((v20 == a1)) {
				v24 = if19625d069180a4e(cx, fp.wrapping_add(2048), v2[0], v2[1], v9, v10);
				(((v11 as u64)) as *mut u32).write_unaligned(((v24 as u32)));
				v28 = if19625d069180a4e(cx, fp.wrapping_add(2048), v2[0], v2[1], v9, v10.wrapping_add(1u32));
				(((v14 as u64)) as *mut u32).write_unaligned(((v28 as u32)));
				v31 = (((v14 as u64)) as *const u32).read_unaligned();
				v32 = (((v11 as u64)) as *const u32).read_unaligned();
				if ((v31 < v32)) {
					v40 = (((v11 as u64)) as *const u32).read_unaligned();
					(((v14 as u64)) as *mut u32).write_unaligned(v40);
					break 'b5;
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
	v36 = fla((fp as u64).wrapping_add(1536), 8);
	cpy(at((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), iota(0), 8), [(v11 as u64); 8], &v2, 8);
	return ;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn idb3c3314da90d261(cx: Cx) {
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
	i7ff13ce3ebc77921(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe extern "C" fn idb737ac1018ae124(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

