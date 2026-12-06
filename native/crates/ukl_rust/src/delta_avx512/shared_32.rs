//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ba11f711baa1833(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v296: u64;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v316: u64;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v335: bool;
	let mut v386: u64;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v398: bool;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: bool;
	let mut v151: u32;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v360: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v401: R<1>;
	let mut v178: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v383: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v468: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v536: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v260: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v516: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v611: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v636: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v593: R<1>;
	let mut v651: bool;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v754: R<1>;
	let mut v755: u32;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v676: u32;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v759: bool;
	let mut v680: bool;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v742: R<1>;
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
		v41 = i8d21605318a47632(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v40);
		v43 = ceq_r(v41, splat(4294967295u32 as u32));
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = add_r(a2, splat(12u32 as u32));
				v50 = add64(splat64(v34 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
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
						v75 = i14ecc97f6c2dbfe6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, a0, a1, v41, v64, v73);
						v76 = a0.wrapping_add(200u64);
						v77 = i9ca8440861c5eae3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, v32, v76, v41);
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
									v102 = i371309b73a5d3777(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v92, a0, a1, a2, v77, a3, a4, a5, 0u32);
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
									v137 = i2979b42e2eda9014(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v132, a0, v120);
									v140 = v137;
									break 'b29;
								} else {
									v140 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b40: {
								v141 = bsl_r(v133, splat(0u32 as u32), v140);
								v142 = i9ca8440861c5eae3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v32, v76, v41);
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
							v165 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v166 = fla((cx.fp as u64).wrapping_add(22784), 352);
							ie81bcc6aa00d6439(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, a0, a1, a2, v41, v75);
							v168 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v127, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v127, 352);
							v171 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v165);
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
															v209 = ic6c927bf495747ef(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v198, splat64(a0 as u64), v120, v174);
															v211 = bsl_r(v198, ceq_r(v209, R([vdupq_n_u32(0); 1])), v196);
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
													v217 = ic16a95b86ab17906(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v206, a0, a1, a2, v41, v75, v174);
													v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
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
																v239 = i6628e1e3707694b3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v235, a0, v32, v76, v41, v142, v75, v174, v164);
																v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 1])), v233);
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
															v252 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v249, a0, a1, a2, v174, splat((1i64 as i32) as u32), a4, a5, v176);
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
												v260 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v230, v165);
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
											v270 = i37719efec41c885e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v265, a0, a1, a2, v142, a3, a4, a5, v181);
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
					v279 = ica7d1572c8cd54eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v87, v32, v278, v41);
					v281 = cne_r(v279, splat(4294967295u32 as u32));
					v282 = and_r(v87, v281);
					v283 = any(&v282);
					if v283 {
						v286 = (cx.fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v288 = (cx.fp as u64).wrapping_add(35336);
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
							v316 = (cx.fp as u64).wrapping_add(40960);
							core::ptr::copy((v278 as u64) as *const u8, (v316 as u64) as *mut u8, 48);
							v318 = (((v316 as u64)) as *const u64).read_unaligned();
							v319 = (cx.fp as u64).wrapping_add(40984);
							v320 = (((v319 as u64)) as *const u32).read_unaligned();
							v321 = add_r(splat(v320 as u32), v279);
							v325 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v306, v321), 4);
							v326 = ie525f026fe025aab(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v306, a0, v325);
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
												v350 = i3475561910fd95e4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v346, splat64(a0 as u64), a1, a2, v326, v330);
												v352 = ceq_r(v350, R([vdupq_n_u32(0); 1]));
												v353 = and_r(v346, v352);
												v354 = bic_r(v346, v353);
												v355 = bic_r(v354, v331);
												v356 = any(&v355);
												if v356 {
													v360 = lda_u64(add64(v326, splat64(600u64 as u64)), v355);
													v366 = lda_u32(add64(v326, add64(v360, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v355);
													v367 = bsl_r(v355, v366, v332);
													v368 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v355, a0, a1, a2, v330, v367, a4, a5, v333);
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
						v386 = (cx.fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v386 as u64) as *mut u8, 48);
						v388 = (cx.fp as u64).wrapping_add(35360);
						v389 = (((v388 as u64)) as *const u32).read_unaligned();
						v390 = (v389 <= 1u32);
						if v390 {
							v398 = v390;
							break 'b39;
						} else {
							v394 = (cx.fp as u64).wrapping_add(35364);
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
								v417 = i2979b42e2eda9014(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, a0, v410);
								v418 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v313, v48), 1);
								v422 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v418.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v423 = bic_r(v313, v422);
								v425 = bsl_r(v423, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v426 = ie59d643b3a2bda13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, a0, a1);
								v427 = v425;
								v428 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, v278, v427, v426);
								v429 = sub_r(R([vdupq_n_u32(0); 1]), v427);
								v430 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, v278, v429, v426);
								v432 = ceq_r(v416, splat(4294967295u32 as u32));
								v433 = and_r(v313, v432);
								v434 = any(&v433);
								if v434 {
									v437 = ceq_r(v410, splat(4294967295u32 as u32));
									v440 = orr_r(v437, ceq_r(v430, R([vdupq_n_u32(0); 1])));
									v441 = and_r(v433, v440);
									v442 = bsl_r(v441, splat(0u32 as u32), v311);
									v443 = orr_r(v310, v441);
									v444 = bic_r(v433, v443);
									v445 = any(&v444);
									if v445 {
										v454 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v455 = fla((cx.fp as u64).wrapping_add(23040), 352);
										id0dfe39264247164(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v444, a0, v410);
										v457 = fla((cx.fp as u64).wrapping_add(52736), 352);
										cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v444, 352);
										cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v444, 352);
										v460 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v444, v454);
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
															v483 = ic16a95b86ab17906(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v479, a0, a1, a2, v41, v410, v464);
															v484 = ceq_r(v483, R([vdupq_n_u32(0); 1]));
															v485 = v484;
															v486 = bic_r(v479, v485);
															v487 = any(&v486);
															if v487 {
																v490 = i1c7c4e48c48be848(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v486, a0, a1, a2, v41, v464, (-1i64 as i32));
																v492 = bsl_r(v486, ceq_r(v490, R([vdupq_n_u32(0); 1])), v484);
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
																v502 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v499, a0, a1, a2, v464, v429, a4, a5, v466);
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
															v516 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v509, v454);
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
										v525 = i2979b42e2eda9014(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v520, a0, v416);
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
													v550 = i0f8eb67c0464cd91(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v546, a0, v416, v532);
													v551 = ceq_r(v550, R([vdupq_n_u32(0); 1]));
													v552 = v551;
													v553 = bic_r(v546, v552);
													v554 = any(&v553);
													if v554 {
														v557 = ic16a95b86ab17906(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, a1, a2, v41, v416, v532);
														v559 = bsl_r(v553, ceq_r(v557, R([vdupq_n_u32(0); 1])), v551);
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
														v567 = i1c7c4e48c48be848(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v564, a0, a1, a2, v41, v532, (1i64 as i32));
														v569 = bsl_r(v564, ceq_r(v567, R([vdupq_n_u32(0); 1])), v562);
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
														v579 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v576, a0, a1, a2, v532, v427, a4, a5, v534);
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
										v599 = orr_r(v596, ceq_r(v430, R([vdupq_n_u32(0); 1])));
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
															v626 = fla((cx.fp as u64).wrapping_add(12032), 80);
															i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v622, a0, v610);
															v628 = fla((cx.fp as u64).wrapping_add(44032), 80);
															cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v622, 80);
															v631 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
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
																		v663 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v664 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v659, a0, v646);
																		v666 = fla((cx.fp as u64).wrapping_add(44032), 80);
																		cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v659, 80);
																		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v659, 80);
																		v670 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v671 = bsl_r(v659, v670, v647);
																		v672 = i7caafe405fdaeaf0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v659, v663);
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
																							v694 = i4e4f05fc920dc476(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v690, a0, v663, splat(v676 as u32));
																							v695 = ceq_r(v694, splat(4294967295u32 as u32));
																							v697 = orr_r(v695, cge_r(v694, v417));
																							v698 = v697;
																							v699 = bic_r(v690, v698);
																							v700 = any(&v699);
																							if v700 {
																								v703 = i0f8eb67c0464cd91(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v699, a0, v671, v694);
																								v705 = bsl_r(v699, ceq_r(v703, R([vdupq_n_u32(0); 1])), v697);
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
																								v713 = ic16a95b86ab17906(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v710, a0, a1, a2, v41, v410, v694);
																								v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 1])), v708);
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
																								v723 = i1c7c4e48c48be848(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v720, a0, a1, a2, v41, v694, (-1i64 as i32));
																								v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 1])), v718);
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
																								v735 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v732, a0, a1, a2, v694, v429, a4, a5, v678);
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
																		v773 = if70c8592002c43e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v769, a0, v410, v755);
																		v774 = ceq_r(v773, R([vdupq_n_u32(0); 1]));
																		v775 = v774;
																		v776 = bic_r(v769, v775);
																		v777 = any(&v776);
																		if v777 {
																			v780 = if70c8592002c43e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v776, a0, v416, v755);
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
																			v789 = i52d17df2696efa41(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v786, a0, a1, a2, v41, v410, v755);
																			v791 = bsl_r(v786, ceq_r(v789, R([vdupq_n_u32(0); 1])), v784);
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
																			v799 = id041785e27391e40(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, a2, v41, v755, (-1i64 as i32));
																			v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 1])), v794);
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
																			v811 = i6eaf37dfa5c9d101(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v808, a0, a1, a2, splat(v755 as u32), v429, a4, a5, v757);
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

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c072adeaeb661df(cx: Cx) {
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
	i5e1ae80c85895823(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c14ebbba2e7b79b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				idef47040e179673a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				i474718e2fca84754(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				i935c61d703f6f730(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				icb06d2586a64428b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c4d31213e0f37cd(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: i64;
	let mut v97: R<2>;
	let mut v83: u32;
	let mut v90: u32;
	let mut v91: i32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v108: i32;
	let mut v105: i32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	'b3: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (a2 & 255u32);
		v29 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		v30 = v24.wrapping_add(324u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v38 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v31.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = ib66b72fd71608d0f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v22, v38, v27);
		v43 = (((v22.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i7e2efd326ba8a0cd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, v43);
		v47 = v22.wrapping_add(((v39.wrapping_add(12u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		if ((((v48.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
			v54 = i5f2a2c461f4c00d0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, a0.wrapping_add(200u64), v44);
			v57 = v54;
			break 'b3;
		} else {
			v57 = 4294967295u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v57 != 4294967295u32)) {
			v60 = a0.wrapping_add(200u64);
			v61 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v60 as u64) as *const u8, (v61 as u64) as *mut u8, 48);
			v63 = (((v61 as u64)) as *const u64).read_unaligned();
			v64 = (cx.fp as u64).wrapping_add(16920);
			v65 = (((v64 as u64)) as *const u32).read_unaligned();
			v70 = (((v63.wrapping_add((((v65.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1, a0, v70);
			v72 = 4u32.wrapping_add(v27);
			v73 = (((v30 as u64)) as *const u32).read_unaligned();
			v80 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(a1).wrapping_add(v72))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v71, v80, v29);
			v97 = splat64(v81 as u64);
			break 'b6;
		} else {
			'b11: {
				v83 = (((v30 as u64)) as *const u32).read_unaligned();
				v90 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v83.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v91 = (v90 as i32);
				v92 = (((v47 as u64)) as *const u32).read_unaligned();
				if ((((v92.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v99 = (((v47 as u64)) as *const u32).read_unaligned();
					if ((((v99.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
						v105 = v91.wrapping_neg();
						v108 = v105;
						break 'b11;
					} else {
						v108 = v91;
						break 'b11;
					}
				} else {
					v108 = v91;
					break 'b11;
				}
			}
			'b16: {
				v109 = 4u32.wrapping_add(v27);
				v110 = (((v30 as u64)) as *const u32).read_unaligned();
				v117 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v110.wrapping_mul(a1).wrapping_add(v109))) as u64))) as u64)) as *const u32).read_unaligned();
				v118 = a0.wrapping_add(200u64);
				v119 = idad7fda32ade1048(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, v118, v44);
				if ((((v117 & 2147483648u32)) != 0u32)) {
					if ((v119 != 4294967295u32)) {
						v126 = ia4a29a0db4092757(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, v118, v119, v117, v29);
						v97 = v126;
						break 'b6;
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			v129 = (((v47 as u64)) as *const u32).read_unaligned();
			v132 = i34cbf322f477fff5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, splat(a1 as u32), v44, ((v129.wrapping_shr(8u32 as u32) & 255u32)), v108);
			v133 = ia4b87348f41aab51(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, v26, v44, v132, v117, v29);
			v97 = v133;
			break 'b6;
		}
	}
	return v97;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c97c200a49fa315(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cc04e46538e6763(cx: Cx) {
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
	ifa8ab4cb9d629493(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d1524254a4a53b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i23f880c6baf76a47(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i9076c3faa56eb8b7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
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
								v121 = add_r(a3, splat(216u32 as u32));
								i23f880c6baf76a47(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d21605318a47632(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v39, splat(v49 as u32), v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d45131c40d78a68(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v2, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), at((cx.fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 352), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(176u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(264u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(272u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(280u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(288u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(296u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(300u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(304u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(308u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(312u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(316u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(320u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(324u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(328u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(332u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(336u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(344u64)).wrapping_add(j as u64 * 352)) as *mut u8);
	return ;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d522a394dccc563(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = i7f1ab3da0f26af1b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v20);
			v34 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8def1bec681feb92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = ia2beed2eaf4251ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8def3f6ff1ee2a78(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v22: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = ia2e282ef2aed95cc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, a1, v16);
				v19 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e747c2508817179(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v114 = (words1(v113)[first(&v53) & 15] != 0);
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
								v129 = (cx.fp as u64).wrapping_add(20480);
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
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eb6b2b2eebe41f1(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	'b3: {
		v1 = k;
		v7 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v8 = v7;
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(16u64 as u64));
			v13 = lda_u64(v12, v9);
			v14 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, v13);
			v15 = lda_u64(v12, v9);
			v17 = lda_u32_o(add64(v15, splat64(8u64 as u64)), v9);
			v19 = bsl_r(v9, sub_r(v14, v17), splat(0u32 as u32));
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v22;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ecab8f3ed5c20e5(cx: Cx) {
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
	ib8d5ef82386b0039(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f1d3e2189c64f39(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: bool;
	let mut v126: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v231: u32;
	let mut v249: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 15] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v147)) {
				return ;
			} else {
				'b18: {
					v151 = (v86 == 0u32);
					if v151 {
						v155 = v87;
						break 'b18;
					} else {
						v155 = splat(if v151 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v156 = v155;
					v157 = and_r(v11, v156);
					v158 = any(&v157);
					if v158 {
						v160 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v162 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v60, v162);
						v164 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v157, 16);
						stj_u64(v157, splat64(v163 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
						v167 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v169 = (((v163.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v157, splat(v169 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
						v171 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v157, 16);
						v173 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v157, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v157, 16);
						if v158 {
							(v186, v187, v188) = (splat(v43 as u32), 0u32, splat(v43 as u32));
							'l24: loop {
								v189 = fla((cx.fp as u64).wrapping_add(23296), 24);
								v191 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v192 = bsl_r(v157, splat(v191 as u32), v186);
								v194 = add_r(sub_r(v192, splat(3u32 as u32)), splat(v187 as u32));
								v195 = fla((cx.fp as u64).wrapping_add(24064), 24);
								ib06cf28b70f8e9a5(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v139, v194);
								v197 = fla((cx.fp as u64).wrapping_add(36864), 24);
								cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v157, 24);
								cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v157, 24);
								v200 = i09b6609632497e2e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v189);
								v201 = i4d4b22c2ccc86c59(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v160, v189, v200);
								v205 = v131.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v187)) as u64)));
								v207 = ceq_r(v201, splat(4294967295u32 as u32));
								v208 = and_r(v157, v207);
								v209 = bic_r(v157, v207);
								v211 = bsl_r(v209, v201, bsl_r(v208, splat(0u32 as u32), v188));
								(((v205 as u64)) as *mut u32).write_unaligned((words1(v211)[last(&v157)] as u32));
								if v158 {
									v216 = v187.wrapping_add(1u32);
									if v158 {
										if ((v216 < 3u32)) {
											(v186, v187, v188) = (v192, v216, v211);
											continue 'l24;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				v178 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v179 = fla((cx.fp as u64).wrapping_add(27392), 168);
				ib46365a080453492(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v139, v86);
				v181 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v11, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v11, 168);
				v184 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v86);
				(v224, v225, v226, v227) = (v11, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v228 = any(&v224);
						if v228 {
							v234 = clt_r(v225, splat(v184 as u32));
							v235 = and_r(v224, v234);
							v236 = any(&v235);
							if v236 {
								v239 = i6ac9d49741392ade(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v235, v178, v225);
								v240 = v239;
								v241 = and_r(v235, v240);
								v242 = bic_r(v235, v240);
								v244 = bsl_r(v242, splat(0u32 as u32), bsl_r(v241, splat(1u32 as u32), v226));
								v246 = bsl_r(v235, add_r(v227, v244), v227);
								if v236 {
									v249 = add_r(v225, splat(a31 as u32));
									(v224, v225, v226, v227) = (v235, v249, v244, v246);
									continue 'l25;
								} else {
									v230 = v246;
									break 'b34;
								}
							} else {
								v230 = v227;
								break 'b34;
							}
						} else {
							v230 = v227;
							break 'b34;
						}
					}
					v231 = ia61153c54763d0d3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v230, a30, a31, a27);
					if v90 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f290c2833b6dcdc(cx: Cx) {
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
	ib09098085eb2a4c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f30984ca76c08c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f539a192d14c887(cx: Cx) {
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
	i8c14ebbba2e7b79b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f68c49ab200d871(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

