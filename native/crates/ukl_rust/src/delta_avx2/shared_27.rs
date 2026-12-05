//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ae0d8939da68b6e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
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
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v296: R<2>;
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
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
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
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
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
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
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
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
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
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v178: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v470: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v383: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v538: bool;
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
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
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
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v564: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v260: R<1>;
	let mut v518: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v613: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v638: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v595: R<1>;
	let mut v653: bool;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v756: R<1>;
	let mut v757: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: u32;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v761: bool;
	let mut v682: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v796: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v827: u32;
	let mut v751: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = add_r(a2, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = ibeb73b3ae1b882a8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v40);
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
						v73 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v56, v70), 1);
						v75 = i4b620d9a7c9506a4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, a0, a1, v41, v64, v73);
						v76 = a0.wrapping_add(200u64);
						v77 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, v32, v76, v41);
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
									v102 = id70b1a52f0166255(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v92, a0, a1, a2, v77, a3, a4, a5, 0u32);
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
						v120 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v99, v117), 1);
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
									v137 = i7024a20181c2466f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v132, a0, v120);
									v140 = v137;
									break 'b29;
								} else {
									v140 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v141 = bsl_r(v133, splat(0u32 as u32), v140);
								v142 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v32, v76, v41);
								v143 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v127, v48), 1);
								v146 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v147 = v146;
								v148 = and_r(v127, v147);
								v149 = any(&v148);
								if v149 {
									v151 = (((v65 as u64)) as *const u32).read_unaligned();
									v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), a1), splat(2u32 as u32))));
									v158 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v148, v155), 1);
									v161 = bsl_r(v148, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v146);
									v164 = v161;
									break 'b41;
								} else {
									v164 = v146;
									break 'b41;
								}
							}
							v165 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v166 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i50ac238038aa5743(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, a0, a1, a2, v41, v75);
							v168 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v127, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v127, 352);
							v171 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v165);
							(v173, v174, v175, v176, v177) = (v127, v171, v126, splat(0u32 as u32), v125);
							'l47: loop {
								'b64: {
									v178 = any(&v173);
									if v178 {
										v187 = cne_r(v174, splat(4294967295u32 as u32));
										v188 = and_r(v173, v187);
										v189 = any(&v188);
										if v189 {
											'b78: {
												v192 = and_r(v188, v131);
												v193 = any(&v192);
												if v193 {
													'b84: {
														v196 = cge_r(v174, v141);
														v197 = v196;
														v198 = bic_r(v192, v197);
														v199 = any(&v198);
														if v199 {
															v209 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v198, splat64(a0 as u64), v120, v174);
															v211 = bsl_r(v198, ceq_r(v209, R([vdupq_n_u32(0); 1])), v196);
															v214 = v211;
															break 'b84;
														} else {
															v214 = v196;
															break 'b84;
														}
													}
													v215 = bsl_r(v192, v214, v113);
													v202 = v215;
													break 'b78;
												} else {
													v202 = v113;
													break 'b78;
												}
											}
											'b95: {
												v203 = v202;
												v204 = and_r(v188, v203);
												v205 = bic_r(v188, v204);
												v206 = bic_r(v205, v175);
												v207 = any(&v206);
												if v207 {
													v217 = i9f12714301f57b47(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v206, a0, a1, a2, v41, v75, v174);
													v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
													v220 = and_r(v206, v219);
													v221 = orr_r(v204, v220);
													v222 = bic_r(v206, v221);
													v223 = bic_r(v222, v175);
													v224 = any(&v223);
													if v224 {
														'b112: {
															v233 = cne_r(v142, splat(4294967295u32 as u32));
															v234 = v233;
															v235 = and_r(v223, v234);
															v236 = any(&v235);
															if v236 {
																v239 = i55a94de7c7b5be19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v235, a0, v32, v76, v41, v142, v75, v174, v164);
																v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 1])), v233);
																v244 = v241;
																break 'b112;
															} else {
																v244 = v233;
																break 'b112;
															}
														}
														v245 = v244;
														v246 = and_r(v223, v245);
														v247 = orr_r(v221, v246);
														v248 = bic_r(v223, v247);
														v249 = bic_r(v248, v175);
														v250 = any(&v249);
														if v250 {
															v252 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v249, a0, a1, a2, v174, splat((1i64 as i32) as u32), a4, a5, v176);
															v253 = bsl_r(v249, v252, v176);
															if a3 {
																v256 = bsl_r(v249, v252, v177);
																v257 = orr_r(v175, v249);
																(v227, v228, v229) = (v257, v253, v256);
																break 'b95;
															} else {
																(v227, v228, v229) = (v175, v253, v177);
																break 'b95;
															}
														} else {
															(v227, v228, v229) = (v175, v176, v177);
															break 'b95;
														}
													} else {
														(v227, v228, v229) = (v175, v176, v177);
														break 'b95;
													}
												} else {
													(v227, v228, v229) = (v175, v176, v177);
													break 'b95;
												}
											}
											v230 = bic_r(v188, v227);
											v231 = any(&v230);
											if v231 {
												v260 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v230, v165);
												(v173, v174, v175, v176, v177) = (v230, v260, v227, v228, v229);
												continue 'l47;
											} else {
												(v180, v181, v182) = (v227, v228, v229);
												break 'b64;
											}
										} else {
											(v180, v181, v182) = (v175, v176, v177);
											break 'b64;
										}
									} else {
										(v180, v181, v182) = (v175, v176, v177);
										break 'b64;
									}
								}
								v183 = bic_r(v127, v180);
								v184 = any(&v183);
								if v184 {
									'b87: {
										v264 = cne_r(v142, splat(4294967295u32 as u32));
										v265 = and_r(v183, v264);
										v266 = bic_r(v183, v264);
										v267 = any(&v265);
										if v267 {
											v270 = if2b8490af0017182(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v265, a0, a1, a2, v142, a3, a4, a5, v181);
											v273 = v270;
											break 'b87;
										} else {
											v273 = splat(v12 as u32);
											break 'b87;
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
					v279 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v87, v32, v278, v41);
					v281 = cne_r(v279, splat(4294967295u32 as u32));
					v282 = and_r(v87, v281);
					v283 = any(&v282);
					if v283 {
						v286 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v278 as u64); 8], &v282, 48);
						v288 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v289 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v291 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v279));
						v294 = lda_u32(add64(v289, cat_w(v291, R([vdupq_n_u32(0); 1]))), v282);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v278 as u64); 8], &v282, 48);
						v296 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v300 = lda_u32(add64(v296, cat_w(add_r(v291, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v282);
						v302 = cge_r(v294, v300);
						v303 = and_r(v282, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v85);
						v305 = orr_r(v84, v303);
						v306 = bic_r(v282, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), [(v278 as u64); 8], &v306, 48);
							v318 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v319 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v320 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v279), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
							v326 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v294, v305, splat(v27 as u32), v86, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b50: {
												v350 = if800d1d4dcbf1553(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v346, splat64(a0 as u64), a1, a2, v326, v330);
												v352 = ceq_r(v350, R([vdupq_n_u32(0); 1]));
												v353 = and_r(v346, v352);
												v354 = bic_r(v346, v353);
												v355 = bic_r(v354, v331);
												v356 = any(&v355);
												if v356 {
													v360 = lda_u64(add64(v326, splat64(600u64 as u64)), v355);
													v366 = lda_u32(add64(v326, add64(v360, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v355);
													v367 = bsl_r(v355, v366, v332);
													v368 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v355, a0, a1, a2, v330, v367, a4, a5, v333);
													v369 = bsl_r(v355, v368, v333);
													if a3 {
														v379 = bsl_r(v355, v368, v334);
														v380 = orr_r(v331, v355);
														(v372, v373, v374, v375) = (v380, v367, v369, v379);
														break 'b50;
													} else {
														(v372, v373, v374, v375) = (v331, v367, v369, v334);
														break 'b50;
													}
												} else {
													(v372, v373, v374, v375) = (v331, v332, v333, v334);
													break 'b50;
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
					v386 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v278 as u64); 8], &v313, 48);
					v388 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v389 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v390 = cle_r(v389, splat(1u32 as u32));
					v391 = v390;
					v392 = bic_r(v313, v391);
					v393 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v394 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v398 = ceq_r(orr_r(v390, ceq_r(v394, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v399 = and_r(v313, v398);
					v400 = bsl_r(v399, splat(0u32 as u32), v311);
					v401 = orr_r(v310, v399);
					v402 = bic_r(v313, v401);
					v403 = any(&v402);
					if v403 {
						'b46: {
							v406 = mul_r(splat(8u32 as u32), v41);
							v409 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32))));
							v412 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v402, v409), 1);
							v415 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32))));
							v418 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v402, v415), 1);
							v419 = i7024a20181c2466f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v402, a0, v412);
							v420 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v402, v48), 1);
							v424 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v420.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v425 = bic_r(v402, v424);
							v427 = bsl_r(v425, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v428 = i3013931aecdadde0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v402, a0, a1);
							v429 = v427;
							v430 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v402, v278, v429, v428);
							v431 = sub_r(R([vdupq_n_u32(0); 1]), v429);
							v432 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v402, v278, v431, v428);
							v434 = ceq_r(v418, splat(4294967295u32 as u32));
							v435 = and_r(v402, v434);
							v436 = any(&v435);
							if v436 {
								v439 = ceq_r(v412, splat(4294967295u32 as u32));
								v442 = orr_r(v439, ceq_r(v432, R([vdupq_n_u32(0); 1])));
								v443 = and_r(v435, v442);
								v444 = bsl_r(v443, splat(0u32 as u32), v400);
								v445 = orr_r(v401, v443);
								v446 = bic_r(v435, v445);
								v447 = any(&v446);
								if v447 {
									v456 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v457 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i6c8d5584fb62984f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v446, a0, v412);
									v459 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v446, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v446, 352);
									v462 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v446, v456);
									(v465, v466, v467, v468, v469) = (v446, v462, v445, v312, v444);
									'l51: loop {
										'b67: {
											v470 = any(&v465);
											if v470 {
												v480 = cne_r(v466, splat(4294967295u32 as u32));
												v481 = and_r(v465, v480);
												v482 = any(&v481);
												if v482 {
													'b81: {
														v485 = i9f12714301f57b47(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v481, a0, a1, a2, v41, v412, v466);
														v486 = ceq_r(v485, R([vdupq_n_u32(0); 1]));
														v487 = v486;
														v488 = bic_r(v481, v487);
														v489 = any(&v488);
														if v489 {
															v492 = i757d6d63ec496efb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v488, a0, a1, a2, v41, v466, (-1i64 as i32));
															v494 = bsl_r(v488, ceq_r(v492, R([vdupq_n_u32(0); 1])), v486);
															v497 = v494;
															break 'b81;
														} else {
															v497 = v486;
															break 'b81;
														}
													}
													'b98: {
														v498 = v497;
														v499 = and_r(v481, v498);
														v500 = bic_r(v481, v499);
														v501 = bic_r(v500, v467);
														v502 = any(&v501);
														if v502 {
															v504 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v501, a0, a1, a2, v466, v431, a4, a5, v468);
															v505 = bsl_r(v501, v504, v468);
															if a3 {
																v514 = bsl_r(v501, v504, v469);
																v515 = orr_r(v467, v501);
																(v508, v509, v510) = (v515, v505, v514);
																break 'b98;
															} else {
																(v508, v509, v510) = (v467, v505, v469);
																break 'b98;
															}
														} else {
															(v508, v509, v510) = (v467, v468, v469);
															break 'b98;
														}
													}
													v511 = bic_r(v481, v508);
													v512 = any(&v511);
													if v512 {
														v518 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v511, v456);
														(v465, v466, v467, v468, v469) = (v511, v518, v508, v509, v510);
														continue 'l51;
													} else {
														(v472, v473, v474) = (v508, v509, v510);
														break 'b67;
													}
												} else {
													(v472, v473, v474) = (v467, v468, v469);
													break 'b67;
												}
											} else {
												(v472, v473, v474) = (v467, v468, v469);
												break 'b67;
											}
										}
										v475 = bic_r(v446, v472);
										v476 = bsl_r(v475, v473, v474);
										v477 = orr_r(v472, v475);
										(v450, v451, v452) = (v477, v473, v476);
										break 'b46;
									}
								} else {
									(v450, v451, v452) = (v445, v312, v444);
									break 'b46;
								}
							} else {
								(v450, v451, v452) = (v401, v312, v400);
								break 'b46;
							}
						}
						v453 = bic_r(v402, v450);
						v454 = any(&v453);
						if v454 {
							'b68: {
								v521 = v430;
								v522 = and_r(v453, v521);
								v523 = bic_r(v453, v521);
								v524 = any(&v522);
								if v524 {
									v527 = i7024a20181c2466f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v522, a0, v418);
									v530 = v527;
									break 'b68;
								} else {
									v530 = splat(v12 as u32);
									break 'b68;
								}
							}
							v531 = bsl_r(v523, v419, v530);
							(v533, v534, v535, v536, v537) = (v453, v419, v450, v451, v452);
							'l75: loop {
								'b92: {
									v538 = any(&v533);
									if v538 {
										v547 = clt_r(v534, v531);
										v548 = and_r(v533, v547);
										v549 = any(&v548);
										if v549 {
											'b109: {
												v552 = i6e0ffdc446b2cd8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v418, v534);
												v553 = ceq_r(v552, R([vdupq_n_u32(0); 1]));
												v554 = v553;
												v555 = bic_r(v548, v554);
												v556 = any(&v555);
												if v556 {
													v559 = i9f12714301f57b47(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v555, a0, a1, a2, v41, v418, v534);
													v561 = bsl_r(v555, ceq_r(v559, R([vdupq_n_u32(0); 1])), v553);
													v564 = v561;
													break 'b109;
												} else {
													v564 = v553;
													break 'b109;
												}
											}
											'b118: {
												v565 = v564;
												v566 = bic_r(v548, v565);
												v567 = any(&v566);
												if v567 {
													v569 = i757d6d63ec496efb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v566, a0, a1, a2, v41, v534, (1i64 as i32));
													v571 = bsl_r(v566, ceq_r(v569, R([vdupq_n_u32(0); 1])), v564);
													v574 = v571;
													break 'b118;
												} else {
													v574 = v564;
													break 'b118;
												}
											}
											'b130: {
												v575 = v574;
												v576 = and_r(v548, v575);
												v577 = bic_r(v548, v576);
												v578 = bic_r(v577, v535);
												v579 = any(&v578);
												if v579 {
													v581 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v578, a0, a1, a2, v534, v429, a4, a5, v536);
													v582 = bsl_r(v578, v581, v536);
													if a3 {
														v591 = bsl_r(v578, v581, v537);
														v592 = orr_r(v535, v578);
														(v585, v586, v587) = (v592, v582, v591);
														break 'b130;
													} else {
														(v585, v586, v587) = (v535, v582, v537);
														break 'b130;
													}
												} else {
													(v585, v586, v587) = (v535, v536, v537);
													break 'b130;
												}
											}
											v588 = bic_r(v548, v585);
											v589 = any(&v588);
											if v589 {
												v595 = add_r(v534, splat(1u32 as u32));
												(v533, v534, v535, v536, v537) = (v588, v595, v585, v586, v587);
												continue 'l75;
											} else {
												(v540, v541, v542) = (v585, v586, v587);
												break 'b92;
											}
										} else {
											(v540, v541, v542) = (v535, v536, v537);
											break 'b92;
										}
									} else {
										(v540, v541, v542) = (v535, v536, v537);
										break 'b92;
									}
								}
								v543 = bic_r(v453, v540);
								v544 = any(&v543);
								if v544 {
									v598 = ceq_r(v412, splat(4294967295u32 as u32));
									v601 = orr_r(v598, ceq_r(v432, R([vdupq_n_u32(0); 1])));
									v602 = and_r(v543, v601);
									v603 = bsl_r(v602, v541, v542);
									v604 = orr_r(v540, v602);
									v605 = bic_r(v543, v604);
									v606 = any(&v605);
									if v606 {
										(v611, v612) = (v605, v418);
										'l115: loop {
											'b127: {
												v613 = any(&v611);
												if v613 {
													v620 = cne_r(v612, splat(4294967295u32 as u32));
													v623 = and_r(v620, cne_r(v612, v412));
													v624 = and_r(v611, v623);
													v625 = any(&v624);
													if v625 {
														v628 = fla((cx.fp as u64).wrapping_add(12032), 80);
														if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v624, a0, v612);
														v630 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v624, 80);
														v633 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v634 = bsl_r(v624, v633, v612);
														v635 = bic_r(v624, v604);
														(v611, v612) = (v635, v634);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v616 = ceq_r(v612, v412);
												v617 = and_r(v605, v616);
												v618 = any(&v617);
												if v618 {
													v638 = bsl_r(v617, v418, v612);
													(v647, v648, v649, v650, v651, v652) = (v617, v638, splat(v12 as u32), v604, v541, v603);
													'l135: loop {
														'b143: {
															v653 = any(&v647);
															if v653 {
																v660 = cne_r(v648, v412);
																v661 = and_r(v647, v660);
																v662 = any(&v661);
																if v662 {
																	v665 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v666 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v661, a0, v648);
																	v668 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v661, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v661, 80);
																	v672 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v673 = bsl_r(v661, v672, v649);
																	v674 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v661, v665);
																	(v677, v678, v679, v680, v681) = (v661, 0u32, v650, v651, v652);
																	'l145: loop {
																		'b155: {
																			v682 = any(&v677);
																			if v682 {
																				v691 = clt_r(splat(v678 as u32), v674);
																				v692 = and_r(v677, v691);
																				v693 = any(&v692);
																				if v693 {
																					'b161: {
																						v696 = i42c5f03e0c02582b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v692, a0, v665, splat(v678 as u32));
																						v697 = ceq_r(v696, splat(4294967295u32 as u32));
																						v699 = orr_r(v697, cge_r(v696, v419));
																						v700 = v699;
																						v701 = bic_r(v692, v700);
																						v702 = any(&v701);
																						if v702 {
																							v705 = i6e0ffdc446b2cd8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v701, a0, v673, v696);
																							v707 = bsl_r(v701, ceq_r(v705, R([vdupq_n_u32(0); 1])), v699);
																							v710 = v707;
																							break 'b161;
																						} else {
																							v710 = v699;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v711 = v710;
																						v712 = bic_r(v692, v711);
																						v713 = any(&v712);
																						if v713 {
																							v715 = i9f12714301f57b47(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v712, a0, a1, a2, v41, v412, v696);
																							v717 = bsl_r(v712, ceq_r(v715, R([vdupq_n_u32(0); 1])), v710);
																							v720 = v717;
																							break 'b167;
																						} else {
																							v720 = v710;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v721 = v720;
																						v722 = bic_r(v692, v721);
																						v723 = any(&v722);
																						if v723 {
																							v725 = i757d6d63ec496efb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v722, a0, a1, a2, v41, v696, (-1i64 as i32));
																							v727 = bsl_r(v722, ceq_r(v725, R([vdupq_n_u32(0); 1])), v720);
																							v730 = v727;
																							break 'b173;
																						} else {
																							v730 = v720;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v731 = v730;
																						v732 = and_r(v692, v731);
																						v733 = bic_r(v692, v732);
																						v734 = bic_r(v733, v679);
																						v735 = any(&v734);
																						if v735 {
																							v737 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v734, a0, a1, a2, v696, v431, a4, a5, v680);
																							v738 = bsl_r(v734, v737, v680);
																							if a3 {
																								v747 = bsl_r(v734, v737, v681);
																								v748 = orr_r(v679, v734);
																								(v741, v742, v743) = (v748, v738, v747);
																								break 'b183;
																							} else {
																								(v741, v742, v743) = (v679, v738, v681);
																								break 'b183;
																							}
																						} else {
																							(v741, v742, v743) = (v679, v680, v681);
																							break 'b183;
																						}
																					}
																					v744 = bic_r(v692, v741);
																					v745 = any(&v744);
																					if v745 {
																						v751 = v678.wrapping_add(1u32);
																						(v677, v678, v679, v680, v681) = (v744, v751, v741, v742, v743);
																						continue 'l145;
																					} else {
																						(v684, v685, v686) = (v741, v742, v743);
																						break 'b155;
																					}
																				} else {
																					(v684, v685, v686) = (v679, v680, v681);
																					break 'b155;
																				}
																			} else {
																				(v684, v685, v686) = (v679, v680, v681);
																				break 'b155;
																			}
																		}
																		v687 = bic_r(v661, v684);
																		v688 = bsl_r(v687, v673, v648);
																		(v647, v648, v649, v650, v651, v652) = (v687, v688, v673, v684, v685, v686);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v655 = bic_r(v617, v650);
														v656 = bsl_r(v655, v651, v652);
														v657 = orr_r(v650, v655);
														(v641, v642, v643) = (v657, v651, v656);
														break 'b136;
													}
												} else {
													(v641, v642, v643) = (v604, v541, v603);
													break 'b136;
												}
											}
											v644 = bic_r(v605, v641);
											v645 = any(&v644);
											if v645 {
												(v756, v757, v758, v759, v760) = (v644, 0u32, v641, v642, v643);
												'l144: loop {
													'b152: {
														v761 = any(&v756);
														if v761 {
															v770 = clt_r(splat(v757 as u32), v419);
															v771 = and_r(v756, v770);
															v772 = any(&v771);
															if v772 {
																'b160: {
																	v775 = ic6112d202a0f5c60(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v771, a0, v412, v757);
																	v776 = ceq_r(v775, R([vdupq_n_u32(0); 1]));
																	v777 = v776;
																	v778 = bic_r(v771, v777);
																	v779 = any(&v778);
																	if v779 {
																		v782 = ic6112d202a0f5c60(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v778, a0, v418, v757);
																		v783 = bsl_r(v778, v782, v776);
																		v786 = v783;
																		break 'b160;
																	} else {
																		v786 = v776;
																		break 'b160;
																	}
																}
																'b166: {
																	v787 = v786;
																	v788 = bic_r(v771, v787);
																	v789 = any(&v788);
																	if v789 {
																		v791 = i51a3e3e9aefffbc6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v788, a0, a1, a2, v41, v412, v757);
																		v793 = bsl_r(v788, ceq_r(v791, R([vdupq_n_u32(0); 1])), v786);
																		v796 = v793;
																		break 'b166;
																	} else {
																		v796 = v786;
																		break 'b166;
																	}
																}
																'b172: {
																	v797 = v796;
																	v798 = bic_r(v771, v797);
																	v799 = any(&v798);
																	if v799 {
																		v801 = i1bc70fb99a9586e5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v798, a0, a1, a2, v41, v757, (-1i64 as i32));
																		v803 = bsl_r(v798, ceq_r(v801, R([vdupq_n_u32(0); 1])), v796);
																		v806 = v803;
																		break 'b172;
																	} else {
																		v806 = v796;
																		break 'b172;
																	}
																}
																'b180: {
																	v807 = v806;
																	v808 = and_r(v771, v807);
																	v809 = bic_r(v771, v808);
																	v810 = bic_r(v809, v758);
																	v811 = any(&v810);
																	if v811 {
																		v813 = ie4571fab359de0d5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v810, a0, a1, a2, splat(v757 as u32), v431, a4, a5, v759);
																		v814 = bsl_r(v810, v813, v759);
																		if a3 {
																			v823 = bsl_r(v810, v813, v760);
																			v824 = orr_r(v758, v810);
																			(v817, v818, v819) = (v824, v814, v823);
																			break 'b180;
																		} else {
																			(v817, v818, v819) = (v758, v814, v760);
																			break 'b180;
																		}
																	} else {
																		(v817, v818, v819) = (v758, v759, v760);
																		break 'b180;
																	}
																}
																v820 = bic_r(v771, v817);
																v821 = any(&v820);
																if v821 {
																	v827 = v757.wrapping_add(1u32);
																	(v756, v757, v758, v759, v760) = (v820, v827, v817, v818, v819);
																	continue 'l144;
																} else {
																	(v763, v764, v765) = (v817, v818, v819);
																	break 'b152;
																}
															} else {
																(v763, v764, v765) = (v758, v759, v760);
																break 'b152;
															}
														} else {
															(v763, v764, v765) = (v758, v759, v760);
															break 'b152;
														}
													}
													v766 = bic_r(v644, v763);
													v767 = bsl_r(v766, v764, v765);
													v60 = v767;
													break 'b5;
												}
											} else {
												v60 = v643;
												break 'b5;
											}
										}
									} else {
										v60 = v603;
										break 'b5;
									}
								} else {
									v60 = v542;
									break 'b5;
								}
							}
						} else {
							v60 = v452;
							break 'b5;
						}
					} else {
						v60 = v400;
						break 'b5;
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

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6af92b049e0b6921(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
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
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = cne_r(v88, splat(0u32 as u32));
				v102 = and_r(v97, v101);
				v103 = orr_r(v96, v102);
				v104 = bic_r(v97, v103);
				v105 = any(&v104);
				if v105 {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v62, v65, true);
					v111 = (cx.fp as u64).wrapping_add(75776);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v116 = (cx.fp as u64).wrapping_add(33280);
					v117 = v62.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v118);
					v120 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v119, v115);
					v122 = (cx.fp as u64).wrapping_add(59392);
					core::ptr::copy((v122 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
					core::ptr::copy((v120 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
					v125 = (((v117 as u64)) as *const u32).read_unaligned();
					v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v125);
					v127 = (cx.fp as u64).wrapping_add(37632);
					v129 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v48, v129);
					v131 = (cx.fp as u64).wrapping_add(56320);
					core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v133 = (((v131 as u64)) as *const u64).read_unaligned();
					v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v130, v108, v135);
					v138 = (cx.fp as u64).wrapping_add(81920);
					core::ptr::copy((v138 as u64) as *const u8, (v136 as u64) as *mut u8, 104);
					core::ptr::copy((v136 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
					v141 = (cx.fp as u64).wrapping_add(44288);
					i76bff079c21a43af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v108, v116, v126, v127);
					v143 = (cx.fp as u64).wrapping_add(87552);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 352);
					if52e371d20050f12(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v104, v141, v126, v73);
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

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b228001c7ab090b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v166: u32;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v218: u32;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v207: R<1>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v252: R<1>;
	let mut v188: R<1>;
	let mut v190: u32;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v244: u32;
	v16 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v16, v111);
			v113 = bic_r(v16, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								'b29: {
									v166 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v166 == 1u32)) {
										v184 = (((v118.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
										v187 = v184;
										break 'b29;
									} else {
										v187 = 0u32;
										break 'b29;
									}
								}
								v188 = add_r(splat(v187 as u32), v104);
								v190 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v192 = add_r(splat(v190 as u32), mul_r(splat(4u32 as u32), v188));
								v195 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v192), 1);
								(v151, v152, v153) = (v195, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b30: {
									v170 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v171 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v173 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v175 = add_r(splat(v173 as u32), mul_r(splat(4u32 as u32), v171));
									v178 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v175), 1);
									v180 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v180 != 0u32)) {
										v198 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v198);
										v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
										v205 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v113, v202), 1);
										v209 = v205;
										break 'b30;
									} else {
										v207 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v209 = v207;
										break 'b30;
									}
								}
								v213 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v209), splat(1u32 as u32))));
								v216 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v213), 1);
								(v151, v152, v153) = (v178, v209, v216);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v218 = 0u32;
							'l26: loop {
								v219 = 4u32.wrapping_mul(v218);
								v220 = add_r(v133, splat(v219 as u32));
								{ let i = words1(v220); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v244 = v218.wrapping_add(1u32);
									if v114 {
										if ((v244 < v128)) {
											v218 = v244;
											continue 'l26;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v225 = add_r(v133, splat(0u32 as u32));
				{ let i = words1(v225); stj_u32(v113, v151, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v229 = add_r(v133, splat(4u32 as u32));
				{ let i = words1(v229); stj_u32(v113, v152, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v133, splat(8u32 as u32));
				{ let i = words1(v233); stj_u32(v113, splat(1u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v128 > 4u32)) {
					v252 = add_r(v133, splat(16u32 as u32));
					{ let i = words1(v252); stj_u32(v113, v153, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b34ac66fb0db1e6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	'b5: {
		v5 = k;
		v20 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v23 = cne_r(and_r(v20, splat(65535u32 as u32)), splat(44u32 as u32));
		v24 = and_r(v5, v23);
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = fla((cx.fp as u64).wrapping_add(1536), 24);
			i86e7e4f52bc0a9f8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v25, a0, a1);
			v30 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v25, 24);
			v33 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v35 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v37 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v38 = clt_r(v35, v37);
			v39 = v38;
			v40 = and_r(v25, v39);
			v42 = add64(v33, cat_w(v35, R([vdupq_n_u32(0); 1])));
			v43 = lda_u8(v42, v40);
			v46 = and_r(v38, ceq_r(v43, splat((45i64 as i32) as u32)));
			v47 = lda_u8(v42, v40);
			v49 = ceq_r(v47, splat((45i64 as i32) as u32));
			v50 = v49;
			v51 = bic_r(v40, v50);
			v52 = lda_u8(v42, v51);
			v57 = and_r(v38, orr_r(v49, ceq_r(v52, splat((43i64 as i32) as u32))));
			v58 = and_r(v25, v57);
			v60 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
			v62 = ceq_r(v60, v37);
			v63 = and_r(v25, v62);
			v64 = orr_r(v24, v63);
			v65 = bic_r(v25, v64);
			v66 = any(&v65);
			if v66 {
				v71 = v46;
				v72 = bic_r(v65, v71);
				v73 = bsl_w(v72, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v76, v77, v78, v79, v80) = (v65, v60, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v64);
				'l6: loop {
					'b11: {
						v81 = any(&v76);
						if v81 {
							v90 = clt_r(v77, v37);
							v91 = and_r(v76, v90);
							v92 = any(&v91);
							if v92 {
								v97 = lda_u8(add64(v33, cat_w(v77, R([vdupq_n_u32(0); 1]))), v91);
								v99 = sub_r(v97, splat(48u32 as u32));
								v100 = cgt_r(v99, splat(9u32 as u32));
								v101 = v100;
								v102 = bic_r(v91, v101);
								v103 = cat_w(v99, R([vdupq_n_u32(0); 1]));
								v104 = sub64(v73, v103);
								v108 = orr_r(v100, lt64(({ let w0 = l64(v104); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v78));
								v109 = and_r(v91, v108);
								v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
								v111 = orr_r(v80, v109);
								v112 = bic_r(v91, v111);
								v115 = bsl_w(v112, add64(mul64(v78, splat64(10u64 as u64)), v103), v78);
								v116 = any(&v112);
								if v116 {
									v120 = bsl_r(v112, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78, v79, v80) = (v112, v120, v115, v110, v111);
									continue 'l6;
								} else {
									(v83, v84, v85) = (v111, v115, v110);
									break 'b11;
								}
							} else {
								(v83, v84, v85) = (v80, v78, v79);
								break 'b11;
							}
						} else {
							(v83, v84, v85) = (v80, v78, v79);
							break 'b11;
						}
					}
					v86 = bic_r(v65, v83);
					v87 = any(&v86);
					if v87 {
						v123 = bic_r(v86, v71);
						v125 = sub64(splat64(0u64 as u64), v84);
						sta_u64(a2, v86, bsl_w(v123, v84, v125));
						v129 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v85);
						v69 = v129;
						break 'b5;
					} else {
						v69 = v85;
						break 'b5;
					}
				}
			} else {
				v69 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v69;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5bca6f2e5b53d6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v33: R<1>;
	let mut v57: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27, v28) = (v1, 0u32, splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(splat(v25 as u32), v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, a0, a1, v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28) = (v53, v57, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b75657a33693c9c(cx: Cx) {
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
	i9deec9ba55ceafc6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b9f06efaed89974(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i5e694c2f2d116d3c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, v15, a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be7be692617f40e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v37: bool;
	let mut v35: bool;
	let mut v67: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	'b3: {
		v2 = k;
		v22 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(a3)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v27, a4);
		v31 = (((a0.wrapping_add(((v28 as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 6u32);
		if v32 {
			v37 = v32;
			break 'b3;
		} else {
			v35 = (v31 == 8u32);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		if v37 {
			v67 = 0u32;
			break 'b6;
		} else {
			v42 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((((v43 & 255u32)) != 255u32)) {
				v67 = 0u32;
				break 'b6;
			} else {
				if ((v31 == 7u32)) {
					v67 = 0u32;
					break 'b6;
				} else {
					if ((v31 == 5u32)) {
						v67 = 0u32;
						break 'b6;
					} else {
						v54 = (((v42 as u64)) as *const u32).read_unaligned();
						if ((((v54.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v67 = 0u32;
							break 'b6;
						} else {
							v63 = (((a0.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = i0e419b8df8be9c7b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, v63);
							if ((v64 == 4294967295u32)) {
								v67 = 0u32;
								break 'b6;
							} else {
								v76 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v64).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 == 4294967295u32)) {
									v67 = 0u32;
									break 'b6;
								} else {
									if ((v76.checked_div(8u32).unwrap_or(0) != a2)) {
										v67 = 0u32;
										break 'b6;
									} else {
										v85 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v91 = (((a1.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v76)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v91 != 0u32)))) {
											v67 = 0u32;
											break 'b6;
										} else {
											v96 = v76.checked_rem(8u32).unwrap_or(0);
											v97 = ib208c9d62ee5ee03(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28);
											v100 = ((v96 | v97.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v67 = v100;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v67;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf0bc64af0e5df2(cx: Cx) {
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
	i3d07e7781f5010ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf40e6ae4f82f17(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, 0u32, v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(splat(v42 as u32), v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, splat(4u32.wrapping_mul(v42) as u32));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v119 = v42.wrapping_add(1u32);
										(v41, v42, v43, v44, v45) = (v89, v119, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c0b778c984c9a95(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v16: i32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v16 = 0i32;
		if ((0u32 < a4)) {
			(v22, v23) = (0u32, splat(v16 as u32));
			'l3: loop {
				v24 = v22.wrapping_mul(776u32);
				v25 = add_r(a2, splat(v24 as u32));
				v26 = add_r(v25, splat(0u32 as u32));
				v28 = add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1])));
				v31 = add64(a3, splat64((((v22 as u64)).wrapping_mul(4u64)) as u64));
				v32 = lda_u32(v31, v0);
				{ let i = words1(v26); stj_u32(v0, and_r(v32, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v35 = add_r(v25, splat(4u32 as u32));
				v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
				v38 = lda_u32(v31, v0);
				v40 = ceq_r(v38, splat(65540u32 as u32));
				v41 = and_r(v0, v40);
				v42 = bic_r(v0, v40);
				v45 = bsl_r(v42, splat((0i64 as i32) as u32), bsl_r(v41, splat(((2147483648u32 as i32)) as u32), v23));
				{ let i = words1(v35); stj_u32(v0, v45, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v47 = any(&v0);
				if v47 {
					v62 = v22.wrapping_add(1u32);
					if v47 {
						if ((v62 < a4)) {
							(v22, v23) = (v62, v45);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v49 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v49); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v53 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v53); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c42053d3bb46965(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v54);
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
				v100 = fla((cx.fp as u64).wrapping_add(19968), 144);
				v101 = fla((cx.fp as u64).wrapping_add(24576), 144);
				i7a997b10105b8928(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v48, v62, v65);
				v103 = fla((cx.fp as u64).wrapping_add(44544), 144);
				cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v97, 144);
				v107 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v48, v109);
				v111 = ibc26b93d00f5ab00(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v100);
				v112 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v113 = i90d696acdc2653ab(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v100, v112, v88);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 1])));
				v118 = fla((cx.fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				{ let i = words1(v115); stj_u32(v97, add_r(v119, v88), |j| ((0u64.wrapping_add((v110 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5cb54ebb77cc1d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c6b85f770261c75(cx: Cx) {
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
	i09e76f17f6d1365e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c7829308e4dc971(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words1(splat(v17 as u32)); let ys = words1(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v35 = (words1(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c88b1fd68e58f0c(cx: Cx) {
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
	i744a907f84bb9f15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8d5584fb62984f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), [(v26.wrapping_add(0u64) as u64); 8], &v2, 176);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(264u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(272u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(280u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(288u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(296u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(300u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(304u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(308u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(312u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(316u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(320u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(324u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(328u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(332u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(336u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(344u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	return ;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c955a49bdf40976(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i7c03b18c9264909f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

