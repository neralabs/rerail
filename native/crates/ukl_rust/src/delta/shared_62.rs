//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn iac33814b3ae9dbe7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v129: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v131: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v239: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v150: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v160: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v241: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v188: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v306: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v201: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v320: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<4>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v332: bool;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v296: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v719: R<4>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v725: R<4>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v732: R<2>;
	let mut v733: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v334: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v521: R<2>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<4>;
	let mut v533: R<4>;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v741: R<2>;
	let mut v742: R<4>;
	let mut v744: R<4>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<4>;
	let mut v753: R<2>;
	let mut v754: R<4>;
	let mut v755: R<4>;
	let mut v734: R<2>;
	let mut v735: R<4>;
	let mut v368: bool;
	let mut v555: bool;
	let mut v534: R<4>;
	let mut v540: R<4>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<4>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v762: bool;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v370: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v764: R<4>;
	let mut v816: R<4>;
	let mut v817: R<4>;
	let mut v819: R<2>;
	let mut v820: R<4>;
	let mut v822: R<4>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<4>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<4>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v591: R<4>;
	let mut v599: R<4>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v615: R<4>;
	let mut v616: R<4>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v776: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v783: R<4>;
	let mut v785: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v798: R<4>;
	let mut v806: R<4>;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v765: R<2>;
	let mut v766: R<4>;
	let mut v767: R<2>;
	let mut v834: bool;
	let mut v402: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v428: R<4>;
	let mut v605: R<2>;
	let mut v622: R<2>;
	let mut v624: R<4>;
	let mut v625: R<4>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v812: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v836: R<4>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v637: bool;
	let mut v846: R<4>;
	let mut v847: R<4>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v837: R<4>;
	let mut v838: R<2>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v508: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v639: R<4>;
	let mut v853: bool;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v658: R<4>;
	let mut v659: R<4>;
	let mut v662: R<4>;
	let mut v664: R<4>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v671: R<4>;
	let mut v672: R<4>;
	let mut v674: R<4>;
	let mut v677: R<4>;
	let mut v678: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v691: R<4>;
	let mut v699: R<4>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v462: bool;
	let mut v705: R<2>;
	let mut v891: R<2>;
	let mut v895: R<4>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v855: R<2>;
	let mut v857: R<4>;
	let mut v858: R<4>;
	let mut v860: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v873: R<4>;
	let mut v881: R<4>;
	let mut v882: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v908: R<2>;
	let mut v471: R<4>;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v490: R<4>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v504: R<2>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 2]);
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
				v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v61 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v65 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v69 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v73 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v77 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v81 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v85 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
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
						v111 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v112 = cat_w(v61, R([vdupq_n_u32(0); 2]));
						v114 = lo::<2, 4>(bsl_w(v100, { let w0 = l64(v111); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v115 = add64(v111, splat64(63u64 as u64));
						v117 = add64(bsl_w(v100, { let w0 = l64(v115); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v120 = lt64(v117, cat_w(v65, R([vdupq_n_u32(0); 2])));
						v121 = bic_r(v100, v120);
						v123 = bsl_r(v121, v65, (lo::<2, 4>(v117)));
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
											v141 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, a0, a3, v127);
											v142 = v141;
											v144 = sub64(v142, v77);
											v145 = v87;
											v146 = and_r(v137, v145);
											v147 = any(&v146);
											if v147 {
												v150 = cat_w(v127, R([vdupq_n_u32(0); 2]));
												v153 = mul64(v150, cat_w((lo::<2, 4>(v81)), R([vdupq_n_u32(0); 2])));
												v154 = cat_w(v127, R([vdupq_n_u32(0); 2]));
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
										v173 = mul64(cat_w(v127, R([vdupq_n_u32(0); 2])), v112);
										v175 = ge64(v173, add64(v111, splat64(64u64 as u64)));
										v179 = orr_r(v175, ge64(v111, add64(v173, v112)));
										v180 = and_r(v137, v179);
										v181 = bic_r(v137, v180);
										v183 = ge64(v173, v111);
										v184 = bic_r(v181, v183);
										v188 = shlv64(v171, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v173, v111))), R([vdupq_n_u32(0); 2]))), splat(63)));
										v196 = bsl_w(v137, orr_r(v128, bsl_w(v181, bsl_w(v184, shrv64(v171, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v111, v173))), R([vdupq_n_u32(0); 2]))), splat(63))), v188), splat64(0u64 as u64))), v128);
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
						v215 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v216 = cat_w(v213, R([vdupq_n_u32(0); 2]));
						v218 = lo::<2, 4>(bsl_w(v206, { let w0 = l64(v215); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v219 = add64(v215, splat64(63u64 as u64));
						v221 = add64(bsl_w(v206, { let w0 = l64(v219); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v224 = lt64(v221, cat_w(v73, R([vdupq_n_u32(0); 2])));
						v225 = bic_r(v206, v224);
						v227 = bsl_r(v225, v73, (lo::<2, 4>(v221)));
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
											v252 = id9f61894dceb10f2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v248, a0, a3, v237);
											v253 = and_r(v248, v211);
											v254 = bic_r(v248, v211);
											v255 = any(&v253);
											if v255 {
												v258 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v253, a0, a3, v252);
												v259 = v258;
												v261 = sub64(v259, v77);
												v264 = v261;
												break 'b40;
											} else {
												v264 = splat64(v26 as u64);
												break 'b40;
											}
										}
										v266 = bsl_w(v254, cat_w(v252, R([vdupq_n_u32(0); 2])), v264);
										v268 = mul64(cat_w(v237, R([vdupq_n_u32(0); 2])), v216);
										v270 = ge64(v268, add64(v215, splat64(64u64 as u64)));
										v274 = orr_r(v270, ge64(v215, add64(v268, v216)));
										v275 = and_r(v248, v274);
										v276 = bic_r(v248, v275);
										v278 = ge64(v268, v215);
										v279 = bic_r(v276, v278);
										v283 = shlv64(v266, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v268, v215))), R([vdupq_n_u32(0); 2]))), splat(63)));
										v291 = bsl_w(v248, orr_r(v238, bsl_w(v276, bsl_w(v279, shrv64(v266, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v215, v268))), R([vdupq_n_u32(0); 2]))), splat(63))), v283), splat64(0u64 as u64))), v238);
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
									v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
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
													v354 = lda_u64(add64(v306, cat_w(add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v339);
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
															v389 = lda_u64(add64(v306, cat_w(add_r(v385, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v376);
															v390 = add64(v320, splat64(64u64 as u64));
															v392 = ge64(v389, v390);
															v393 = and_r(v376, v392);
															v394 = orr_r(v366, v393);
															v395 = bic_r(v376, v394);
															v396 = bic_r(v395, v230);
															v397 = any(&v396);
															if v397 {
																v402 = lda_u64(add64(v306, cat_w(v385, R([vdupq_n_u32(0); 2]))), v396);
																v406 = lda_u64(add64(v306, cat_w(add_r(v385, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v396);
																v407 = v406;
																v408 = v402;
																v409 = sub64(v407, v408);
																v410 = { let w0 = l64(v409); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v412 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v410)));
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
																			v437 = cat_w(v412, R([vdupq_n_u32(0); 2]));
																			v440 = bsl_r(v432, (lo::<2, 4>(bsl_w(v432, { let w0 = l64(v436); let w1 = l64(v437); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																			v443 = v440;
																			break 'b110;
																		} else {
																			v443 = splat(0u32 as u32);
																			break 'b110;
																		}
																	}
																	v444 = add64(v320, splat64(63u64 as u64));
																	v445 = sub64(v444, v389);
																	v446 = cat_w(v412, R([vdupq_n_u32(0); 2]));
																	v449 = add_r((lo::<2, 4>(bsl_w(v424, { let w0 = l64(v445); let w1 = l64(v446); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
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
																				v471 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v466, a0, a3, add_r(v413, v460));
																				v473 = sub64(v471, v408);
																				v476 = add64(v389, mul64(cat_w(v460, R([vdupq_n_u32(0); 2])), v446));
																				v477 = ge64(v476, v390);
																				v481 = orr_r(v477, ge64(v320, add64(v476, v446)));
																				v482 = and_r(v466, v481);
																				v483 = bic_r(v466, v482);
																				v485 = ge64(v476, v320);
																				v486 = bic_r(v483, v485);
																				v490 = shlv64(v473, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v476, v320))), R([vdupq_n_u32(0); 2]))), splat(63)));
																				v498 = bsl_w(v466, orr_r(v461, bsl_w(v483, bsl_w(v486, shrv64(v473, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v320, v476))), R([vdupq_n_u32(0); 2]))), splat(63))), v490), splat64(0u64 as u64))), v461);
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
										v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v519 = cat_w(v61, R([vdupq_n_u32(0); 2]));
										v521 = lo::<2, 4>(bsl_w(v513, { let w0 = l64(v518); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v522 = add64(v518, splat64(63u64 as u64));
										v524 = add64(bsl_w(v513, { let w0 = l64(v522); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v527 = lt64(v524, cat_w(v73, R([vdupq_n_u32(0); 2])));
										v528 = bic_r(v513, v527);
										v530 = bsl_r(v528, v73, (lo::<2, 4>(v524)));
										(v552, v553, v554) = (v513, v521, v324);
										'l62: loop {
											v555 = any(&v552);
											if v555 {
												v558 = clt_r(v553, v530);
												v559 = and_r(v552, v558);
												v560 = any(&v559);
												if v560 {
													v564 = mul64(cat_w(v553, R([vdupq_n_u32(0); 2])), v519);
													v566 = lda_u32(add64(a3, splat64(24u64 as u64)), v559);
													v568 = lda_u32(add64(a3, splat64(28u64 as u64)), v559);
													v573 = lda_u64(add64(v306, cat_w(add_r(v566, mul_r(v553, v568)), R([vdupq_n_u32(0); 2]))), v559);
													v574 = v573;
													v576 = sub64(v574, v77);
													v578 = ge64(v564, add64(v518, splat64(64u64 as u64)));
													v582 = orr_r(v578, ge64(v518, add64(v564, v519)));
													v583 = and_r(v559, v582);
													v584 = bic_r(v559, v583);
													v586 = ge64(v564, v518);
													v587 = bic_r(v584, v586);
													v591 = shlv64(v576, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v564, v518))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v599 = bsl_w(v559, orr_r(v554, bsl_w(v584, bsl_w(v587, shrv64(v576, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v518, v564))), R([vdupq_n_u32(0); 2]))), splat(63))), v591), splat64(0u64 as u64))), v554);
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
								v534 = cat_w(v73, R([vdupq_n_u32(0); 2]));
								v540 = mul64(add64(shr64(add64(mul64(v534, cat_w(v61, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v542 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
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
											v616 = cat_w(v69, R([vdupq_n_u32(0); 2]));
											v618 = lo::<2, 4>(bsl_w(v610, { let w0 = l64(v615); let w1 = l64(v616); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
											v621 = v618;
											break 'b91;
										} else {
											v621 = splat(v28 as u32);
											break 'b91;
										}
									}
									v622 = bsl_r(v611, splat(0u32 as u32), v621);
									v624 = sub64(add64(v542, splat64(63u64 as u64)), v540);
									v625 = cat_w(v69, R([vdupq_n_u32(0); 2]));
									v628 = add_r((lo::<2, 4>(bsl_w(v549, { let w0 = l64(v624); let w1 = l64(v625); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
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
													v658 = lda_u64(add64(v306, cat_w(add_r(v654, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v645);
													v659 = v658;
													v662 = lda_u64(add64(v306, cat_w(v654, R([vdupq_n_u32(0); 2]))), v645);
													v664 = sub64(v659, v662);
													v665 = { let w0 = l64(v664); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v667 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v665)));
													v671 = lda_u64(add64(v306, cat_w(add_r(v654, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v645);
													v672 = shl64(v671, (7u64 as u32) % 64);
													v674 = orr_r(v672, cat_w(v667, R([vdupq_n_u32(0); 2])));
													v677 = add64(v540, mul64(cat_w(v635, R([vdupq_n_u32(0); 2])), v625));
													v678 = ge64(v677, v543);
													v682 = orr_r(v678, ge64(v542, add64(v677, v625)));
													v683 = and_r(v645, v682);
													v684 = bic_r(v645, v683);
													v686 = ge64(v677, v542);
													v687 = bic_r(v684, v686);
													v691 = shlv64(v674, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v677, v542))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v699 = bsl_w(v645, orr_r(v636, bsl_w(v684, bsl_w(v687, shrv64(v674, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v542, v677))), R([vdupq_n_u32(0); 2]))), splat(63))), v691), splat64(0u64 as u64))), v636);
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
									v719 = add64(v715, cat_w(v717, R([vdupq_n_u32(0); 2])));
									v720 = mul_r(splat(8u32 as u32), a5);
									v722 = lda_u32(add64(a0, splat64(312u64 as u64)), v710);
									v725 = add64(v719, cat_w(mul_r(v720, v722), R([vdupq_n_u32(0); 2])));
									v727 = ceq_r(a4, splat(1u32 as u32));
									v728 = and_r(v710, v727);
									v729 = any(&v728);
									if v729 {
										v738 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v739 = cat_w(v61, R([vdupq_n_u32(0); 2]));
										v741 = lo::<2, 4>(bsl_w(v728, { let w0 = l64(v738); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v742 = add64(v738, splat64(63u64 as u64));
										v744 = add64(bsl_w(v728, { let w0 = l64(v742); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v747 = lt64(v744, cat_w(v73, R([vdupq_n_u32(0); 2])));
										v748 = bic_r(v728, v747);
										v750 = bsl_r(v748, v73, (lo::<2, 4>(v744)));
										(v759, v760, v761) = (v728, v741, v314);
										'l64: loop {
											'b85: {
												v762 = any(&v759);
												if v762 {
													v770 = clt_r(v760, v750);
													v771 = and_r(v759, v770);
													v772 = any(&v771);
													if v772 {
														v776 = mul64(cat_w(v760, R([vdupq_n_u32(0); 2])), v739);
														v780 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v760), R([vdupq_n_u32(0); 2]))), v771);
														v781 = v780;
														v783 = sub64(v781, v77);
														v785 = ge64(v776, add64(v738, splat64(64u64 as u64)));
														v789 = orr_r(v785, ge64(v738, add64(v776, v739)));
														v790 = and_r(v771, v789);
														v791 = bic_r(v771, v790);
														v793 = ge64(v776, v738);
														v794 = bic_r(v791, v793);
														v798 = shlv64(v783, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v776, v738))), R([vdupq_n_u32(0); 2]))), splat(63)));
														v806 = bsl_w(v771, orr_r(v761, bsl_w(v791, bsl_w(v794, shrv64(v783, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v738, v776))), R([vdupq_n_u32(0); 2]))), splat(63))), v798), splat64(0u64 as u64))), v761);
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
									v816 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v817 = cat_w(v69, R([vdupq_n_u32(0); 2]));
									v819 = lo::<2, 4>(bsl_w(v756, { let w0 = l64(v816); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v820 = add64(v816, splat64(63u64 as u64));
									v822 = add64(bsl_w(v756, { let w0 = l64(v820); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v825 = lt64(v822, cat_w(v65, R([vdupq_n_u32(0); 2])));
									v826 = bic_r(v756, v825);
									v828 = bsl_r(v826, v65, (lo::<2, 4>(v822)));
									(v831, v832, v833) = (v756, v819, v754);
									'l86: loop {
										'b102: {
											v834 = any(&v831);
											if v834 {
												v841 = clt_r(v832, v828);
												v842 = and_r(v831, v841);
												v843 = any(&v842);
												if v843 {
													v846 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v842, a0, a3, v832);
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
																	v895 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v891), R([vdupq_n_u32(0); 2]))), v886);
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
														v857 = mul64(cat_w(v832, R([vdupq_n_u32(0); 2])), v817);
														v858 = cat_w(v851, R([vdupq_n_u32(0); 2]));
														v860 = ge64(v857, add64(v816, splat64(64u64 as u64)));
														v864 = orr_r(v860, ge64(v816, add64(v857, v817)));
														v865 = and_r(v855, v864);
														v866 = bic_r(v855, v865);
														v868 = ge64(v857, v816);
														v869 = bic_r(v866, v868);
														v873 = shlv64(v858, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v857, v816))), R([vdupq_n_u32(0); 2]))), splat(63)));
														v881 = bsl_w(v855, orr_r(v833, bsl_w(v866, bsl_w(v869, shrv64(v858, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v816, v857))), R([vdupq_n_u32(0); 2]))), splat(63))), v873), splat64(0u64 as u64))), v833);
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
			v93 = i8b3e6d50b41899b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, v47, a4, a5, a6);
			v95 = v93;
			break 'b5;
		}
	}
	return v95;
}

/// `packed_perm`, called.
pub(super) unsafe fn iac4e731d5a718a47(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v60: R<2>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v13 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 2])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `layer_end`, called.
pub(super) unsafe fn iac627d3a4786591f(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn iac6407de684f4282(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = id4be633739f42e2a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, a2, (lo::<2, 4>(v16)), a5);
			i41f696154531fe62(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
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

/// `merge_enckeys`'s chunk of every lane.
pub(super) unsafe fn iacabdfc22a4227a6(cx: Cx) {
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
	i86f2fb7f8fcdc396(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn iacd35dcca44709ce(cx: Cx) {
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
	idbb9521e405c6faa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn iad459fdf1b96b1f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v19: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v128: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v159: bool;
	let mut v191: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v203: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v260: R<4>;
	let mut v242: bool;
	let mut v251: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v335: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v358: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v348: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v551: R<4>;
	let mut v554: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<2, 4>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<2, 4>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<2, 4>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<2, 4>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<2, 4>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<2, 4>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 2]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<2, 4>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<2, 4>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<2, 4>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<2, 4>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<2, 4>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<2, 4>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 2]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<2, 4>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<2, 4>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<2, 4>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<2, 4>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<2, 4>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<2, 4>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 2]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 2]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<2, 4>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<2, 4>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<2, 4>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<2, 4>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<2, 4>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<2, 4>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<2, 4>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<2, 4>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<2, 4>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

/// `house_header_inner`, called.
pub(super) unsafe fn iad4c6ee7ecf7c58a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64 + 7936);
	v87 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64 + 37376);
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v36, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v36, v131);
		v133 = bic_r(v36, v132);
		v134 = any(&v133);
		if v134 {
			v146 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v146);
			i9ea3d6a1763f9dd0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v147, v103.wrapping_add(16u64), 16u32);
			v151 = (((v103.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v157 = v100.wrapping_add(8u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v158);
				(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v162 = (((v157 as u64)) as *const u32).read_unaligned();
				v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v162);
				(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v166 = (((v157 as u64)) as *const u32).read_unaligned();
				v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v166);
				(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v170 = (((v157 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v170);
				(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v174 = (((v157 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v174);
				(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v157 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v178);
				(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v157 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v182);
				(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v157 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v186);
				(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v157 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v190);
				(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v194 = (((v157 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v194);
				(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v198 = (((v157 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v198);
				(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v157 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v202);
				(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v157 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v206);
				(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v210 = (((v157 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v210);
				(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v214 = (((v157 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v214);
				(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v157 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v218);
				(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v157 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v222);
				(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v157 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v226);
				(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v157 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v230);
				(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v157 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v234);
				(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v157 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v238);
				(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v157 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v242);
				(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v157 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v246);
				(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v157 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v250);
				(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v157 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v254);
				(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v157 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v258);
				(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v157 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v262);
				(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v157 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v266);
				(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v157 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v270);
				(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v157 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v274);
				(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v157 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v278);
				(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v157 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v282);
				(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v157 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v286);
				v288 = (((v86 as u64)) as *const u64).read_unaligned();
				v289 = (((v157 as u64)) as *const u32).read_unaligned();
				v290 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v288, v289);
				v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v287, v292);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_next`, called.
pub(super) unsafe fn iad76ce9da9820b5d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = ceq_r(a1, splat(2u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					v28 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a2, a3);
					(v31, v32) = (v21, v28);
					break 'b6;
				} else {
					(v31, v32) = (v5, splat(v7 as u32));
					break 'b6;
				}
			}
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b11: {
					v37 = ceq_r(a1, splat(3u32 as u32));
					v38 = and_r(v33, v37);
					v39 = any(&v38);
					if v39 {
						v42 = add_r(a3, splat(1u32 as u32));
						v45 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v38);
						v47 = clt_r(v42, v45);
						v48 = bic_r(v38, v47);
						v50 = bsl_r(v38, bsl_r(v48, splat(4294967295u32 as u32), v42), v32);
						v51 = orr_r(v31, v38);
						(v54, v55) = (v51, v50);
						break 'b11;
					} else {
						(v54, v55) = (v31, v32);
						break 'b11;
					}
				}
				v56 = bic_r(v33, v54);
				v57 = bsl_r(v56, splat(4294967295u32 as u32), v55);
				v26 = v57;
				break 'b5;
			} else {
				v26 = v32;
				break 'b5;
			}
		} else {
			v24 = icca628f7821717fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe fn iadaf0d08baeb707a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i87ea2e220f4d440c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_live`, called.
pub(super) unsafe fn iae37590ad09fbfae(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = i91b35f2b88da9184(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = i575031d86d7c8eba(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = i5d7be537d9dcbc46(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = i575031d86d7c8eba(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words2(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i71cbb8ae04c6b8d9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = i48eb65d51ba07c96(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `own_print`, called.
pub(super) unsafe fn iae6bda882f87668b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v32: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v34: R<2>;
	let mut v54: R<2>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v37 = clt_r(v28, a3);
						v38 = and_r(v27, v37);
						v39 = any(&v38);
						if v39 {
							v45 = lda_u32(add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v38);
							v46 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v38, a0, a1, v45);
							v50 = bsl_w(v38, mul64(eor_r(v29, v46), splat64(15485907386658061715u64 as u64)), v29);
							if v39 {
								v54 = bsl_r(v38, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29) = (v38, v54, v50);
								continue 'l3;
							} else {
								v32 = v50;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v34 = lo::<2, 4>(shr64(v32, (56u64 as u32) % 64));
				v25 = v34;
				break 'b4;
			}
		} else {
			v23 = i146b7d1c0533d762(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `merge_encsum_items_inner`, called.
pub(super) unsafe fn iae6c1d4ebd22e687(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = iefc4116603d2864a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_for_reads`, called.
pub(super) unsafe fn iaea9d537101eee0b(cx: Cx, k: R<2>, a0: R<4>, a1: u32) {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			ib712561489b58735(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
			v16 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, 32u32);
			v20 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v24 = i3b3640d55c33f07d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v25 = ge64(v24, splat64(2u64 as u64));
		v29 = and_r(v25, ge64(v24, splat64(((a1 as u64)) as u64)));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = fla(cx.fp as u64 + 19200, 64);
				v34 = fla(cx.fp as u64 + 21248, 64);
				v35 = (l64(v7)[first(&v30)] as u64);
				v37 = eq64(v7, splat64(v35 as u64));
				v38 = bic_r(v30, v37);
				v39 = any(&v38);
				if v39 {
					id5cc24bc9ae3c538(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v7, a1);
					v47 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				} else {
					i8f5cd80dee28f53f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v35, a1);
					v51 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v30, 64);
			v55 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v57 = ceq_r(v55, splat(5u32 as u32));
			v58 = and_r(v30, v57);
			v59 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v58, 64);
			v42 = v58;
			break 'b8;
		} else {
			v42 = v5;
			break 'b8;
		}
	}
	v43 = bic_r(v1, v42);
	v44 = any(&v43);
	if v44 {
		'b14: {
			v62 = fla(cx.fp as u64 + 19200, 64);
			v63 = (l64(v7)[first(&v43)] as u64);
			v65 = eq64(v7, splat64(v63 as u64));
			v66 = bic_r(v43, v65);
			v67 = any(&v66);
			if v67 {
				i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v7);
				v71 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			} else {
				i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v63);
				v75 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			}
		}
		v78 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v43, 64);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe fn iaedc93ba9d16bc38(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = iccf940a4f8ee7e46(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn iaede6246965e1025(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

