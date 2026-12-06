//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
pub(super) unsafe extern "C" fn ibbc2a83a77339c6f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v316: u64;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v335: bool;
	let mut v386: u64;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v398: bool;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: bool;
	let mut v151: u32;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v360: R<4>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v401: R<2>;
	let mut v178: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v383: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v468: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v536: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v260: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v516: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v611: bool;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v626: R<4>;
	let mut v628: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v636: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v593: R<2>;
	let mut v651: bool;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v754: R<2>;
	let mut v755: u32;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v676: u32;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v759: bool;
	let mut v680: bool;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v728: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v825: u32;
	let mut v749: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = add_r(a2, splat(4u32 as u32));
		v40 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = id06194fd876db309(cx, fp.wrapping_add(35328), v2[0], v2[1], v32, v40[0], v40[1]);
		v43 = ceq_r(v41, splat(4294967295u32 as u32));
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = add_r(a2, splat(12u32 as u32));
				v50 = add64(splat64(v34 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
				v51 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v45, v48), 1);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v45, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v56, v48), 1);
						v64 = and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v65 = v36.wrapping_add(324u64);
						v66 = (((v65 as u64)) as *const u32).read_unaligned();
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v66 as u32), a1), splat(2u32 as u32))));
						v73 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v56, v70), 1);
						v75 = i60c9c9e916685467(cx, fp.wrapping_add(35328), v56[0], v56[1], a0, a1[0], a1[1], v41[0], v41[1], v64[0], v64[1], v73[0], v73[1]);
						v76 = a0.wrapping_add(200u64);
						v77 = i4de5b76d9934127f(cx, fp.wrapping_add(35328), v56[0], v56[1], v32, v76, v41[0], v41[1]);
						v79 = ceq_r(v75, splat(4294967295u32 as u32));
						v80 = and_r(v56, v79);
						v81 = any(&v80);
						if v81 {
							'b14: {
								v91 = cne_r(v77, splat(4294967295u32 as u32));
								v92 = and_r(v80, v91);
								v93 = bic_r(v80, v91);
								v94 = any(&v92);
								if v94 {
									v102 = id6d2ad5443e50ece(cx, fp.wrapping_add(35328), v92[0], v92[1], a0, a1[0], a1[1], a2[0], a2[1], v77[0], v77[1], a3, a4, a5, 0u32);
									v105 = v102;
									break 'b14;
								} else {
									v105 = splat(v12 as u32);
									break 'b14;
								}
							}
							v107 = bsl_r(v80, bsl_r(v93, splat(0u32 as u32), v105), splat(0u32 as u32));
							v108 = orr_r(v44, v80);
							(v97, v98) = (v108, v107);
							break 'b11;
						} else {
							(v97, v98) = (v44, splat(0u32 as u32));
							break 'b11;
						}
					}
					v99 = bic_r(v56, v97);
					v100 = any(&v99);
					if v100 {
						v110 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v99, v48), 1);
						v113 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v117 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32))));
						v120 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v99, v117), 1);
						v123 = and_r(v113, ceq_r(v120, splat(4294967295u32 as u32)));
						v124 = and_r(v99, v123);
						v125 = bsl_r(v124, splat(0u32 as u32), v98);
						v126 = orr_r(v97, v124);
						v127 = bic_r(v99, v126);
						v128 = any(&v127);
						if v128 {
							'b29: {
								v131 = v113;
								v132 = and_r(v127, v131);
								v133 = bic_r(v127, v131);
								v134 = any(&v132);
								if v134 {
									v137 = i59b77238b206f0cf(cx, fp.wrapping_add(35328), v132[0], v132[1], a0, v120[0], v120[1]);
									v140 = v137;
									break 'b29;
								} else {
									v140 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b40: {
								v141 = bsl_r(v133, splat(0u32 as u32), v140);
								v142 = i4de5b76d9934127f(cx, fp.wrapping_add(35328), v127[0], v127[1], v32, v76, v41[0], v41[1]);
								v143 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v127, v48), 1);
								v146 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v147 = v146;
								v148 = and_r(v127, v147);
								v149 = any(&v148);
								if v149 {
									v151 = (((v65 as u64)) as *const u32).read_unaligned();
									v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), a1), splat(2u32 as u32))));
									v158 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v148, v155), 1);
									v161 = bsl_r(v148, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v146);
									v164 = v161;
									break 'b40;
								} else {
									v164 = v146;
									break 'b40;
								}
							}
							v165 = fla((fp as u64).wrapping_add(11520), 352);
							v166 = fla((fp as u64).wrapping_add(22784), 352);
							i9cbe12218e34cd78(cx, fp.wrapping_add(35328), v127[0], v127[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v75[0], v75[1]);
							v168 = fla((fp as u64).wrapping_add(68096), 352);
							cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(68096), &v127, 352);
							cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(68096), &v127, 352);
							v171 = i92b26267cd749373(cx, fp.wrapping_add(35328), v127[0], v127[1], v165[0], v165[1], v165[2], v165[3]);
							(v173, v174, v175, v176, v177) = (v127, v171, v126, splat(0u32 as u32), v125);
							'l45: loop {
								'b59: {
									v178 = any(&v173);
									if v178 {
										v187 = cne_r(v174, splat(4294967295u32 as u32));
										v188 = and_r(v173, v187);
										v189 = any(&v188);
										if v189 {
											'b72: {
												v192 = and_r(v188, v131);
												v193 = any(&v192);
												if v193 {
													'b79: {
														v196 = cge_r(v174, v141);
														v197 = v196;
														v198 = bic_r(v192, v197);
														v199 = any(&v198);
														if v199 {
															v209 = { let c0: R<4> = splat64(a0 as u64); ib7132fc41471aa5f(cx, fp.wrapping_add(35328), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], v120[0], v120[1], v174[0], v174[1]) };
															v211 = bsl_r(v198, ceq_r(v209, R([vdupq_n_u32(0); 2])), v196);
															v214 = v211;
															break 'b79;
														} else {
															v214 = v196;
															break 'b79;
														}
													}
													v215 = bsl_r(v192, v214, v113);
													v202 = v215;
													break 'b72;
												} else {
													v202 = v113;
													break 'b72;
												}
											}
											'b89: {
												v203 = v202;
												v204 = and_r(v188, v203);
												v205 = bic_r(v188, v204);
												v206 = bic_r(v205, v175);
												v207 = any(&v206);
												if v207 {
													v217 = i270e334d55fad52d(cx, fp.wrapping_add(35328), v206[0], v206[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v75[0], v75[1], v174[0], v174[1]);
													v219 = ceq_r(v217, R([vdupq_n_u32(0); 2]));
													v220 = and_r(v206, v219);
													v221 = orr_r(v204, v220);
													v222 = bic_r(v206, v221);
													v223 = bic_r(v222, v175);
													v224 = any(&v223);
													if v224 {
														'b100: {
															v233 = cne_r(v142, splat(4294967295u32 as u32));
															v234 = v233;
															v235 = and_r(v223, v234);
															v236 = any(&v235);
															if v236 {
																v239 = i83a32c5a242ca1ba(cx, fp.wrapping_add(35328), v235[0], v235[1], a0, v32, v76, v41[0], v41[1], v142[0], v142[1], v75[0], v75[1], v174[0], v174[1], v164[0], v164[1]);
																v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 2])), v233);
																v244 = v241;
																break 'b100;
															} else {
																v244 = v233;
																break 'b100;
															}
														}
														v245 = v244;
														v246 = and_r(v223, v245);
														v247 = orr_r(v221, v246);
														v248 = bic_r(v223, v247);
														v249 = bic_r(v248, v175);
														v250 = any(&v249);
														if v250 {
															v252 = { let c0: R<2> = splat((1i64 as i32) as u32); i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v249[0], v249[1], a0, a1[0], a1[1], a2[0], a2[1], v174[0], v174[1], c0[0], c0[1], a4, a5, v176[0], v176[1]) };
															v253 = bsl_r(v249, v252, v176);
															if a3 {
																v256 = bsl_r(v249, v252, v177);
																v257 = orr_r(v175, v249);
																(v227, v228, v229) = (v257, v253, v256);
																break 'b89;
															} else {
																(v227, v228, v229) = (v175, v253, v177);
																break 'b89;
															}
														} else {
															(v227, v228, v229) = (v175, v176, v177);
															break 'b89;
														}
													} else {
														(v227, v228, v229) = (v175, v176, v177);
														break 'b89;
													}
												} else {
													(v227, v228, v229) = (v175, v176, v177);
													break 'b89;
												}
											}
											v230 = bic_r(v188, v227);
											v231 = any(&v230);
											if v231 {
												v260 = i92b26267cd749373(cx, fp.wrapping_add(35328), v230[0], v230[1], v165[0], v165[1], v165[2], v165[3]);
												(v173, v174, v175, v176, v177) = (v230, v260, v227, v228, v229);
												continue 'l45;
											} else {
												(v180, v181, v182) = (v227, v228, v229);
												break 'b59;
											}
										} else {
											(v180, v181, v182) = (v175, v176, v177);
											break 'b59;
										}
									} else {
										(v180, v181, v182) = (v175, v176, v177);
										break 'b59;
									}
								}
								v183 = bic_r(v127, v180);
								v184 = any(&v183);
								if v184 {
									'b82: {
										v264 = cne_r(v142, splat(4294967295u32 as u32));
										v265 = and_r(v183, v264);
										v266 = bic_r(v183, v264);
										v267 = any(&v265);
										if v267 {
											v270 = i425018892abae059(cx, fp.wrapping_add(35328), v265[0], v265[1], a0, a1[0], a1[1], a2[0], a2[1], v142[0], v142[1], a3, a4, a5, v181[0], v181[1]);
											v273 = v270;
											break 'b82;
										} else {
											v273 = splat(v12 as u32);
											break 'b82;
										}
									}
									v275 = bsl_r(v183, bsl_r(v266, v181, v273), v182);
									v276 = orr_r(v180, v183);
									(v84, v85, v86) = (v276, v275, v181);
									break 'b8;
								} else {
									(v84, v85, v86) = (v180, v182, v181);
									break 'b8;
								}
							}
						} else {
							(v84, v85, v86) = (v126, v125, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v84, v85, v86) = (v97, v98, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v84, v85, v86) = (v44, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v87 = bic_r(v45, v84);
			v88 = any(&v87);
			if v88 {
				'b23: {
					v278 = a0.wrapping_add(200u64);
					v279 = i2d611c3701ef2a50(cx, fp.wrapping_add(35328), v87[0], v87[1], v32, v278, v41[0], v41[1]);
					v281 = cne_r(v279, splat(4294967295u32 as u32));
					v282 = and_r(v87, v281);
					v283 = any(&v282);
					if v283 {
						v286 = (fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v288 = (fp as u64).wrapping_add(35336);
						v289 = (((v288 as u64)) as *const u64).read_unaligned();
						v291 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v279));
						v294 = ldg_u32_o((0u64.wrapping_add((v289 as u64))) as *const u8, ix_on(v282, v291), 1);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v296 = (((v288 as u64)) as *const u64).read_unaligned();
						v297 = add_r(v291, splat(4u32 as u32));
						v300 = ldg_u32_o((0u64.wrapping_add((v296 as u64))) as *const u8, ix_on(v282, v297), 1);
						v302 = cge_r(v294, v300);
						v303 = and_r(v282, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v85);
						v305 = orr_r(v84, v303);
						v306 = bic_r(v282, v305);
						v307 = any(&v306);
						if v307 {
							v316 = (fp as u64).wrapping_add(40960);
							core::ptr::copy((v278 as u64) as *const u8, (v316 as u64) as *mut u8, 48);
							v318 = (((v316 as u64)) as *const u64).read_unaligned();
							v319 = (fp as u64).wrapping_add(40984);
							v320 = (((v319 as u64)) as *const u32).read_unaligned();
							v321 = add_r(splat(v320 as u32), v279);
							v325 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v306, v321), 4);
							v326 = i5d43ccd5fd22b4ad(cx, fp.wrapping_add(43520), v306[0], v306[1], a0, v325[0], v325[1]);
							(v329, v330, v331, v332, v333, v334) = (v306, v294, v305, splat(v27 as u32), v86, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = { let c0: R<4> = splat64(a0 as u64); i37c26f62b4d3ebed(cx, fp.wrapping_add(35328), v346[0], v346[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v326[0], v326[1], v326[2], v326[3], v330[0], v330[1]) };
												v352 = ceq_r(v350, R([vdupq_n_u32(0); 2]));
												v353 = and_r(v346, v352);
												v354 = bic_r(v346, v353);
												v355 = bic_r(v354, v331);
												v356 = any(&v355);
												if v356 {
													v360 = lda_u64(add64(v326, splat64(600u64 as u64)), v355);
													v366 = lda_u32(add64(v326, add64(v360, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 2])))), v355);
													v367 = bsl_r(v355, v366, v332);
													v368 = i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v355[0], v355[1], a0, a1[0], a1[1], a2[0], a2[1], v330[0], v330[1], v367[0], v367[1], a4, a5, v333[0], v333[1]);
													v369 = bsl_r(v355, v368, v333);
													if a3 {
														v379 = bsl_r(v355, v368, v334);
														v380 = orr_r(v331, v355);
														(v372, v373, v374, v375) = (v380, v367, v369, v379);
														break 'b48;
													} else {
														(v372, v373, v374, v375) = (v331, v367, v369, v334);
														break 'b48;
													}
												} else {
													(v372, v373, v374, v375) = (v331, v332, v333, v334);
													break 'b48;
												}
											}
											v376 = bic_r(v346, v372);
											v377 = any(&v376);
											if v377 {
												v383 = add_r(v330, splat(1u32 as u32));
												(v329, v330, v331, v332, v333, v334) = (v376, v383, v372, v373, v374, v375);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v372, v374, v375);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v86);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v84, v85, v86);
						break 'b23;
					}
				}
				v313 = bic_r(v87, v310);
				v314 = any(&v313);
				if v314 {
					'b39: {
						v386 = (fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v386 as u64) as *mut u8, 48);
						v388 = (fp as u64).wrapping_add(35360);
						v389 = (((v388 as u64)) as *const u32).read_unaligned();
						v390 = (v389 <= 1u32);
						if v390 {
							v398 = v390;
							break 'b39;
						} else {
							v394 = (fp as u64).wrapping_add(35364);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = (v395 == 2u32);
							v398 = v396;
							break 'b39;
						}
					}
					if ((!v398)) {
						v401 = bsl_r(v313, splat(0u32 as u32), v311);
						v60 = v401;
						break 'b5;
					} else {
						if v314 {
							'b62: {
								v404 = mul_r(splat(8u32 as u32), v41);
								v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(2u32 as u32))));
								v410 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v407), 1);
								v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(3u32 as u32))));
								v416 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v413), 1);
								v417 = i59b77238b206f0cf(cx, fp.wrapping_add(35328), v313[0], v313[1], a0, v410[0], v410[1]);
								v418 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v313, v48), 1);
								v422 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v418.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v423 = bic_r(v313, v422);
								v425 = bsl_r(v423, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v426 = i6e5b174f99eb1c3d(cx, fp.wrapping_add(35328), v313[0], v313[1], a0, a1[0], a1[1]);
								v427 = v425;
								v428 = i0f5543924a97ca7a(cx, fp.wrapping_add(35328), v313[0], v313[1], v278, v427[0], v427[1], v426[0], v426[1]);
								v429 = sub_r(R([vdupq_n_u32(0); 2]), v427);
								v430 = i0f5543924a97ca7a(cx, fp.wrapping_add(35328), v313[0], v313[1], v278, v429[0], v429[1], v426[0], v426[1]);
								v432 = ceq_r(v416, splat(4294967295u32 as u32));
								v433 = and_r(v313, v432);
								v434 = any(&v433);
								if v434 {
									v437 = ceq_r(v410, splat(4294967295u32 as u32));
									v440 = orr_r(v437, ceq_r(v430, R([vdupq_n_u32(0); 2])));
									v441 = and_r(v433, v440);
									v442 = bsl_r(v441, splat(0u32 as u32), v311);
									v443 = orr_r(v310, v441);
									v444 = bic_r(v433, v443);
									v445 = any(&v444);
									if v445 {
										v454 = fla((fp as u64).wrapping_add(11776), 352);
										v455 = fla((fp as u64).wrapping_add(23040), 352);
										ifd386c82b235caf1(cx, fp.wrapping_add(35328), v444[0], v444[1], a0, v410[0], v410[1]);
										v457 = fla((fp as u64).wrapping_add(52736), 352);
										cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(52736), &v444, 352);
										cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(52736), &v444, 352);
										v460 = i92b26267cd749373(cx, fp.wrapping_add(35328), v444[0], v444[1], v454[0], v454[1], v454[2], v454[3]);
										(v463, v464, v465, v466, v467) = (v444, v460, v443, v312, v442);
										'l67: loop {
											'b85: {
												v468 = any(&v463);
												if v468 {
													v478 = cne_r(v464, splat(4294967295u32 as u32));
													v479 = and_r(v463, v478);
													v480 = any(&v479);
													if v480 {
														'b97: {
															v483 = i270e334d55fad52d(cx, fp.wrapping_add(35328), v479[0], v479[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v410[0], v410[1], v464[0], v464[1]);
															v484 = ceq_r(v483, R([vdupq_n_u32(0); 2]));
															v485 = v484;
															v486 = bic_r(v479, v485);
															v487 = any(&v486);
															if v487 {
																v490 = if2a59f91aa5b0680(cx, fp.wrapping_add(35328), v486[0], v486[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v464[0], v464[1], (-1i64 as i32));
																v492 = bsl_r(v486, ceq_r(v490, R([vdupq_n_u32(0); 2])), v484);
																v495 = v492;
																break 'b97;
															} else {
																v495 = v484;
																break 'b97;
															}
														}
														'b110: {
															v496 = v495;
															v497 = and_r(v479, v496);
															v498 = bic_r(v479, v497);
															v499 = bic_r(v498, v465);
															v500 = any(&v499);
															if v500 {
																v502 = i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v499[0], v499[1], a0, a1[0], a1[1], a2[0], a2[1], v464[0], v464[1], v429[0], v429[1], a4, a5, v466[0], v466[1]);
																v503 = bsl_r(v499, v502, v466);
																if a3 {
																	v512 = bsl_r(v499, v502, v467);
																	v513 = orr_r(v465, v499);
																	(v506, v507, v508) = (v513, v503, v512);
																	break 'b110;
																} else {
																	(v506, v507, v508) = (v465, v503, v467);
																	break 'b110;
																}
															} else {
																(v506, v507, v508) = (v465, v466, v467);
																break 'b110;
															}
														}
														v509 = bic_r(v479, v506);
														v510 = any(&v509);
														if v510 {
															v516 = i92b26267cd749373(cx, fp.wrapping_add(35328), v509[0], v509[1], v454[0], v454[1], v454[2], v454[3]);
															(v463, v464, v465, v466, v467) = (v509, v516, v506, v507, v508);
															continue 'l67;
														} else {
															(v470, v471, v472) = (v506, v507, v508);
															break 'b85;
														}
													} else {
														(v470, v471, v472) = (v465, v466, v467);
														break 'b85;
													}
												} else {
													(v470, v471, v472) = (v465, v466, v467);
													break 'b85;
												}
											}
											v473 = bic_r(v444, v470);
											v474 = bsl_r(v473, v471, v472);
											v475 = orr_r(v470, v473);
											(v448, v449, v450) = (v475, v471, v474);
											break 'b62;
										}
									} else {
										(v448, v449, v450) = (v443, v312, v442);
										break 'b62;
									}
								} else {
									(v448, v449, v450) = (v310, v312, v311);
									break 'b62;
								}
							}
							v451 = bic_r(v313, v448);
							v452 = any(&v451);
							if v452 {
								'b86: {
									v519 = v428;
									v520 = and_r(v451, v519);
									v521 = bic_r(v451, v519);
									v522 = any(&v520);
									if v522 {
										v525 = i59b77238b206f0cf(cx, fp.wrapping_add(35328), v520[0], v520[1], a0, v416[0], v416[1]);
										v528 = v525;
										break 'b86;
									} else {
										v528 = splat(v12 as u32);
										break 'b86;
									}
								}
								v529 = bsl_r(v521, v417, v528);
								(v531, v532, v533, v534, v535) = (v451, v417, v448, v449, v450);
								'l92: loop {
									'b105: {
										v536 = any(&v531);
										if v536 {
											v545 = clt_r(v532, v529);
											v546 = and_r(v531, v545);
											v547 = any(&v546);
											if v547 {
												'b119: {
													v550 = i80fd1b22168f16aa(cx, fp.wrapping_add(35328), v546[0], v546[1], a0, v416[0], v416[1], v532[0], v532[1]);
													v551 = ceq_r(v550, R([vdupq_n_u32(0); 2]));
													v552 = v551;
													v553 = bic_r(v546, v552);
													v554 = any(&v553);
													if v554 {
														v557 = i270e334d55fad52d(cx, fp.wrapping_add(35328), v553[0], v553[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v416[0], v416[1], v532[0], v532[1]);
														v559 = bsl_r(v553, ceq_r(v557, R([vdupq_n_u32(0); 2])), v551);
														v562 = v559;
														break 'b119;
													} else {
														v562 = v551;
														break 'b119;
													}
												}
												'b125: {
													v563 = v562;
													v564 = bic_r(v546, v563);
													v565 = any(&v564);
													if v565 {
														v567 = if2a59f91aa5b0680(cx, fp.wrapping_add(35328), v564[0], v564[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v532[0], v532[1], (1i64 as i32));
														v569 = bsl_r(v564, ceq_r(v567, R([vdupq_n_u32(0); 2])), v562);
														v572 = v569;
														break 'b125;
													} else {
														v572 = v562;
														break 'b125;
													}
												}
												'b135: {
													v573 = v572;
													v574 = and_r(v546, v573);
													v575 = bic_r(v546, v574);
													v576 = bic_r(v575, v533);
													v577 = any(&v576);
													if v577 {
														v579 = i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v576[0], v576[1], a0, a1[0], a1[1], a2[0], a2[1], v532[0], v532[1], v427[0], v427[1], a4, a5, v534[0], v534[1]);
														v580 = bsl_r(v576, v579, v534);
														if a3 {
															v589 = bsl_r(v576, v579, v535);
															v590 = orr_r(v533, v576);
															(v583, v584, v585) = (v590, v580, v589);
															break 'b135;
														} else {
															(v583, v584, v585) = (v533, v580, v535);
															break 'b135;
														}
													} else {
														(v583, v584, v585) = (v533, v534, v535);
														break 'b135;
													}
												}
												v586 = bic_r(v546, v583);
												v587 = any(&v586);
												if v587 {
													v593 = add_r(v532, splat(1u32 as u32));
													(v531, v532, v533, v534, v535) = (v586, v593, v583, v584, v585);
													continue 'l92;
												} else {
													(v538, v539, v540) = (v583, v584, v585);
													break 'b105;
												}
											} else {
												(v538, v539, v540) = (v533, v534, v535);
												break 'b105;
											}
										} else {
											(v538, v539, v540) = (v533, v534, v535);
											break 'b105;
										}
									}
									v541 = bic_r(v451, v538);
									v542 = any(&v541);
									if v542 {
										v596 = ceq_r(v410, splat(4294967295u32 as u32));
										v599 = orr_r(v596, ceq_r(v430, R([vdupq_n_u32(0); 2])));
										v600 = and_r(v541, v599);
										v601 = bsl_r(v600, v539, v540);
										v602 = orr_r(v538, v600);
										v603 = bic_r(v541, v602);
										v604 = any(&v603);
										if v604 {
											(v609, v610) = (v603, v416);
											'l124: loop {
												'b132: {
													v611 = any(&v609);
													if v611 {
														v618 = cne_r(v610, splat(4294967295u32 as u32));
														v621 = and_r(v618, cne_r(v610, v410));
														v622 = and_r(v609, v621);
														v623 = any(&v622);
														if v623 {
															v626 = fla((fp as u64).wrapping_add(12032), 80);
															i203b8aaa65fa6a26(cx, fp.wrapping_add(35328), v622[0], v622[1], a0, v610[0], v610[1]);
															v628 = fla((fp as u64).wrapping_add(44032), 80);
															cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(44032), &v622, 80);
															v631 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v632 = bsl_r(v622, v631, v610);
															v633 = bic_r(v622, v602);
															(v609, v610) = (v633, v632);
															continue 'l124;
														} else {
															break 'b132;
														}
													} else {
														break 'b132;
													}
												}
												'b141: {
													v614 = ceq_r(v610, v410);
													v615 = and_r(v603, v614);
													v616 = any(&v615);
													if v616 {
														v636 = bsl_r(v615, v416, v610);
														(v645, v646, v647, v648, v649, v650) = (v615, v636, splat(v12 as u32), v602, v539, v601);
														'l140: loop {
															'b148: {
																v651 = any(&v645);
																if v651 {
																	v658 = cne_r(v646, v410);
																	v659 = and_r(v645, v658);
																	v660 = any(&v659);
																	if v660 {
																		v663 = fla((fp as u64).wrapping_add(12032), 80);
																		v664 = fla((fp as u64).wrapping_add(14592), 80);
																		i203b8aaa65fa6a26(cx, fp.wrapping_add(35328), v659[0], v659[1], a0, v646[0], v646[1]);
																		v666 = fla((fp as u64).wrapping_add(44032), 80);
																		cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(44032), &v659, 80);
																		cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(44032), &v659, 80);
																		v670 = ld_u32(((fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v671 = bsl_r(v659, v670, v647);
																		v672 = ibd74880c34c9257c(cx, fp.wrapping_add(35328), v659[0], v659[1], v663[0], v663[1], v663[2], v663[3]);
																		(v675, v676, v677, v678, v679) = (v659, 0u32, v648, v649, v650);
																		'l150: loop {
																			'b160: {
																				v680 = any(&v675);
																				if v680 {
																					v689 = clt_r(splat(v676 as u32), v672);
																					v690 = and_r(v675, v689);
																					v691 = any(&v690);
																					if v691 {
																						'b166: {
																							v694 = { let c0: R<2> = splat(v676 as u32); i578debb0f195a875(cx, fp.wrapping_add(35328), v690[0], v690[1], a0, v663[0], v663[1], v663[2], v663[3], c0[0], c0[1]) };
																							v695 = ceq_r(v694, splat(4294967295u32 as u32));
																							v697 = orr_r(v695, cge_r(v694, v417));
																							v698 = v697;
																							v699 = bic_r(v690, v698);
																							v700 = any(&v699);
																							if v700 {
																								v703 = i80fd1b22168f16aa(cx, fp.wrapping_add(35328), v699[0], v699[1], a0, v671[0], v671[1], v694[0], v694[1]);
																								v705 = bsl_r(v699, ceq_r(v703, R([vdupq_n_u32(0); 2])), v697);
																								v708 = v705;
																								break 'b166;
																							} else {
																								v708 = v697;
																								break 'b166;
																							}
																						}
																						'b172: {
																							v709 = v708;
																							v710 = bic_r(v690, v709);
																							v711 = any(&v710);
																							if v711 {
																								v713 = i270e334d55fad52d(cx, fp.wrapping_add(35328), v710[0], v710[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v410[0], v410[1], v694[0], v694[1]);
																								v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 2])), v708);
																								v718 = v715;
																								break 'b172;
																							} else {
																								v718 = v708;
																								break 'b172;
																							}
																						}
																						'b178: {
																							v719 = v718;
																							v720 = bic_r(v690, v719);
																							v721 = any(&v720);
																							if v721 {
																								v723 = if2a59f91aa5b0680(cx, fp.wrapping_add(35328), v720[0], v720[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v694[0], v694[1], (-1i64 as i32));
																								v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 2])), v718);
																								v728 = v725;
																								break 'b178;
																							} else {
																								v728 = v718;
																								break 'b178;
																							}
																						}
																						'b188: {
																							v729 = v728;
																							v730 = and_r(v690, v729);
																							v731 = bic_r(v690, v730);
																							v732 = bic_r(v731, v677);
																							v733 = any(&v732);
																							if v733 {
																								v735 = i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v732[0], v732[1], a0, a1[0], a1[1], a2[0], a2[1], v694[0], v694[1], v429[0], v429[1], a4, a5, v678[0], v678[1]);
																								v736 = bsl_r(v732, v735, v678);
																								if a3 {
																									v745 = bsl_r(v732, v735, v679);
																									v746 = orr_r(v677, v732);
																									(v739, v740, v741) = (v746, v736, v745);
																									break 'b188;
																								} else {
																									(v739, v740, v741) = (v677, v736, v679);
																									break 'b188;
																								}
																							} else {
																								(v739, v740, v741) = (v677, v678, v679);
																								break 'b188;
																							}
																						}
																						v742 = bic_r(v690, v739);
																						v743 = any(&v742);
																						if v743 {
																							v749 = v676.wrapping_add(1u32);
																							(v675, v676, v677, v678, v679) = (v742, v749, v739, v740, v741);
																							continue 'l150;
																						} else {
																							(v682, v683, v684) = (v739, v740, v741);
																							break 'b160;
																						}
																					} else {
																						(v682, v683, v684) = (v677, v678, v679);
																						break 'b160;
																					}
																				} else {
																					(v682, v683, v684) = (v677, v678, v679);
																					break 'b160;
																				}
																			}
																			v685 = bic_r(v659, v682);
																			v686 = bsl_r(v685, v671, v646);
																			(v645, v646, v647, v648, v649, v650) = (v685, v686, v671, v682, v683, v684);
																			continue 'l140;
																		}
																	} else {
																		break 'b148;
																	}
																} else {
																	break 'b148;
																}
															}
															v653 = bic_r(v615, v648);
															v654 = bsl_r(v653, v649, v650);
															v655 = orr_r(v648, v653);
															(v639, v640, v641) = (v655, v649, v654);
															break 'b141;
														}
													} else {
														(v639, v640, v641) = (v602, v539, v601);
														break 'b141;
													}
												}
												v642 = bic_r(v603, v639);
												v643 = any(&v642);
												if v643 {
													(v754, v755, v756, v757, v758) = (v642, 0u32, v639, v640, v641);
													'l149: loop {
														'b157: {
															v759 = any(&v754);
															if v759 {
																v768 = clt_r(splat(v755 as u32), v417);
																v769 = and_r(v754, v768);
																v770 = any(&v769);
																if v770 {
																	'b165: {
																		v773 = i86c3b47e97c4ab66(cx, fp.wrapping_add(35328), v769[0], v769[1], a0, v410[0], v410[1], v755);
																		v774 = ceq_r(v773, R([vdupq_n_u32(0); 2]));
																		v775 = v774;
																		v776 = bic_r(v769, v775);
																		v777 = any(&v776);
																		if v777 {
																			v780 = i86c3b47e97c4ab66(cx, fp.wrapping_add(35328), v776[0], v776[1], a0, v416[0], v416[1], v755);
																			v781 = bsl_r(v776, v780, v774);
																			v784 = v781;
																			break 'b165;
																		} else {
																			v784 = v774;
																			break 'b165;
																		}
																	}
																	'b171: {
																		v785 = v784;
																		v786 = bic_r(v769, v785);
																		v787 = any(&v786);
																		if v787 {
																			v789 = i05de60f94e1c61c1(cx, fp.wrapping_add(35328), v786[0], v786[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v410[0], v410[1], v755);
																			v791 = bsl_r(v786, ceq_r(v789, R([vdupq_n_u32(0); 2])), v784);
																			v794 = v791;
																			break 'b171;
																		} else {
																			v794 = v784;
																			break 'b171;
																		}
																	}
																	'b177: {
																		v795 = v794;
																		v796 = bic_r(v769, v795);
																		v797 = any(&v796);
																		if v797 {
																			v799 = i53eff1169cf4002c(cx, fp.wrapping_add(35328), v796[0], v796[1], a0, a1[0], a1[1], a2[0], a2[1], v41[0], v41[1], v755, (-1i64 as i32));
																			v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 2])), v794);
																			v804 = v801;
																			break 'b177;
																		} else {
																			v804 = v794;
																			break 'b177;
																		}
																	}
																	'b185: {
																		v805 = v804;
																		v806 = and_r(v769, v805);
																		v807 = bic_r(v769, v806);
																		v808 = bic_r(v807, v756);
																		v809 = any(&v808);
																		if v809 {
																			v811 = { let c0: R<2> = splat(v755 as u32); i92f8ab67eadc60e8(cx, fp.wrapping_add(35328), v808[0], v808[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v429[0], v429[1], a4, a5, v757[0], v757[1]) };
																			v812 = bsl_r(v808, v811, v757);
																			if a3 {
																				v821 = bsl_r(v808, v811, v758);
																				v822 = orr_r(v756, v808);
																				(v815, v816, v817) = (v822, v812, v821);
																				break 'b185;
																			} else {
																				(v815, v816, v817) = (v756, v812, v758);
																				break 'b185;
																			}
																		} else {
																			(v815, v816, v817) = (v756, v757, v758);
																			break 'b185;
																		}
																	}
																	v818 = bic_r(v769, v815);
																	v819 = any(&v818);
																	if v819 {
																		v825 = v755.wrapping_add(1u32);
																		(v754, v755, v756, v757, v758) = (v818, v825, v815, v816, v817);
																		continue 'l149;
																	} else {
																		(v761, v762, v763) = (v815, v816, v817);
																		break 'b157;
																	}
																} else {
																	(v761, v762, v763) = (v756, v757, v758);
																	break 'b157;
																}
															} else {
																(v761, v762, v763) = (v756, v757, v758);
																break 'b157;
															}
														}
														v764 = bic_r(v642, v761);
														v765 = bsl_r(v764, v762, v763);
														v60 = v765;
														break 'b5;
													}
												} else {
													v60 = v641;
													break 'b5;
												}
											}
										} else {
											v60 = v601;
											break 'b5;
										}
									} else {
										v60 = v540;
										break 'b5;
									}
								}
							} else {
								v60 = v450;
								break 'b5;
							}
						} else {
							v60 = v311;
							break 'b5;
						}
					}
				} else {
					v60 = v311;
					break 'b5;
				}
			} else {
				v60 = v85;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `wv_fits`, called.
pub(super) unsafe extern "C" fn ibc0496bd4b5ee4f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v41: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = false;
		v23 = add_r(a5, splat(12u32 as u32));
		v26 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v23), 1);
		v27 = and_r(v26, splat(255u32 as u32));
		v28 = add_r(a5, splat(8u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = ic74819d5bd4db755(cx, fp.wrapping_add(3584), v2[0], v2[1], a1[0], a1[1], a1[2], a1[3], v27[0], v27[1], a6[0], a6[1]);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, 0u32, splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(splat(v44 as u32), v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v44))) as u32)), v45);
								v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
								v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v66), 1);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i3dae42a0725ae8db(cx, fp.wrapping_add(3584), v72[0], v72[1], a0, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v27[0], v27[1], a6[0], a6[1], v44);
									v77 = add_r(v66, splat(4u32 as u32));
									v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v77), 1);
									v83 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); iff0f1c310816730f(cx, fp.wrapping_add(3584), v72[0], v72[1], a0, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v27[0], v27[1], a6[0], a6[1], c0[0], c0[1]) };
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v96, v66), 1);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i3dae42a0725ae8db(cx, fp.wrapping_add(3584), v107[0], v107[1], a0, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v27[0], v27[1], a6[0], a6[1], v44);
											v118 = i5ae61b154eb0d40e(cx, fp.wrapping_add(3584), v107[0], v107[1], a0, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3, a4[0], a4[1], v66[0], v66[1]);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v129 = v44.wrapping_add(1u32);
								(v43, v44, v45, v46, v47, v48) = (v114, v129, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `merge_sketch_items_n`, called.
pub(super) unsafe extern "C" fn ibc6de0ae744bbc89(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14080);
		i7da6701b559a7de3(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, a1, a2, false);
		v13 = (fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v17 = (((v11.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(20736);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, v20);
		v22 = (fp as u64).wrapping_add(22784);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(25600), v3[0], v3[1], v21, v17);
		v24 = (fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, v27);
		v29 = (fp as u64).wrapping_add(25600);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(25600);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 208);
			v39 = (fp as u64).wrapping_add(25784);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn ibccd440c317b7f69(cx: Cx) {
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
	idbcb3c25d7712d33(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rr_string`, called.
pub(super) unsafe extern "C" fn ibce4f6ad5134ea08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	'b3: {
		v2 = k;
		v14 = fla((fp as u64).wrapping_add(1536), 24);
		ic6b2469df80dbe42(cx, fp.wrapping_add(3584), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v16 = fla((fp as u64).wrapping_add(5120), 24);
		cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5120), &v2, 24);
		v19 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v21 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v23 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v24 = i1e7eb40230bc3275(cx, fp.wrapping_add(4608), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v26 = cne_r(and_r(v24, splat(65535u32 as u32)), splat(46u32 as u32));
		v29 = orr_r(v26, clt_r(sub_r(v23, v21), splat(2u32 as u32)));
		v30 = v29;
		v31 = bic_r(v2, v30);
		v34 = lda_u8_o(add64(v19, cat_w(v21, R([vdupq_n_u32(0); 2]))), v31);
		v37 = orr_r(v29, cne_r(v34, splat((34i64 as i32) as u32)));
		v38 = v37;
		v39 = bic_r(v2, v38);
		v40 = sub_r(v23, splat(1u32 as u32));
		v43 = lda_u8_o(add64(v19, cat_w(v40, R([vdupq_n_u32(0); 2]))), v39);
		v47 = orr_r(v37, cne_r(v43, splat((34i64 as i32) as u32)));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v49, 24);
			stj_u64(v49, v19, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v55 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v49, add_r(v21, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v58 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v49, v40, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v60 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v49, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v49, 24);
			v63 = i9167d312ade1c035(cx, fp.wrapping_add(3584), v49[0], v49[1], v52[0], v52[1], v52[2], v52[3]);
			v64 = bsl_r(v49, v63, splat(if false { u32::MAX } else { 0 }));
			v67 = v64;
			break 'b3;
		} else {
			v67 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v67;
}

/// `docs_of_docs_of_items_inner`, called.
pub(super) unsafe extern "C" fn ibd063e4b2ae82f23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v79, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `order_rank_inner`, called.
pub(super) unsafe extern "C" fn ibd628d8fefd5bdf8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v4: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(30208), v4[0], v4[1]);
	v51 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v4[0], v4[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v4[0], v4[1], v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v4, v95);
			v97 = bic_r(v4, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 144);
				v101 = fla((fp as u64).wrapping_add(24576), 144);
				i417d1a02b1ff801e(cx, fp.wrapping_add(30208), v97[0], v97[1], v48, v62, v65);
				v103 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(44544), &v97, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = ie1a04c412fb097b9(cx, fp.wrapping_add(30208), v97[0], v97[1], v48, v109);
				v111 = i929e59b8a57ec5cd(cx, fp.wrapping_add(30208), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3]);
				v112 = (((fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v113 = i0f01fca8bacf1f00(cx, fp.wrapping_add(30208), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v112, v88[0], v88[1]);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 2])));
				v118 = fla((fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				stg_u32_o((0u64.wrapping_add((v110 as u64))) as *mut u8, v115, 1, v97, add_r(v119, v88));
				return ;
			} else {
				return ;
			}
		}
	}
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

/// `wave_seed_open_items`'s chunk of every lane.
pub(super) unsafe fn ibd86e3865bbb7265(cx: Cx) {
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
	i1a62d857188b5344(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `room_add`, called.
pub(super) unsafe extern "C" fn ibde1412a8f721a89(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i14dd3772f479b258(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1[0], a1[1], 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 8u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = add_r(v55, v54); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
						continue 'l3;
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
	} else {
		return ;
	}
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

/// `consolidate_pscan_items_n`, called.
pub(super) unsafe extern "C" fn ibe5d9cad071e7817(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14080);
		i7da6701b559a7de3(cx, fp.wrapping_add(25600), v2[0], v2[1], a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(22784);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(25600), v2[0], v2[1], v19, v15);
		v22 = (fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v2[0], v2[1], a0, v25);
		v27 = (fp as u64).wrapping_add(25600);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `wv_key_hash`, called.
pub(super) unsafe extern "C" fn ibe61128d2715308d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = lda_u64(add64(a1, splat64((((v15 as u64)).wrapping_mul(8u64)) as u64)), v25);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<2, 4>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<2, 4>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `enc_region`, called.
pub(super) unsafe extern "C" fn ibebdc40060ddddf4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `ukl_stc_u32`, called.
pub(super) unsafe extern "C" fn ibf4d4eba4e05e1fa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<4>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32_o(v20, v15, (lo::<2, 4>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i90f47df0339170e0(cx, fp.wrapping_add(1536), v16[0], v16[1], a0, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 32u32);
		return ;
	} else {
		return ;
	}
}

/// `own_print`, called.
pub(super) unsafe extern "C" fn ibf517deda3fbc24c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = if319b0d40faf3e43(cx, fp.wrapping_add(9728), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v30[0], v30[1]);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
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

/// `rr_lang_name`, called.
pub(super) unsafe extern "C" fn ibf680e1f47d83d6c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

