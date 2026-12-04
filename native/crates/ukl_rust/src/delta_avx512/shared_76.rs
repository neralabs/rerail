//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic732ede9c0930547(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v129: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v131: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v241: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v188: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v201: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v296: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v719: R<2>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v725: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<2>;
	let mut v533: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v741: R<1>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<2>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v368: bool;
	let mut v555: bool;
	let mut v534: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v762: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v370: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v764: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v819: R<1>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<2>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v591: R<2>;
	let mut v599: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v776: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v785: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v798: R<2>;
	let mut v806: R<2>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v834: bool;
	let mut v402: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v428: R<2>;
	let mut v605: R<1>;
	let mut v622: R<1>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v812: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v836: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v637: bool;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v508: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v639: R<2>;
	let mut v853: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v691: R<2>;
	let mut v699: R<2>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v462: bool;
	let mut v705: R<1>;
	let mut v891: R<1>;
	let mut v895: R<2>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v855: R<1>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v873: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v908: R<1>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<2>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v504: R<1>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v38 = (l64(a0)[first(&v7)] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v7, v40);
		v42 = (l64(a1)[first(&v7)] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v7, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a3)[first(&v7)] as u64);
		v49 = eq64(a3, splat64(v47 as u64));
		v50 = bic_r(v7, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			'b8: {
				v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v61 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v65 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v69 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v73 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v77 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v81 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v85 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v86 = ceq_r(v57, splat(1u32 as u32));
				v87 = ceq_r(v57, splat(3u32 as u32));
				v89 = orr_r(v86, v87);
				v90 = and_r(v7, v89);
				v91 = any(&v90);
				if v91 {
					v98 = ceq_r(v61, splat(0u32 as u32));
					v99 = and_r(v90, v98);
					v100 = bic_r(v90, v99);
					v101 = any(&v100);
					if v101 {
						v111 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v112 = cat_w(v61, R([vdupq_n_u32(0); 1]));
						v114 = lo::<1, 2>(bsl_w(v100, { let w0 = l64(v111); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v115 = add64(v111, splat64(63u64 as u64));
						v117 = add64(bsl_w(v100, { let w0 = l64(v115); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v120 = lt64(v117, cat_w(v65, R([vdupq_n_u32(0); 1])));
						v121 = bic_r(v100, v120);
						v123 = bsl_r(v121, v65, (lo::<1, 2>(v117)));
						(v126, v127, v128) = (v100, v114, splat64(0u64 as u64));
						'l9: loop {
							'b18: {
								v129 = any(&v126);
								if v129 {
									v136 = clt_r(v127, v123);
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										'b27: {
											v141 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, a0, a3, v127);
											v142 = v141;
											v144 = sub64(v142, v77);
											v145 = v87;
											v146 = and_r(v137, v145);
											v147 = any(&v146);
											if v147 {
												v150 = cat_w(v127, R([vdupq_n_u32(0); 1]));
												v153 = mul64(v150, cat_w((lo::<1, 2>(v81)), R([vdupq_n_u32(0); 1])));
												v154 = cat_w(v127, R([vdupq_n_u32(0); 1]));
												v160 = shl64(mul64(v154, sar64(v81, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
												v165 = sub64(v144, add64(v160, shr64(v153, (16u64 as u32) % 64)));
												v168 = bsl_w(v146, sub64(v165, v85), v144);
												v171 = v168;
												break 'b27;
											} else {
												v171 = v144;
												break 'b27;
											}
										}
										v173 = mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), v112);
										v175 = ge64(v173, add64(v111, splat64(64u64 as u64)));
										v179 = orr_r(v175, ge64(v111, add64(v173, v112)));
										v180 = and_r(v137, v179);
										v181 = bic_r(v137, v180);
										v183 = ge64(v173, v111);
										v184 = bic_r(v181, v183);
										v188 = shlv64(v171, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v173, v111))), R([vdupq_n_u32(0); 1]))), splat(63)));
										v196 = bsl_w(v137, orr_r(v128, bsl_w(v181, bsl_w(v184, shrv64(v171, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v111, v173))), R([vdupq_n_u32(0); 1]))), splat(63))), v188), splat64(0u64 as u64))), v128);
										v197 = bic_r(v137, v99);
										v198 = any(&v197);
										if v198 {
											v201 = bsl_r(v197, add_r(v127, splat(1u32 as u32)), v127);
											(v126, v127, v128) = (v197, v201, v196);
											continue 'l9;
										} else {
											v131 = v196;
											break 'b18;
										}
									} else {
										v131 = v128;
										break 'b18;
									}
								} else {
									v131 = v128;
									break 'b18;
								}
							}
							v132 = bsl_w(v100, v131, splat64(0u64 as u64));
							v133 = orr_r(v99, v100);
							(v104, v105, v106) = (v133, v131, v132);
							break 'b8;
						}
					} else {
						(v104, v105, v106) = (v99, splat64(0u64 as u64), splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v104, v105, v106) = (v15, splat64(0u64 as u64), splat64(v26 as u64));
					break 'b8;
				}
			}
			v107 = bic_r(v7, v104);
			v108 = any(&v107);
			if v108 {
				'b20: {
					v205 = ceq_r(v57, splat(2u32 as u32));
					v206 = and_r(v107, v205);
					v207 = any(&v206);
					if v207 {
						v211 = ceq_r(a4, splat(0u32 as u32));
						v212 = bic_r(v206, v211);
						v213 = bsl_r(v212, v69, v61);
						v215 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v216 = cat_w(v213, R([vdupq_n_u32(0); 1]));
						v218 = lo::<1, 2>(bsl_w(v206, { let w0 = l64(v215); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v219 = add64(v215, splat64(63u64 as u64));
						v221 = add64(bsl_w(v206, { let w0 = l64(v219); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v224 = lt64(v221, cat_w(v73, R([vdupq_n_u32(0); 1])));
						v225 = bic_r(v206, v224);
						v227 = bsl_r(v225, v73, (lo::<1, 2>(v221)));
						(v236, v237, v238) = (v206, v218, v105);
						'l19: loop {
							'b30: {
								v239 = any(&v236);
								if v239 {
									v247 = clt_r(v237, v227);
									v248 = and_r(v236, v247);
									v249 = any(&v248);
									if v249 {
										'b40: {
											v252 = ie8cb066dad225ec4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v248, a0, a3, v237);
											v253 = and_r(v248, v211);
											v254 = bic_r(v248, v211);
											v255 = any(&v253);
											if v255 {
												v258 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v253, a0, a3, v252);
												v259 = v258;
												v261 = sub64(v259, v77);
												v264 = v261;
												break 'b40;
											} else {
												v264 = splat64(v26 as u64);
												break 'b40;
											}
										}
										v266 = bsl_w(v254, cat_w(v252, R([vdupq_n_u32(0); 1])), v264);
										v268 = mul64(cat_w(v237, R([vdupq_n_u32(0); 1])), v216);
										v270 = ge64(v268, add64(v215, splat64(64u64 as u64)));
										v274 = orr_r(v270, ge64(v215, add64(v268, v216)));
										v275 = and_r(v248, v274);
										v276 = bic_r(v248, v275);
										v278 = ge64(v268, v215);
										v279 = bic_r(v276, v278);
										v283 = shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v215))), R([vdupq_n_u32(0); 1]))), splat(63)));
										v291 = bsl_w(v248, orr_r(v238, bsl_w(v276, bsl_w(v279, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v215, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v283), splat64(0u64 as u64))), v238);
										v292 = bic_r(v248, v104);
										v293 = any(&v292);
										if v293 {
											v296 = bsl_r(v292, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237, v238) = (v292, v296, v291);
											continue 'l19;
										} else {
											v241 = v291;
											break 'b30;
										}
									} else {
										v241 = v238;
										break 'b30;
									}
								} else {
									v241 = v238;
									break 'b30;
								}
							}
							v242 = bic_r(v206, v104);
							v243 = bsl_w(v242, v241, v106);
							v244 = orr_r(v104, v242);
							(v230, v231, v232) = (v244, v241, v243);
							break 'b20;
						}
					} else {
						(v230, v231, v232) = (v104, v105, v106);
						break 'b20;
					}
				}
				v233 = bic_r(v107, v230);
				v234 = any(&v233);
				if v234 {
					'b39: {
						v300 = ceq_r(v57, splat(4u32 as u32));
						v301 = and_r(v233, v300);
						v302 = any(&v301);
						if v302 {
							'b42: {
								v306 = lda_u64(add64(a0, splat64(248u64 as u64)), v301);
								v308 = ceq_r(a4, splat(0u32 as u32));
								v309 = and_r(v301, v308);
								v310 = any(&v309);
								if v310 {
									v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									(v329, v330, v331) = (v309, v73, splat(0u32 as u32));
									'l41: loop {
										'b55: {
											v332 = any(&v329);
											if v332 {
												v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
												v339 = and_r(v329, v338);
												v340 = any(&v339);
												if v340 {
													v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
													v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
													v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
													v354 = lda_u64(add64(v306, cat_w(add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v339);
													v356 = ge64(v320, v354);
													v357 = and_r(v339, v356);
													v358 = bic_r(v339, v356);
													v359 = bsl_r(v357, v344, v331);
													v360 = bsl_r(v358, v344, v330);
													v361 = bic_r(v339, v230);
													(v329, v330, v331) = (v361, v360, v359);
													continue 'l41;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
										v334 = bic_r(v309, v230);
										(v364, v365, v366, v367) = (v334, v331, v15, v231);
										'l61: loop {
											'b78: {
												v368 = any(&v364);
												if v368 {
													v375 = clt_r(v365, v73);
													v376 = and_r(v364, v375);
													v377 = any(&v376);
													if v377 {
														'b98: {
															v381 = lda_u32(add64(a3, splat64(24u64 as u64)), v376);
															v383 = lda_u32(add64(a3, splat64(28u64 as u64)), v376);
															v385 = add_r(v381, mul_r(v365, v383));
															v389 = lda_u64(add64(v306, cat_w(add_r(v385, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v376);
															v390 = add64(v320, splat64(64u64 as u64));
															v392 = ge64(v389, v390);
															v393 = and_r(v376, v392);
															v394 = orr_r(v366, v393);
															v395 = bic_r(v376, v394);
															v396 = bic_r(v395, v230);
															v397 = any(&v396);
															if v397 {
																v402 = lda_u64(add64(v306, cat_w(v385, R([vdupq_n_u32(0); 1]))), v396);
																v406 = lda_u64(add64(v306, cat_w(add_r(v385, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
																v407 = v406;
																v408 = v402;
																v409 = sub64(v407, v408);
																v410 = { let w0 = l64(v409); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v412 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v410)));
																v413 = mul_r(v365, splat(128u32 as u32));
																v414 = sub_r(v65, v413);
																v416 = clt_r(splat(128u32 as u32), v414);
																v417 = bic_r(v396, v416);
																v418 = bsl_r(v417, v414, splat(128u32 as u32));
																v420 = ceq_r(v412, splat(0u32 as u32));
																v421 = and_r(v396, v420);
																v422 = bic_r(v396, v394);
																v423 = bic_r(v422, v421);
																v424 = bic_r(v423, v230);
																v425 = any(&v424);
																if v425 {
																	'b110: {
																		v431 = ge64(v389, v320);
																		v432 = bic_r(v424, v431);
																		v433 = any(&v432);
																		if v433 {
																			v436 = sub64(v320, v389);
																			v437 = cat_w(v412, R([vdupq_n_u32(0); 1]));
																			v440 = bsl_r(v432, (lo::<1, 2>(bsl_w(v432, { let w0 = l64(v436); let w1 = l64(v437); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																			v443 = v440;
																			break 'b110;
																		} else {
																			v443 = splat(0u32 as u32);
																			break 'b110;
																		}
																	}
																	v444 = add64(v320, splat64(63u64 as u64));
																	v445 = sub64(v444, v389);
																	v446 = cat_w(v412, R([vdupq_n_u32(0); 1]));
																	v449 = add_r((lo::<1, 2>(bsl_w(v424, { let w0 = l64(v445); let w1 = l64(v446); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																	v451 = clt_r(v418, v449);
																	v452 = bic_r(v424, v451);
																	v453 = bsl_r(v452, v449, v418);
																	v455 = lt64(v444, v389);
																	v456 = and_r(v424, v455);
																	v457 = bsl_r(v456, splat(0u32 as u32), v453);
																	(v459, v460, v461) = (v424, v443, v367);
																	'l116: loop {
																		v462 = any(&v459);
																		if v462 {
																			v465 = clt_r(v460, v457);
																			v466 = and_r(v459, v465);
																			v467 = any(&v466);
																			if v467 {
																				v471 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v466, a0, a3, add_r(v413, v460));
																				v473 = sub64(v471, v408);
																				v476 = add64(v389, mul64(cat_w(v460, R([vdupq_n_u32(0); 1])), v446));
																				v477 = ge64(v476, v390);
																				v481 = orr_r(v477, ge64(v320, add64(v476, v446)));
																				v482 = and_r(v466, v481);
																				v483 = bic_r(v466, v482);
																				v485 = ge64(v476, v320);
																				v486 = bic_r(v483, v485);
																				v490 = shlv64(v473, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v476, v320))), R([vdupq_n_u32(0); 1]))), splat(63)));
																				v498 = bsl_w(v466, orr_r(v461, bsl_w(v483, bsl_w(v486, shrv64(v473, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v476))), R([vdupq_n_u32(0); 1]))), splat(63))), v490), splat64(0u64 as u64))), v461);
																				v499 = bic_r(v466, v230);
																				v500 = any(&v499);
																				if v500 {
																					v504 = bsl_r(v499, add_r(v460, splat(1u32 as u32)), v460);
																					(v459, v460, v461) = (v499, v504, v498);
																					continue 'l116;
																				} else {
																					v428 = v498;
																					break 'b98;
																				}
																			} else {
																				v428 = v461;
																				break 'b98;
																			}
																		} else {
																			v428 = v461;
																			break 'b98;
																		}
																	}
																} else {
																	v428 = v367;
																	break 'b98;
																}
															} else {
																v428 = v367;
																break 'b98;
															}
														}
														if v397 {
															v508 = bsl_r(v396, add_r(v365, splat(1u32 as u32)), v365);
															(v364, v365, v366, v367) = (v396, v508, v394, v428);
															continue 'l61;
														} else {
															v370 = v428;
															break 'b78;
														}
													} else {
														v370 = v367;
														break 'b78;
													}
												} else {
													v370 = v367;
													break 'b78;
												}
											}
											v371 = bsl_w(v334, v370, v232);
											v372 = orr_r(v230, v334);
											(v323, v324, v325) = (v372, v370, v371);
											break 'b42;
										}
									}
								} else {
									(v323, v324, v325) = (v230, v231, v232);
									break 'b42;
								}
							}
							v326 = bic_r(v301, v323);
							v327 = any(&v326);
							if v327 {
								'b63: {
									v512 = cgt_r(v61, splat(0u32 as u32));
									v513 = and_r(v326, v512);
									v514 = any(&v513);
									if v514 {
										v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v519 = cat_w(v61, R([vdupq_n_u32(0); 1]));
										v521 = lo::<1, 2>(bsl_w(v513, { let w0 = l64(v518); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v522 = add64(v518, splat64(63u64 as u64));
										v524 = add64(bsl_w(v513, { let w0 = l64(v522); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v527 = lt64(v524, cat_w(v73, R([vdupq_n_u32(0); 1])));
										v528 = bic_r(v513, v527);
										v530 = bsl_r(v528, v73, (lo::<1, 2>(v524)));
										(v552, v553, v554) = (v513, v521, v324);
										'l62: loop {
											v555 = any(&v552);
											if v555 {
												v558 = clt_r(v553, v530);
												v559 = and_r(v552, v558);
												v560 = any(&v559);
												if v560 {
													v564 = mul64(cat_w(v553, R([vdupq_n_u32(0); 1])), v519);
													v566 = lda_u32(add64(a3, splat64(24u64 as u64)), v559);
													v568 = lda_u32(add64(a3, splat64(28u64 as u64)), v559);
													v573 = lda_u64(add64(v306, cat_w(add_r(v566, mul_r(v553, v568)), R([vdupq_n_u32(0); 1]))), v559);
													v574 = v573;
													v576 = sub64(v574, v77);
													v578 = ge64(v564, add64(v518, splat64(64u64 as u64)));
													v582 = orr_r(v578, ge64(v518, add64(v564, v519)));
													v583 = and_r(v559, v582);
													v584 = bic_r(v559, v583);
													v586 = ge64(v564, v518);
													v587 = bic_r(v584, v586);
													v591 = shlv64(v576, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v564, v518))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v599 = bsl_w(v559, orr_r(v554, bsl_w(v584, bsl_w(v587, shrv64(v576, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v518, v564))), R([vdupq_n_u32(0); 1]))), splat(63))), v591), splat64(0u64 as u64))), v554);
													v600 = bic_r(v559, v323);
													v601 = any(&v600);
													if v601 {
														v605 = bsl_r(v600, add_r(v553, splat(1u32 as u32)), v553);
														(v552, v553, v554) = (v600, v605, v599);
														continue 'l62;
													} else {
														v533 = v599;
														break 'b63;
													}
												} else {
													v533 = v554;
													break 'b63;
												}
											} else {
												v533 = v554;
												break 'b63;
											}
										}
									} else {
										v533 = v324;
										break 'b63;
									}
								}
								v534 = cat_w(v73, R([vdupq_n_u32(0); 1]));
								v540 = mul64(add64(shr64(add64(mul64(v534, cat_w(v61, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v542 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v543 = add64(v542, splat64(64u64 as u64));
								v545 = ge64(v540, v543);
								v546 = and_r(v326, v545);
								v547 = bsl_w(v546, v533, v325);
								v548 = orr_r(v323, v546);
								v549 = bic_r(v326, v548);
								v550 = any(&v549);
								if v550 {
									'b91: {
										v609 = lt64(v540, v542);
										v610 = and_r(v549, v609);
										v611 = bic_r(v549, v609);
										v612 = any(&v610);
										if v612 {
											v615 = sub64(v542, v540);
											v616 = cat_w(v69, R([vdupq_n_u32(0); 1]));
											v618 = lo::<1, 2>(bsl_w(v610, { let w0 = l64(v615); let w1 = l64(v616); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
											v621 = v618;
											break 'b91;
										} else {
											v621 = splat(v28 as u32);
											break 'b91;
										}
									}
									v622 = bsl_r(v611, splat(0u32 as u32), v621);
									v624 = sub64(add64(v542, splat64(63u64 as u64)), v540);
									v625 = cat_w(v69, R([vdupq_n_u32(0); 1]));
									v628 = add_r((lo::<1, 2>(bsl_w(v549, { let w0 = l64(v624); let w1 = l64(v625); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
									v630 = clt_r(v73, v628);
									v631 = bic_r(v549, v630);
									v632 = bsl_r(v631, v628, v73);
									(v634, v635, v636) = (v549, v622, v533);
									'l99: loop {
										'b113: {
											v637 = any(&v634);
											if v637 {
												v644 = clt_r(v635, v632);
												v645 = and_r(v634, v644);
												v646 = any(&v645);
												if v646 {
													v650 = lda_u32(add64(a3, splat64(24u64 as u64)), v645);
													v652 = lda_u32(add64(a3, splat64(28u64 as u64)), v645);
													v654 = add_r(v650, mul_r(v635, v652));
													v658 = lda_u64(add64(v306, cat_w(add_r(v654, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v645);
													v659 = v658;
													v662 = lda_u64(add64(v306, cat_w(v654, R([vdupq_n_u32(0); 1]))), v645);
													v664 = sub64(v659, v662);
													v665 = { let w0 = l64(v664); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v667 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v665)));
													v671 = lda_u64(add64(v306, cat_w(add_r(v654, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v645);
													v672 = shl64(v671, (7u64 as u32) % 64);
													v674 = orr_r(v672, cat_w(v667, R([vdupq_n_u32(0); 1])));
													v677 = add64(v540, mul64(cat_w(v635, R([vdupq_n_u32(0); 1])), v625));
													v678 = ge64(v677, v543);
													v682 = orr_r(v678, ge64(v542, add64(v677, v625)));
													v683 = and_r(v645, v682);
													v684 = bic_r(v645, v683);
													v686 = ge64(v677, v542);
													v687 = bic_r(v684, v686);
													v691 = shlv64(v674, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v677, v542))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v699 = bsl_w(v645, orr_r(v636, bsl_w(v684, bsl_w(v687, shrv64(v674, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v542, v677))), R([vdupq_n_u32(0); 1]))), splat(63))), v691), splat64(0u64 as u64))), v636);
													v700 = bic_r(v645, v548);
													v701 = any(&v700);
													if v701 {
														v705 = bsl_r(v700, add_r(v635, splat(1u32 as u32)), v635);
														(v634, v635, v636) = (v700, v705, v699);
														continue 'l99;
													} else {
														v639 = v699;
														break 'b113;
													}
												} else {
													v639 = v636;
													break 'b113;
												}
											} else {
												v639 = v636;
												break 'b113;
											}
										}
										v640 = bsl_w(v549, v639, v547);
										v641 = orr_r(v548, v549);
										(v313, v314, v315) = (v641, v639, v640);
										break 'b39;
									}
								} else {
									(v313, v314, v315) = (v548, v533, v547);
									break 'b39;
								}
							} else {
								(v313, v314, v315) = (v323, v324, v325);
								break 'b39;
							}
						} else {
							(v313, v314, v315) = (v230, v231, v232);
							break 'b39;
						}
					}
					v316 = bic_r(v233, v313);
					v317 = any(&v316);
					if v317 {
						'b60: {
							v709 = ceq_r(v57, splat(5u32 as u32));
							v710 = and_r(v316, v709);
							v711 = any(&v710);
							if v711 {
								'b65: {
									v715 = lda_u64(add64(a0, splat64(248u64 as u64)), v710);
									v717 = lda_u32(add64(a0, splat64(304u64 as u64)), v710);
									v719 = add64(v715, cat_w(v717, R([vdupq_n_u32(0); 1])));
									v720 = mul_r(splat(8u32 as u32), a5);
									v722 = lda_u32(add64(a0, splat64(312u64 as u64)), v710);
									v725 = add64(v719, cat_w(mul_r(v720, v722), R([vdupq_n_u32(0); 1])));
									v727 = ceq_r(a4, splat(1u32 as u32));
									v728 = and_r(v710, v727);
									v729 = any(&v728);
									if v729 {
										v738 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v739 = cat_w(v61, R([vdupq_n_u32(0); 1]));
										v741 = lo::<1, 2>(bsl_w(v728, { let w0 = l64(v738); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v742 = add64(v738, splat64(63u64 as u64));
										v744 = add64(bsl_w(v728, { let w0 = l64(v742); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v747 = lt64(v744, cat_w(v73, R([vdupq_n_u32(0); 1])));
										v748 = bic_r(v728, v747);
										v750 = bsl_r(v748, v73, (lo::<1, 2>(v744)));
										(v759, v760, v761) = (v728, v741, v314);
										'l64: loop {
											'b85: {
												v762 = any(&v759);
												if v762 {
													v770 = clt_r(v760, v750);
													v771 = and_r(v759, v770);
													v772 = any(&v771);
													if v772 {
														v776 = mul64(cat_w(v760, R([vdupq_n_u32(0); 1])), v739);
														v780 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v760), R([vdupq_n_u32(0); 1]))), v771);
														v781 = v780;
														v783 = sub64(v781, v77);
														v785 = ge64(v776, add64(v738, splat64(64u64 as u64)));
														v789 = orr_r(v785, ge64(v738, add64(v776, v739)));
														v790 = and_r(v771, v789);
														v791 = bic_r(v771, v790);
														v793 = ge64(v776, v738);
														v794 = bic_r(v791, v793);
														v798 = shlv64(v783, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v776, v738))), R([vdupq_n_u32(0); 1]))), splat(63)));
														v806 = bsl_w(v771, orr_r(v761, bsl_w(v791, bsl_w(v794, shrv64(v783, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v738, v776))), R([vdupq_n_u32(0); 1]))), splat(63))), v798), splat64(0u64 as u64))), v761);
														v807 = bic_r(v771, v313);
														v808 = any(&v807);
														if v808 {
															v812 = bsl_r(v807, add_r(v760, splat(1u32 as u32)), v760);
															(v759, v760, v761) = (v807, v812, v806);
															continue 'l64;
														} else {
															v764 = v806;
															break 'b85;
														}
													} else {
														v764 = v761;
														break 'b85;
													}
												} else {
													v764 = v761;
													break 'b85;
												}
											}
											v765 = bic_r(v728, v313);
											v766 = bsl_w(v765, v764, v315);
											v767 = orr_r(v313, v765);
											(v753, v754, v755) = (v767, v764, v766);
											break 'b65;
										}
									} else {
										(v753, v754, v755) = (v313, v314, v315);
										break 'b65;
									}
								}
								v756 = bic_r(v710, v753);
								v757 = any(&v756);
								if v757 {
									v816 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v817 = cat_w(v69, R([vdupq_n_u32(0); 1]));
									v819 = lo::<1, 2>(bsl_w(v756, { let w0 = l64(v816); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v820 = add64(v816, splat64(63u64 as u64));
									v822 = add64(bsl_w(v756, { let w0 = l64(v820); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v825 = lt64(v822, cat_w(v65, R([vdupq_n_u32(0); 1])));
									v826 = bic_r(v756, v825);
									v828 = bsl_r(v826, v65, (lo::<1, 2>(v822)));
									(v831, v832, v833) = (v756, v819, v754);
									'l86: loop {
										'b102: {
											v834 = any(&v831);
											if v834 {
												v841 = clt_r(v832, v828);
												v842 = and_r(v831, v841);
												v843 = any(&v842);
												if v843 {
													v846 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v842, a0, a3, v832);
													v847 = v846;
													(v850, v851, v852) = (v842, splat(0u32 as u32), v73);
													'l109: loop {
														'b121: {
															v853 = any(&v850);
															if v853 {
																v885 = clt_r(v851, v852);
																v886 = and_r(v850, v885);
																v887 = any(&v886);
																if v887 {
																	v891 = R(core::array::from_fn(|r| vshlq_u32(add_r(v851, v852).0[r], vdupq_n_s32(-1))));
																	v895 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v891), R([vdupq_n_u32(0); 1]))), v886);
																	v898 = lt64s(v895, v847);
																	v899 = and_r(v886, v898);
																	v900 = bic_r(v886, v898);
																	v902 = bsl_r(v899, add_r(v891, splat(1u32 as u32)), v851);
																	v903 = bsl_r(v900, v891, v852);
																	v904 = bic_r(v886, v753);
																	(v850, v851, v852) = (v904, v902, v903);
																	continue 'l109;
																} else {
																	break 'b121;
																}
															} else {
																break 'b121;
															}
														}
														v855 = bic_r(v842, v753);
														v857 = mul64(cat_w(v832, R([vdupq_n_u32(0); 1])), v817);
														v858 = cat_w(v851, R([vdupq_n_u32(0); 1]));
														v860 = ge64(v857, add64(v816, splat64(64u64 as u64)));
														v864 = orr_r(v860, ge64(v816, add64(v857, v817)));
														v865 = and_r(v855, v864);
														v866 = bic_r(v855, v865);
														v868 = ge64(v857, v816);
														v869 = bic_r(v866, v868);
														v873 = shlv64(v858, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v816))), R([vdupq_n_u32(0); 1]))), splat(63)));
														v881 = bsl_w(v855, orr_r(v833, bsl_w(v866, bsl_w(v869, shrv64(v858, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v816, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v873), splat64(0u64 as u64))), v833);
														v882 = any(&v855);
														if v882 {
															v908 = bsl_r(v855, add_r(v832, splat(1u32 as u32)), v832);
															(v831, v832, v833) = (v855, v908, v881);
															continue 'l86;
														} else {
															v836 = v881;
															break 'b102;
														}
													}
												} else {
													v836 = v833;
													break 'b102;
												}
											} else {
												v836 = v833;
												break 'b102;
											}
										}
										v837 = bsl_w(v756, v836, v755);
										v838 = orr_r(v753, v756);
										(v732, v733) = (v838, v837);
										break 'b60;
									}
								} else {
									(v732, v733) = (v753, v755);
									break 'b60;
								}
							} else {
								(v732, v733) = (v313, v315);
								break 'b60;
							}
						}
						v734 = bic_r(v316, v732);
						v735 = bsl_w(v734, splat64(0u64 as u64), v733);
						v95 = v735;
						break 'b5;
					} else {
						v95 = v315;
						break 'b5;
					}
				} else {
					v95 = v232;
					break 'b5;
				}
			} else {
				v95 = v106;
				break 'b5;
			}
		} else {
			v93 = i01743ae670a480c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, v47, a4, a5, a6);
			v95 = v93;
			break 'b5;
		}
	}
	return v95;
}

/// `state_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic73e7231f9ccefe6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v59: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	(((a3 as u64)) as *mut u64).write_unaligned(0u64);
	v11 = a3.wrapping_add(8u64);
	(((v11 as u64)) as *mut u64).write_unaligned(0u64);
	v13 = a3.wrapping_add(16u64);
	(((v13 as u64)) as *mut u64).write_unaligned(0u64);
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b10: {
					v27 = fla(cx.fp as u64 + 6656, 80);
					v28 = fla(cx.fp as u64 + 9216, 80);
					ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
					v30 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v23, 80);
					cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v23, 80);
					v33 = fla(cx.fp as u64 + 6720, 80);
					v34 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
					v37 = and_r(v23, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i5dd149cc535bdd11(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v37, v27, a2, splat64(a3 as u64));
							v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								(((a3 as u64)) as *mut u64).write_unaligned(0u64);
								(((v11 as u64)) as *mut u64).write_unaligned(0u64);
								(((v13 as u64)) as *mut u64).write_unaligned(0u64);
								break 'b11;
							} else {
								break 'b11;
							}
						}
						v59 = orr_r(v18, v37);
						v48 = v59;
						break 'b10;
					} else {
						v48 = v18;
						break 'b10;
					}
				}
				v49 = bic_r(v23, v48);
				v50 = fla(cx.fp as u64 + 6708, 80);
				v51 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
				v52 = bsl_r(v49, v51, v17);
				(v16, v17, v18) = (v49, v52, v48);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic747e601b0dc39b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v244: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v219: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v114: R<1>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = i0f76094bf4c6f964(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla(cx.fp as u64 + 11264, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v38 = fla(cx.fp as u64 + 11520, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v40 = fla(cx.fp as u64 + 11776, 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = ie2879c0afcf2f1a4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 1])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = i0868d081aac5f484(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(16 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(v110, v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla(cx.fp as u64 + 12544, 8);
															{ let i = words1(iota(0)); stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v131 = (words1(v110)[first(&v125)] as u32);
															v132 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v125, splat64(a0 as u64), splat64(a1 as u64), a2, v131, v129);
															v133 = ceq_r(v132, splat(1u32 as u32));
															v134 = v133;
															v135 = and_r(v125, v134);
															v136 = any(&v135);
															if v136 {
																v139 = ld64n((cx.fp as u64 + 12544) as u64);
																v140 = i61bfca35e7a717c0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v135, a0, a1, v139, a3);
																v142 = bsl_r(v135, ceq_r(v140, R([vdupq_n_u32(0); 1])), v133);
																v145 = v142;
																break 'b45;
															} else {
																v145 = v133;
																break 'b45;
															}
														}
														'b52: {
															v146 = v145;
															v147 = and_r(v125, v146);
															v148 = any(&v147);
															if v148 {
																v150 = ld64n((cx.fp as u64 + 12544) as u64);
																v151 = i48987d83a64b9e6f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v147, a0, a1, v32, v150);
																v153 = bsl_r(v147, ceq_r(v151, R([vdupq_n_u32(0); 1])), v145);
																v156 = v153;
																break 'b52;
															} else {
																v156 = v145;
																break 'b52;
															}
														}
														v157 = v156;
														v158 = and_r(v125, v157);
														v159 = bsl_r(v158, splat(1u32 as u32), v111);
														v160 = bic_r(v125, v21);
														v161 = any(&v160);
														if v161 {
															v164 = bsl_r(v160, add_r(v110, splat(1u32 as u32)), v110);
															(v109, v110, v111) = (v160, v164, v159);
															continue 'l29;
														} else {
															v114 = v159;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v167 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
												v169 = cne_r(v167, splat(4294967295u32 as u32));
												v170 = and_r(v120, v169);
												v171 = bic_r(v120, v169);
												v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
												v173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
												v174 = bsl_r(v171, v173, v172);
												v176 = ceq_r(v174, splat(4294967295u32 as u32));
												v177 = and_r(v120, v176);
												v178 = orr_r(v118, v177);
												v179 = bic_r(v120, v178);
												v180 = bic_r(v179, v21);
												v181 = any(&v180);
												if v181 {
													v184 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v180, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v186 = ceq_r(v184, splat(0u32 as u32));
													v187 = and_r(v180, v186);
													v188 = orr_r(v178, v187);
													v189 = bic_r(v180, v188);
													v190 = bic_r(v189, v21);
													v191 = any(&v190);
													if v191 {
														v194 = fla(cx.fp as u64 + 12800, 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v196 = fla(cx.fp as u64 + 13056, 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v198 = fla(cx.fp as u64 + 13312, 8);
														{ let i = words1(iota(0)); stj_u64(v190, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v200 = i33fc36949d75442f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, a1, v32);
														v201 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, v200, v184, v194);
														v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
														v203 = id87c3e4dc6f87ae5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), v174, v201, v202, v198);
														v204 = i99f8a8699d73d14e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, v174, 0u64, 0u32);
														v205 = ia419b438d294804d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v174, v184, v204, v196);
														v207 = lt64(v205, v33);
														v208 = and_r(v190, v207);
														v209 = bsl_w(v208, v205, v33);
														v210 = add64(v34, v203);
														v212 = lt64(v210, v34);
														v213 = bic_r(v190, v212);
														v215 = bsl_w(v190, bsl_w(v213, v210, splat64(18446744073709551615u64 as u64)), v34);
														v216 = bsl_r(v190, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v209, v215, v216);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v219 = v32.wrapping_add(1u32);
								if v23 {
									if ((v219 < v17)) {
										(v32, v33, v34, v35) = (v219, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v228 = cne_r(v52, splat(0u32 as u32));
					v229 = and_r(v22, v228);
					v230 = bic_r(v22, v228);
					v231 = any(&v229);
					if v231 {
						v234 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v54, 65536u64);
						v235 = add64(v53, v234);
						v237 = lt64(v235, v53);
						v238 = bic_r(v229, v237);
						v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
						v242 = v239;
						break 'b17;
					} else {
						v242 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v244 = bsl_w(v22, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
				v30 = v244;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75b357c9a7b31de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b81dbbc27c1684(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v62: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 0, 104);
			cpy(at((cx.fp as u64 + 0), iota(0), 104), l64(a0), &v0, 104);
			(v23, v24, v25, v26) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v23);
					if v27 {
						v35 = fla(cx.fp as u64 + 96, 104);
						v36 = ld_u32(((cx.fp as u64 + 96)) as *const u8, iota(0), 104);
						v38 = clt_r(v24, v36);
						v39 = and_r(v23, v38);
						v40 = any(&v39);
						if v40 {
							v43 = add64(v16, splat64(80u64 as u64));
							v46 = add64(v43, mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v47 = lda_u32(v46, v39);
							v48 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a1, v47);
							v49 = lda_u32(v46, v39);
							v50 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a2, v49);
							v52 = ne64(v48, v50);
							v53 = and_r(v39, v52);
							v55 = bsl_r(v53, lt64s(v48, v50), v25);
							v56 = orr_r(v26, v53);
							v57 = bic_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v29, v30) = (v56, v55);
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
				v31 = bic_r(v0, v29);
				v33 = bsl_r(v31, clt_r(a1, a2), v30);
				v21 = v33;
				break 'b4;
			}
		} else {
			v19 = ifed21d13497d805c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b95621d69f7e22(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 16]; let b = bits(&v3); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 16]; let b = bits(&v22); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7bdcc9b2de7ea79(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v34: R<1>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v72: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v77: bool;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v79: R<1>;
	let mut v121: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v117: R<1>;
	let mut v167: R<1>;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v174: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v213: R<2>;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v229: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v224: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: R<2>;
	let mut v260: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v279: R<1>;
	v4 = k;
	v19 = fla(cx.fp as u64 + 6912, 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(v30, v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
							v66 = add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v67 = (words1(v30)[first(&v57)] as u32);
							v68 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v67, v66);
							v69 = ceq_r(v68, v24);
							(v74, v75, v76) = (v57, splat(0u32 as u32), v69);
							'l11: loop {
								'b24: {
									v77 = any(&v74);
									if v77 {
										v99 = and_r(clt_r(v75, v68), v76);
										v100 = and_r(v74, v99);
										v101 = any(&v100);
										if v101 {
											v104 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
											v107 = add64(v62, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v111 = lda_u32(add64(v107, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v100);
											v113 = bsl_r(v100, ceq_r(v111, v75), v76);
											if v101 {
												v117 = bsl_r(v100, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v100, v117, v113);
												continue 'l11;
											} else {
												v79 = v113;
												break 'b24;
											}
										} else {
											v79 = v76;
											break 'b24;
										}
									} else {
										v79 = v76;
										break 'b24;
									}
								}
								v81 = bsl_r(v57, orr_r(v31, v79), v31);
								v82 = add64(v19, splat64(36u64 as u64));
								v83 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v82, mul64(cat_w(v83, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v88 = add64(v19, splat64(16u64 as u64));
								v89 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v57, add_r(v89, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v88, mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, v68);
								v72 = v81;
								break 'b12;
							}
						} else {
							v72 = v31;
							break 'b12;
						}
					}
					if v45 {
						v121 = bsl_r(v44, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v44, v121, v72);
						continue 'l1;
					} else {
						v34 = v72;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v130, v131) = (v39, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(v131, v24);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v19, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v159, mul64(cat_w(v131, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v151, v131);
								if v152 {
									v167 = bsl_r(v151, add_r(v131, splat(1u32 as u32)), v131);
									(v130, v131) = (v151, v167);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v19, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v140 = add64(v19, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v39, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla(cx.fp as u64 + 6916, 216);
		v127 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v170, v171) = (v4, splat(0u32 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v170);
				if v172 {
					v178 = clt_r(v171, v27);
					v179 = and_r(v170, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v21, v179);
							v188 = lda_u32(add64(v183, cat_w(add_r(splat(64u32 as u32), mul_r(v171, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v179);
							v191 = ceq_r(and_r(v188, splat(1u32 as u32)), splat(0u32 as u32));
							v192 = and_r(v179, v191);
							v193 = bic_r(v179, v192);
							v194 = any(&v193);
							if v194 {
								v197 = add64(v19, splat64(36u64 as u64));
								v198 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v197, mul64(cat_w(v198, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v193, v188);
								v203 = add64(v19, splat64(16u64 as u64));
								v204 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v207 = add64(v203, mul64(cat_w(v204, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v208 = lda_u64(v21, v193);
								v209 = add64(v19, splat64(56u64 as u64));
								v210 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v213 = add64(v209, mul64(cat_w(v210, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v214 = (words1(v171)[first(&v193)] as u32);
								v215 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v193, v208, v214, v213);
								sta_u32(v207, v193, v215);
								v217 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v193, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v224 = bsl_r(v179, add_r(v171, splat(1u32 as u32)), v171);
							(v170, v171) = (v179, v224);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla(cx.fp as u64 + 6924, 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v227, v228) = (v4, splat(0u32 as u32));
			'l39: loop {
				'b47: {
					v229 = any(&v227);
					if v229 {
						v246 = clt_r(v228, v27);
						v247 = and_r(v227, v246);
						v248 = any(&v247);
						if v248 {
							'b50: {
								v251 = lda_u64(v21, v247);
								v253 = lda_u32(add64(v251, splat64(12u64 as u64)), v247);
								v254 = cne_r(v253, splat(0u32 as u32));
								v255 = v254;
								v256 = and_r(v247, v255);
								v257 = any(&v256);
								if v257 {
									v260 = lda_u64(v21, v256);
									v265 = lda_u32(add64(v260, cat_w(add_r(splat(64u32 as u32), mul_r(v228, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v256);
									v267 = bsl_r(v256, ceq_r(v265, splat(32u32 as u32)), v254);
									v270 = v267;
									break 'b50;
								} else {
									v270 = v254;
									break 'b50;
								}
							}
							v271 = v270;
							v272 = bic_r(v247, v271);
							v273 = bsl_r(v272, splat(0u32 as u32), splat(1u32 as u32));
							v274 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v247, add_r(v274, v273), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v248 {
								v279 = bsl_r(v247, add_r(v228, splat(1u32 as u32)), v228);
								(v227, v228) = (v247, v279);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v231 = fla(cx.fp as u64 + 6920, 216);
				v232 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
				v233 = lda_u64(v21, v4);
				v235 = lda_u32(add64(v233, splat64(12u64 as u64)), v4);
				v237 = ceq_r(v235, splat(3u32 as u32));
				v238 = bic_r(v4, v237);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v232, bsl_r(v238, splat(0u32 as u32), v24)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v242 = fla(cx.fp as u64 + 15872, 216);
				cpy(at((cx.fp as u64 + 15872), iota(0), 216), at((cx.fp as u64 + 6912), iota(0), 216), &v4, 216);
				return ;
			}
		}
	}
}

/// `k0_args`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c0571ab59d3fd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: i64;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = (l64(a0)[first(&v0)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i96434056b4bffcba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v16 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i711c1763320ddfbd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, splat64(v74 as u64), v77, cat_w(v44, R([vdupq_n_u32(0); 1])));
									v80 = i3202beadb5d11007(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i999adc0d659891b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7df2a8a77e5ef95(cx: Cx) {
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
	icf69f1f40da136e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7e020873863d398(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: u64;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v256: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v258: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v296: R<2>;
	let mut v298: u64;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v530: bool;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v512: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v418: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v409: R<1>;
	let mut v426: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: u64;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v508: R<1>;
	let mut v492: u32;
	let mut v476: R<2>;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v486: u32;
	let mut v490: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v498: u32;
	let mut v501: u32;
	'b3: {
		v13 = k;
		v43 = fla(cx.fp as u64 + 512, 80);
		v44 = fla(cx.fp as u64 + 3072, 80);
		ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla(cx.fp as u64 + 17408, 80);
		cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
		v53 = a0.wrapping_add(316u64);
		v54 = fla(cx.fp as u64 + 564, 80);
		v55 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla(cx.fp as u64 + 556, 80);
		v59 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla(cx.fp as u64 + 560, 80);
		v63 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla(cx.fp as u64 + 576, 80);
			v90 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v151 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = iec8156cf207d8c58(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v176 = bsl_r(v101, ceq_r(v174, R([vdupq_n_u32(0); 1])), splat(if v171 { u32::MAX } else { 0 }));
					v179 = v176;
					break 'b20;
				} else {
					v179 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v180 = v179;
				v181 = and_r(v101, v180);
				v182 = any(&v181);
				if v182 {
					v184 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v184);
					v186 = orr_r(v100, v181);
					v189 = v186;
					break 'b25;
				} else {
					v189 = v100;
					break 'b25;
				}
			}
			v190 = bic_r(v101, v189);
			v191 = any(&v190);
			if v191 {
				v193 = ie61ab93cb6b5aa1e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v190, splat64(a0 as u64), v43);
				v194 = v193;
				v195 = and_r(v190, v194);
				v196 = orr_r(v189, v195);
				v197 = bic_r(v190, v196);
				v198 = any(&v197);
				if v198 {
					v201 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v201 == 0u32)) {
						return ;
					} else {
						if v198 {
							(v209, v210) = (v197, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v211 = any(&v209);
									if v211 {
										'b40: {
											v213 = (((v72 as u64)) as *const u32).read_unaligned();
											v214 = clt_r(v210, splat(v213 as u32));
											v215 = v214;
											v216 = and_r(v209, v215);
											v217 = fla(cx.fp as u64 + 568, 80);
											v218 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v220 = and_r(v214, clt_r(v210, v218));
											v221 = v220;
											v222 = and_r(v209, v221);
											v223 = any(&v222);
											if v223 {
												v226 = fla(cx.fp as u64 + 536, 80);
												v227 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v230 = lda_u8(add64(v227, cat_w(v210, R([vdupq_n_u32(0); 1]))), v222);
												v231 = v230;
												v233 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v240 = bsl_r(v222, ceq_r(v231, and_r((lo::<1, 2>(shrv64(splat64(v233 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v210), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v220);
												v243 = v240;
												break 'b40;
											} else {
												v243 = v220;
												break 'b40;
											}
										}
										v244 = v243;
										v245 = and_r(v209, v244);
										v246 = any(&v245);
										if v246 {
											v249 = bsl_r(v245, add_r(v210, splat(1u32 as u32)), v210);
											v250 = bic_r(v245, v196);
											(v209, v210) = (v250, v249);
											continue 'l34;
										} else {
											(v253, v254, v255) = (v197, splat(0u32 as u32), v196);
											break 'b39;
										}
									} else {
										(v253, v254, v255) = (v197, splat(0u32 as u32), v196);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v256 = any(&v253);
										if v256 {
											v262 = clt_r(v254, splat(2u32 as u32));
											v263 = v262;
											v264 = and_r(v253, v263);
											v265 = (((base_on(&v264, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v268 = and_r(v262, clt_r(v210, splat(v265 as u32)));
											v269 = and_r(v253, v268);
											v270 = any(&v269);
											if v270 {
												'b54: {
													v273 = ceq_r(v254, splat(1u32 as u32));
													v274 = v273;
													v275 = and_r(v269, v274);
													v276 = (((base_on(&v275, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v278 = and_r(v273, splat(if ((v276 == 1u32)) { u32::MAX } else { 0 }));
													v279 = v278;
													v280 = and_r(v269, v279);
													v281 = fla(cx.fp as u64 + 544, 80);
													v282 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v284 = and_r(v278, ne64(v282, splat64(0u64 as u64)));
													v285 = v284;
													v286 = and_r(v269, v285);
													v287 = fla(cx.fp as u64 + 552, 80);
													v288 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v291 = and_r(v284, cne_r(v288, splat(2u32 as u32)));
													v292 = and_r(v269, v291);
													v293 = any(&v292);
													if v293 {
														v296 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v298 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v302 = ia90afb1970d08ac2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v292, v296, splat(((((v298.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v304 = ne64(v302, splat64(0u64 as u64));
														v305 = and_r(v292, v304);
														v306 = any(&v305);
														if v306 {
															'b62: {
																v313 = fla(cx.fp as u64 + 6400, 8);
																v314 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, splat64(a0 as u64), 0u32);
																v315 = fla(cx.fp as u64 + 6656, 8);
																v316 = (l64(v302)[first(&v305)] as u64);
																v318 = eq64(v302, splat64(v316 as u64));
																v319 = bic_r(v305, v318);
																v320 = any(&v319);
																if v320 {
																	i4920286b7489c03d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, v302, v314);
																	v324 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v305, 8);
																	break 'b62;
																} else {
																	i13dea87c4066182e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v305, v316, v314);
																	v328 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v305, 8);
																	break 'b62;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v305, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v333 = a0.wrapping_add(340u64);
															v335 = add64(v302, splat64(136u64 as u64));
															v336 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v338 = sub64(v335, v336);
															(((v333 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v305)] as u32));
															v342 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v305)] as u32));
															v344 = fla(cx.fp as u64 + 6404, 8);
															v345 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v305)] as u32));
															v347 = orr_r(v255, v305);
															v309 = v347;
															break 'b54;
														} else {
															v309 = v255;
															break 'b54;
														}
													} else {
														v309 = v255;
														break 'b54;
													}
												}
												'b64: {
													v310 = bic_r(v269, v309);
													v311 = any(&v310);
													if v311 {
														v349 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v310, 80);
														v351 = fla(cx.fp as u64 + 8768, 80);
														v352 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v310, v353);
														v355 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v310, splat(0u32 as u32), v309);
														'l63: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(v366, v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	v376 = (words1(v366)[first(&v372)] as u32);
																	v377 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v43, v376);
																	v379 = lda_u32(add64(v377, splat64(0u64 as u64)), v372);
																	v381 = lda_u32(add64(v377, splat64(4u64 as u64)), v372);
																	v383 = ceq_r(v254, splat(0u32 as u32));
																	v384 = and_r(v372, v383);
																	v385 = bic_r(v372, v383);
																	v386 = ceq_r(v381, splat(2u32 as u32));
																	v387 = v386;
																	v388 = and_r(v384, v387);
																	v389 = (((base_on(&v388, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v392 = and_r(and_r(v386, cge_r(v379, splat(v389 as u32))), splat(1));
																	v393 = ceq_r(v381, splat(0u32 as u32));
																	v394 = v393;
																	v395 = and_r(v385, v394);
																	v396 = (((base_on(&v395, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v401 = cne_r(bsl_r(v385, and_r(and_r(v393, ceq_r(v379, splat(v396 as u32))), splat(1)), v392), R([vdupq_n_u32(0); 1]));
																	(v404, v405, v406) = (v372, splat(0u32 as u32), v401);
																	'l76: loop {
																		'b81: {
																			v407 = any(&v404);
																			if v407 {
																				v418 = (((v72 as u64)) as *const u32).read_unaligned();
																				v421 = and_r(clt_r(v405, splat(v418 as u32)), v406);
																				v422 = and_r(v404, v421);
																				v423 = any(&v422);
																				if v423 {
																					v426 = add64(v377, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, cat_w(mul_r(splat(2u32 as u32), v405), R([vdupq_n_u32(0); 1]))), v422);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v422, ceq_r(v431, and_r((lo::<1, 2>(shrv64(splat64(v433 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v405), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v406);
																					v441 = bic_r(v422, v367);
																					v442 = any(&v441);
																					if v442 {
																						v446 = bsl_r(v441, add_r(v405, splat(1u32 as u32)), v405);
																						(v404, v405, v406) = (v441, v446, v440);
																						continue 'l76;
																					} else {
																						v409 = v440;
																						break 'b81;
																					}
																				} else {
																					v409 = v406;
																					break 'b81;
																				}
																			} else {
																				v409 = v406;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v410 = bic_r(v372, v367);
																			v412 = ceq_r(v409, R([vdupq_n_u32(0); 1]));
																			v413 = and_r(v410, v412);
																			v414 = bic_r(v410, v413);
																			v415 = bic_r(v414, v367);
																			v416 = any(&v415);
																			if v416 {
																				'b89: {
																					v449 = and_r(v415, v383);
																					v450 = any(&v449);
																					if v450 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i11fa6c5054427aaa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v449, splat64(a0 as u64), v377);
																						v459 = orr_r(v367, v449);
																						v462 = v459;
																						break 'b89;
																					} else {
																						v462 = v367;
																						break 'b89;
																					}
																				}
																				v463 = bic_r(v415, v413);
																				v464 = bic_r(v463, v462);
																				v465 = any(&v464);
																				if v465 {
																					'b98: {
																						if v465 {
																							v492 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v492)) {
																								(v469, v470) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v471 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v472 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, splat64(a0 as u64), v470);
																									v474 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, v471, 0u32, v469, v472);
																									if v465 {
																										v498 = v470.wrapping_add(1u32);
																										if v465 {
																											v501 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v498 < v501)) {
																												(v469, v470) = (v474, v498);
																												continue 'l99;
																											} else {
																												v476 = v474;
																												break 'b98;
																											}
																										} else {
																											v476 = v474;
																											break 'b98;
																										}
																									} else {
																										v476 = v474;
																										break 'b98;
																									}
																								}
																							} else {
																								v476 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v476 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v477 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																					v478 = (words1(v366)[first(&v464)] as u32);
																					v479 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v464, v477, 0u32, v478, v476);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v366)[last(&v464)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v479, (32u64 as u32) % 64))))[last(&v464)] as u32));
																					v486 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v486 as u32), (lo::<1, 2>(v479))))[last(&v464)] as u32));
																					v490 = orr_r(v462, v464);
																					v453 = v490;
																					break 'b88;
																				} else {
																					v453 = v462;
																					break 'b88;
																				}
																			} else {
																				v453 = v367;
																				break 'b88;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v508 = bsl_r(v454, add_r(v366, splat(1u32 as u32)), v366);
																			(v365, v366, v367) = (v454, v508, v453);
																			continue 'l63;
																		} else {
																			v361 = v453;
																			break 'b64;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b64;
																}
															} else {
																v361 = v367;
																break 'b64;
															}
														}
													} else {
														v361 = v309;
														break 'b64;
													}
												}
												v362 = bic_r(v269, v361);
												v363 = any(&v362);
												if v363 {
													v512 = bsl_r(v362, add_r(v254, splat(1u32 as u32)), v254);
													(v253, v254, v255) = (v362, v512, v361);
													continue 'l39;
												} else {
													v258 = v361;
													break 'b47;
												}
											} else {
												v258 = v255;
												break 'b47;
											}
										} else {
											v258 = v255;
											break 'b47;
										}
									}
									v259 = bic_r(v197, v258);
									v260 = any(&v259);
									if v260 {
										v516 = ceq_r(v210, splat(0u32 as u32));
										v517 = and_r(v259, v516);
										v518 = orr_r(v258, v517);
										v519 = bic_r(v259, v518);
										v520 = any(&v519);
										if v520 {
											v523 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v524 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v527, v528, v529) = (v519, v523, v524);
											'l61: loop {
												'b73: {
													v530 = any(&v527);
													if v530 {
														v538 = clt_r(v528, v529);
														v539 = and_r(v527, v538);
														v540 = any(&v539);
														if v540 {
															v544 = R(core::array::from_fn(|r| vshlq_u32(add_r(v528, v529).0[r], vdupq_n_s32(-1))));
															v545 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v539, splat64(a0 as u64), v43, v544, v210);
															v547 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v545.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v548 = and_r(v539, v547);
															v549 = bic_r(v539, v547);
															v551 = bsl_r(v548, add_r(v544, splat(1u32 as u32)), v528);
															v552 = bsl_r(v549, v544, v529);
															v553 = bic_r(v539, v518);
															(v527, v528, v529) = (v553, v551, v552);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v519)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v528)[last(&v519)] as u32));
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
						} else {
							return ;
						}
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

