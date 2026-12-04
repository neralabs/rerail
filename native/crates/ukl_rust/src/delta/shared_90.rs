//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`, called.
pub(super) unsafe fn idf3aae7b75c3d0db(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v23: i64;
	let mut v26: u64;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v133: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v251: bool;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v253: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v197: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v210: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v336: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v348: bool;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v312: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v778: R<4>;
	let mut v780: R<2>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v785: R<2>;
	let mut v788: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v795: R<2>;
	let mut v796: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v350: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v573: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v582: R<4>;
	let mut v801: R<4>;
	let mut v802: R<4>;
	let mut v804: R<2>;
	let mut v805: R<4>;
	let mut v807: R<4>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<4>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v816: R<2>;
	let mut v817: R<4>;
	let mut v818: R<4>;
	let mut v797: R<2>;
	let mut v798: R<4>;
	let mut v393: bool;
	let mut v606: bool;
	let mut v583: R<4>;
	let mut v589: R<4>;
	let mut v591: R<4>;
	let mut v592: R<4>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v827: bool;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v395: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v829: R<4>;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v887: R<2>;
	let mut v888: R<4>;
	let mut v890: R<4>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<4>;
	let mut v902: R<4>;
	let mut v903: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v624: R<4>;
	let mut v625: R<4>;
	let mut v627: R<4>;
	let mut v629: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v645: R<4>;
	let mut v650: R<4>;
	let mut v651: R<4>;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v841: R<4>;
	let mut v845: R<4>;
	let mut v846: R<4>;
	let mut v848: R<4>;
	let mut v850: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v866: R<4>;
	let mut v871: R<4>;
	let mut v872: R<4>;
	let mut v874: R<4>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v830: R<2>;
	let mut v831: R<4>;
	let mut v832: R<2>;
	let mut v904: bool;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v659: R<2>;
	let mut v676: R<2>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v880: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v906: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v695: bool;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v907: R<4>;
	let mut v908: R<2>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v557: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v697: R<4>;
	let mut v923: bool;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v716: R<4>;
	let mut v717: R<4>;
	let mut v720: R<4>;
	let mut v722: R<4>;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v731: R<4>;
	let mut v732: R<4>;
	let mut v734: R<4>;
	let mut v737: R<4>;
	let mut v738: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<4>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v754: R<4>;
	let mut v759: R<4>;
	let mut v760: R<4>;
	let mut v762: R<4>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v698: R<4>;
	let mut v699: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v508: bool;
	let mut v768: R<2>;
	let mut v964: R<2>;
	let mut v968: R<4>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v925: R<2>;
	let mut v927: R<4>;
	let mut v928: R<4>;
	let mut v930: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<4>;
	let mut v937: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v946: R<4>;
	let mut v951: R<4>;
	let mut v952: R<4>;
	let mut v954: R<4>;
	let mut v955: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v981: R<2>;
	let mut v517: R<4>;
	let mut v519: R<4>;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v539: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v547: R<4>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v553: R<2>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v23 = 0i64;
		v26 = 0u64;
		v39 = (l64(a0)[first(&v7)] as u64);
		v41 = eq64(a0, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = (l64(a1)[first(&v7)] as u64);
		v45 = eq64(a1, splat64(v43 as u64));
		v46 = bic_r(v7, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v7)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v7, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			'b8: {
				v58 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v62 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v66 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v70 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v74 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v78 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v82 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v86 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
				v87 = ceq_r(v58, splat(1u32 as u32));
				v88 = ceq_r(v58, splat(3u32 as u32));
				v90 = orr_r(v87, v88);
				v91 = and_r(v7, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ceq_r(v62, splat(0u32 as u32));
					v100 = and_r(v91, v99);
					v101 = bic_r(v91, v100);
					v102 = any(&v101);
					if v102 {
						v112 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v113 = cat_w(v62, R([vdupq_n_u32(0); 2]));
						v115 = lo::<2, 4>(bsl_w(v101, { let w0 = l64(v112); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v116 = add64(v112, splat64(63u64 as u64));
						v118 = add64(bsl_w(v101, { let w0 = l64(v116); let w1 = l64(v113); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v121 = lt64(v118, cat_w(v66, R([vdupq_n_u32(0); 2])));
						v122 = bic_r(v101, v121);
						v124 = bsl_r(v122, v66, (lo::<2, 4>(v118)));
						(v127, v128, v129, v130, v131, v132) = (v101, v115, splat64(v23 as u64), splat64(v26 as u64), splat64(v26 as u64), splat64(0u64 as u64));
						'l9: loop {
							'b18: {
								v133 = any(&v127);
								if v133 {
									v140 = clt_r(v128, v124);
									v141 = and_r(v127, v140);
									v142 = any(&v141);
									if v142 {
										'b27: {
											v145 = if1b0e0f60007d1fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v141, a0, a3, v128);
											v146 = v145;
											v148 = sub64(v146, v78);
											v149 = v88;
											v150 = and_r(v141, v149);
											v151 = any(&v150);
											if v151 {
												v154 = cat_w(v128, R([vdupq_n_u32(0); 2]));
												v157 = mul64(v154, cat_w((lo::<2, 4>(v82)), R([vdupq_n_u32(0); 2])));
												v158 = cat_w(v128, R([vdupq_n_u32(0); 2]));
												v164 = shl64(mul64(v158, sar64(v82, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
												v168 = bsl_w(v150, add64(v164, shr64(v157, (16u64 as u32) % 64)), v129);
												v170 = sub64(v148, v168);
												v173 = bsl_w(v150, sub64(v170, v86), v148);
												(v176, v177) = (v173, v168);
												break 'b27;
											} else {
												(v176, v177) = (v148, v129);
												break 'b27;
											}
										}
										v179 = mul64(cat_w(v128, R([vdupq_n_u32(0); 2])), v113);
										v181 = ge64(v179, add64(v112, splat64(64u64 as u64)));
										v185 = orr_r(v181, ge64(v112, add64(v179, v113)));
										v186 = and_r(v141, v185);
										v187 = bsl_w(v186, splat64(0u64 as u64), v130);
										v188 = bic_r(v141, v186);
										v190 = ge64(v179, v112);
										v191 = and_r(v188, v190);
										v192 = bic_r(v188, v190);
										v197 = bsl_w(v191, shlv64(v176, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v179, v112))), R([vdupq_n_u32(0); 2]))), splat(63))), v131);
										v202 = bsl_w(v192, shrv64(v176, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v112, v179))), R([vdupq_n_u32(0); 2]))), splat(63))), v197);
										v203 = bsl_w(v188, v202, v187);
										v205 = bsl_w(v141, orr_r(v132, v203), v132);
										v206 = bic_r(v141, v100);
										v207 = any(&v206);
										if v207 {
											v210 = bsl_r(v206, add_r(v128, splat(1u32 as u32)), v128);
											(v127, v128, v129, v130, v131, v132) = (v206, v210, v177, v203, v202, v205);
											continue 'l9;
										} else {
											v135 = v205;
											break 'b18;
										}
									} else {
										v135 = v132;
										break 'b18;
									}
								} else {
									v135 = v132;
									break 'b18;
								}
							}
							v136 = bsl_w(v101, v135, splat64(0u64 as u64));
							v137 = orr_r(v100, v101);
							(v105, v106, v107) = (v137, v135, v136);
							break 'b8;
						}
					} else {
						(v105, v106, v107) = (v100, splat64(0u64 as u64), splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v105, v106, v107) = (v15, splat64(0u64 as u64), splat64(v26 as u64));
					break 'b8;
				}
			}
			v108 = bic_r(v7, v105);
			v109 = any(&v108);
			if v109 {
				'b20: {
					v214 = ceq_r(v58, splat(2u32 as u32));
					v215 = and_r(v108, v214);
					v216 = any(&v215);
					if v216 {
						v220 = ceq_r(a4, splat(0u32 as u32));
						v221 = bic_r(v215, v220);
						v222 = bsl_r(v221, v70, v62);
						v224 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v225 = cat_w(v222, R([vdupq_n_u32(0); 2]));
						v227 = lo::<2, 4>(bsl_w(v215, { let w0 = l64(v224); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
						v228 = add64(v224, splat64(63u64 as u64));
						v230 = add64(bsl_w(v215, { let w0 = l64(v228); let w1 = l64(v225); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
						v233 = lt64(v230, cat_w(v74, R([vdupq_n_u32(0); 2])));
						v234 = bic_r(v215, v233);
						v236 = bsl_r(v234, v74, (lo::<2, 4>(v230)));
						(v245, v246, v247, v248, v249, v250) = (v215, v227, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), v106);
						'l19: loop {
							'b30: {
								v251 = any(&v245);
								if v251 {
									v259 = clt_r(v246, v236);
									v260 = and_r(v245, v259);
									v261 = any(&v260);
									if v261 {
										'b40: {
											v264 = id866acfe75a4796d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v260, a0, a3, v246);
											v265 = and_r(v260, v220);
											v266 = bic_r(v260, v220);
											v267 = any(&v265);
											if v267 {
												v270 = if1b0e0f60007d1fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v265, a0, a3, v264);
												v271 = v270;
												v274 = bsl_w(v265, sub64(v271, v78), v247);
												v277 = v274;
												break 'b40;
											} else {
												v277 = v247;
												break 'b40;
											}
										}
										v279 = bsl_w(v266, cat_w(v264, R([vdupq_n_u32(0); 2])), v277);
										v281 = mul64(cat_w(v246, R([vdupq_n_u32(0); 2])), v225);
										v283 = ge64(v281, add64(v224, splat64(64u64 as u64)));
										v287 = orr_r(v283, ge64(v224, add64(v281, v225)));
										v288 = and_r(v260, v287);
										v289 = bsl_w(v288, splat64(0u64 as u64), v248);
										v290 = bic_r(v260, v288);
										v292 = ge64(v281, v224);
										v293 = and_r(v290, v292);
										v294 = bic_r(v290, v292);
										v299 = bsl_w(v293, shlv64(v279, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v281, v224))), R([vdupq_n_u32(0); 2]))), splat(63))), v249);
										v304 = bsl_w(v294, shrv64(v279, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v224, v281))), R([vdupq_n_u32(0); 2]))), splat(63))), v299);
										v305 = bsl_w(v290, v304, v289);
										v307 = bsl_w(v260, orr_r(v250, v305), v250);
										v308 = bic_r(v260, v105);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, add_r(v246, splat(1u32 as u32)), v246);
											(v245, v246, v247, v248, v249, v250) = (v308, v312, v279, v305, v304, v307);
											continue 'l19;
										} else {
											v253 = v307;
											break 'b30;
										}
									} else {
										v253 = v250;
										break 'b30;
									}
								} else {
									v253 = v250;
									break 'b30;
								}
							}
							v254 = bic_r(v215, v105);
							v255 = bsl_w(v254, v253, v107);
							v256 = orr_r(v105, v254);
							(v239, v240, v241) = (v256, v253, v255);
							break 'b20;
						}
					} else {
						(v239, v240, v241) = (v105, v106, v107);
						break 'b20;
					}
				}
				v242 = bic_r(v108, v239);
				v243 = any(&v242);
				if v243 {
					'b39: {
						v316 = ceq_r(v58, splat(4u32 as u32));
						v317 = and_r(v242, v316);
						v318 = any(&v317);
						if v318 {
							'b42: {
								v322 = lda_u64(add64(a0, splat64(240u64 as u64)), v317);
								v324 = ceq_r(a4, splat(0u32 as u32));
								v325 = and_r(v317, v324);
								v326 = any(&v325);
								if v326 {
									v336 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									(v345, v346, v347) = (v325, v74, splat(0u32 as u32));
									'l41: loop {
										'b55: {
											v348 = any(&v345);
											if v348 {
												v354 = cgt_r(sub_r(v346, v347), splat(1u32 as u32));
												v355 = and_r(v345, v354);
												v356 = any(&v355);
												if v356 {
													v360 = R(core::array::from_fn(|r| vshlq_u32(add_r(v347, v346).0[r], vdupq_n_s32(-1))));
													v362 = lda_u32(add64(a3, splat64(24u64 as u64)), v355);
													v364 = lda_u32(add64(a3, splat64(28u64 as u64)), v355);
													v370 = lda_u64(add64(v322, cat_w(add_r(add_r(v362, mul_r(v360, v364)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v355);
													v372 = ge64(v336, v370);
													v373 = and_r(v355, v372);
													v374 = bic_r(v355, v372);
													v375 = bsl_r(v373, v360, v347);
													v376 = bsl_r(v374, v360, v346);
													v377 = bic_r(v355, v239);
													(v345, v346, v347) = (v377, v376, v375);
													continue 'l41;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
										v350 = bic_r(v325, v239);
										(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v350, v347, v15, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v240);
										'l61: loop {
											'b78: {
												v393 = any(&v380);
												if v393 {
													v400 = clt_r(v381, v74);
													v401 = and_r(v380, v400);
													v402 = any(&v401);
													if v402 {
														'b98: {
															v406 = lda_u32(add64(a3, splat64(24u64 as u64)), v401);
															v408 = lda_u32(add64(a3, splat64(28u64 as u64)), v401);
															v410 = add_r(v406, mul_r(v381, v408));
															v414 = lda_u64(add64(v322, cat_w(add_r(v410, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v401);
															v415 = add64(v336, splat64(64u64 as u64));
															v417 = ge64(v414, v415);
															v418 = and_r(v401, v417);
															v419 = orr_r(v382, v418);
															v420 = bic_r(v401, v419);
															v421 = bic_r(v420, v239);
															v422 = any(&v421);
															if v422 {
																v427 = lda_u64(add64(v322, cat_w(v410, R([vdupq_n_u32(0); 2]))), v421);
																v431 = lda_u64(add64(v322, cat_w(add_r(v410, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v421);
																v432 = v431;
																v433 = v427;
																v434 = sub64(v432, v433);
																v435 = { let w0 = l64(v434); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v437 = bsl_r(v421, (lo::<2, 4>(v435)), v383);
																v439 = bsl_r(v421, sub_r(splat(64u32 as u32), v437), v384);
																v440 = mul_r(v381, splat(128u32 as u32));
																v441 = sub_r(v66, v440);
																v443 = clt_r(splat(128u32 as u32), v441);
																v444 = and_r(v421, v443);
																v445 = bic_r(v421, v443);
																v447 = bsl_r(v445, v441, bsl_r(v444, splat(128u32 as u32), v385));
																v448 = bsl_r(v421, v447, v386);
																v450 = ceq_r(v439, splat(0u32 as u32));
																v451 = and_r(v421, v450);
																v452 = bic_r(v421, v419);
																v453 = bic_r(v452, v451);
																v454 = bic_r(v453, v239);
																v455 = any(&v454);
																if v455 {
																	'b110: {
																		v470 = ge64(v414, v336);
																		v471 = and_r(v454, v470);
																		v472 = bic_r(v454, v470);
																		v473 = bsl_r(v471, splat(0u32 as u32), v387);
																		v474 = any(&v472);
																		if v474 {
																			v477 = sub64(v336, v414);
																			v478 = cat_w(v439, R([vdupq_n_u32(0); 2]));
																			v481 = bsl_r(v472, (lo::<2, 4>(bsl_w(v472, { let w0 = l64(v477); let w1 = l64(v478); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v473);
																			v484 = v481;
																			break 'b110;
																		} else {
																			v484 = v473;
																			break 'b110;
																		}
																	}
																	v485 = add64(v336, splat64(63u64 as u64));
																	v486 = sub64(v485, v414);
																	v487 = cat_w(v439, R([vdupq_n_u32(0); 2]));
																	v490 = add_r((lo::<2, 4>(bsl_w(v454, { let w0 = l64(v486); let w1 = l64(v487); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																	v492 = clt_r(v448, v490);
																	v493 = and_r(v454, v492);
																	v494 = bic_r(v454, v492);
																	v496 = bsl_r(v494, v490, bsl_r(v493, v448, v388));
																	v497 = bsl_r(v454, v496, v389);
																	v499 = lt64(v485, v414);
																	v500 = and_r(v454, v499);
																	v501 = bsl_r(v500, splat(0u32 as u32), v497);
																	(v503, v504, v505, v506, v507) = (v454, v484, v390, v391, v392);
																	'l116: loop {
																		v508 = any(&v503);
																		if v508 {
																			v511 = clt_r(v504, v501);
																			v512 = and_r(v503, v511);
																			v513 = any(&v512);
																			if v513 {
																				v517 = if1b0e0f60007d1fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v512, a0, a3, add_r(v440, v504));
																				v519 = sub64(v517, v433);
																				v522 = add64(v414, mul64(cat_w(v504, R([vdupq_n_u32(0); 2])), v487));
																				v523 = ge64(v522, v415);
																				v527 = orr_r(v523, ge64(v336, add64(v522, v487)));
																				v528 = and_r(v512, v527);
																				v529 = bsl_w(v528, splat64(0u64 as u64), v505);
																				v530 = bic_r(v512, v528);
																				v532 = ge64(v522, v336);
																				v533 = and_r(v530, v532);
																				v534 = bic_r(v530, v532);
																				v539 = bsl_w(v533, shlv64(v519, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v522, v336))), R([vdupq_n_u32(0); 2]))), splat(63))), v506);
																				v544 = bsl_w(v534, shrv64(v519, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v336, v522))), R([vdupq_n_u32(0); 2]))), splat(63))), v539);
																				v545 = bsl_w(v530, v544, v529);
																				v547 = bsl_w(v512, orr_r(v507, v545), v507);
																				v548 = bic_r(v512, v239);
																				v549 = any(&v548);
																				if v549 {
																					v553 = bsl_r(v548, add_r(v504, splat(1u32 as u32)), v504);
																					(v503, v504, v505, v506, v507) = (v548, v553, v545, v544, v547);
																					continue 'l116;
																				} else {
																					(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v545, v544, v547);
																					break 'b98;
																				}
																			} else {
																				(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																				break 'b98;
																			}
																		} else {
																			(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v484, v496, v497, v505, v506, v507);
																			break 'b98;
																		}
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v437, v439, v447, v448, v387, v388, v389, v390, v391, v392);
																	break 'b98;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v383, v384, v385, v386, v387, v388, v389, v390, v391, v392);
																break 'b98;
															}
														}
														if v422 {
															v557 = bsl_r(v421, add_r(v381, splat(1u32 as u32)), v381);
															(v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v421, v557, v419, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467);
															continue 'l61;
														} else {
															v395 = v467;
															break 'b78;
														}
													} else {
														v395 = v392;
														break 'b78;
													}
												} else {
													v395 = v392;
													break 'b78;
												}
											}
											v396 = bsl_w(v350, v395, v241);
											v397 = orr_r(v239, v350);
											(v339, v340, v341) = (v397, v395, v396);
											break 'b42;
										}
									}
								} else {
									(v339, v340, v341) = (v239, v240, v241);
									break 'b42;
								}
							}
							v342 = bic_r(v317, v339);
							v343 = any(&v342);
							if v343 {
								'b63: {
									v561 = cgt_r(v62, splat(0u32 as u32));
									v562 = and_r(v342, v561);
									v563 = any(&v562);
									if v563 {
										v567 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v568 = cat_w(v62, R([vdupq_n_u32(0); 2]));
										v570 = lo::<2, 4>(bsl_w(v562, { let w0 = l64(v567); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v571 = add64(v567, splat64(63u64 as u64));
										v573 = add64(bsl_w(v562, { let w0 = l64(v571); let w1 = l64(v568); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v576 = lt64(v573, cat_w(v74, R([vdupq_n_u32(0); 2])));
										v577 = bic_r(v562, v576);
										v579 = bsl_r(v577, v74, (lo::<2, 4>(v573)));
										(v601, v602, v603, v604, v605) = (v562, v570, splat64(v26 as u64), splat64(v26 as u64), v340);
										'l62: loop {
											v606 = any(&v601);
											if v606 {
												v609 = clt_r(v602, v579);
												v610 = and_r(v601, v609);
												v611 = any(&v610);
												if v611 {
													v615 = mul64(cat_w(v602, R([vdupq_n_u32(0); 2])), v568);
													v617 = lda_u32(add64(a3, splat64(24u64 as u64)), v610);
													v619 = lda_u32(add64(a3, splat64(28u64 as u64)), v610);
													v624 = lda_u64(add64(v322, cat_w(add_r(v617, mul_r(v602, v619)), R([vdupq_n_u32(0); 2]))), v610);
													v625 = v624;
													v627 = sub64(v625, v78);
													v629 = ge64(v615, add64(v567, splat64(64u64 as u64)));
													v633 = orr_r(v629, ge64(v567, add64(v615, v568)));
													v634 = and_r(v610, v633);
													v635 = bsl_w(v634, splat64(0u64 as u64), v603);
													v636 = bic_r(v610, v634);
													v638 = ge64(v615, v567);
													v639 = and_r(v636, v638);
													v640 = bic_r(v636, v638);
													v645 = bsl_w(v639, shlv64(v627, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v615, v567))), R([vdupq_n_u32(0); 2]))), splat(63))), v604);
													v650 = bsl_w(v640, shrv64(v627, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v567, v615))), R([vdupq_n_u32(0); 2]))), splat(63))), v645);
													v651 = bsl_w(v636, v650, v635);
													v653 = bsl_w(v610, orr_r(v605, v651), v605);
													v654 = bic_r(v610, v339);
													v655 = any(&v654);
													if v655 {
														v659 = bsl_r(v654, add_r(v602, splat(1u32 as u32)), v602);
														(v601, v602, v603, v604, v605) = (v654, v659, v651, v650, v653);
														continue 'l62;
													} else {
														v582 = v653;
														break 'b63;
													}
												} else {
													v582 = v605;
													break 'b63;
												}
											} else {
												v582 = v605;
												break 'b63;
											}
										}
									} else {
										v582 = v340;
										break 'b63;
									}
								}
								v583 = cat_w(v74, R([vdupq_n_u32(0); 2]));
								v589 = mul64(add64(shr64(add64(mul64(v583, cat_w(v62, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v591 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v592 = add64(v591, splat64(64u64 as u64));
								v594 = ge64(v589, v592);
								v595 = and_r(v342, v594);
								v596 = bsl_w(v595, v582, v341);
								v597 = orr_r(v339, v595);
								v598 = bic_r(v342, v597);
								v599 = any(&v598);
								if v599 {
									'b91: {
										v663 = lt64(v589, v591);
										v664 = and_r(v598, v663);
										v665 = bic_r(v598, v663);
										v666 = any(&v664);
										if v666 {
											v669 = sub64(v591, v589);
											v670 = cat_w(v70, R([vdupq_n_u32(0); 2]));
											v672 = lo::<2, 4>(bsl_w(v664, { let w0 = l64(v669); let w1 = l64(v670); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
											v675 = v672;
											break 'b91;
										} else {
											v675 = splat(v17 as u32);
											break 'b91;
										}
									}
									v676 = bsl_r(v665, splat(0u32 as u32), v675);
									v678 = sub64(add64(v591, splat64(63u64 as u64)), v589);
									v679 = cat_w(v70, R([vdupq_n_u32(0); 2]));
									v682 = add_r((lo::<2, 4>(bsl_w(v598, { let w0 = l64(v678); let w1 = l64(v679); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
									v684 = clt_r(v74, v682);
									v685 = bic_r(v598, v684);
									v686 = bsl_r(v685, v682, v74);
									(v688, v689, v690, v691, v692, v693, v694) = (v598, v676, splat(v17 as u32), splat(v17 as u32), splat64(v26 as u64), splat64(v26 as u64), v582);
									'l99: loop {
										'b113: {
											v695 = any(&v688);
											if v695 {
												v702 = clt_r(v689, v686);
												v703 = and_r(v688, v702);
												v704 = any(&v703);
												if v704 {
													v708 = lda_u32(add64(a3, splat64(24u64 as u64)), v703);
													v710 = lda_u32(add64(a3, splat64(28u64 as u64)), v703);
													v712 = add_r(v708, mul_r(v689, v710));
													v716 = lda_u64(add64(v322, cat_w(add_r(v712, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v703);
													v717 = v716;
													v720 = lda_u64(add64(v322, cat_w(v712, R([vdupq_n_u32(0); 2]))), v703);
													v722 = sub64(v717, v720);
													v723 = { let w0 = l64(v722); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v725 = bsl_r(v703, (lo::<2, 4>(v723)), v690);
													v727 = bsl_r(v703, sub_r(splat(64u32 as u32), v725), v691);
													v731 = lda_u64(add64(v322, cat_w(add_r(v712, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v703);
													v732 = shl64(v731, (7u64 as u32) % 64);
													v734 = orr_r(v732, cat_w(v727, R([vdupq_n_u32(0); 2])));
													v737 = add64(v589, mul64(cat_w(v689, R([vdupq_n_u32(0); 2])), v679));
													v738 = ge64(v737, v592);
													v742 = orr_r(v738, ge64(v591, add64(v737, v679)));
													v743 = and_r(v703, v742);
													v744 = bsl_w(v743, splat64(0u64 as u64), v692);
													v745 = bic_r(v703, v743);
													v747 = ge64(v737, v591);
													v748 = and_r(v745, v747);
													v749 = bic_r(v745, v747);
													v754 = bsl_w(v748, shlv64(v734, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v737, v591))), R([vdupq_n_u32(0); 2]))), splat(63))), v693);
													v759 = bsl_w(v749, shrv64(v734, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v591, v737))), R([vdupq_n_u32(0); 2]))), splat(63))), v754);
													v760 = bsl_w(v745, v759, v744);
													v762 = bsl_w(v703, orr_r(v694, v760), v694);
													v763 = bic_r(v703, v597);
													v764 = any(&v763);
													if v764 {
														v768 = bsl_r(v763, add_r(v689, splat(1u32 as u32)), v689);
														(v688, v689, v690, v691, v692, v693, v694) = (v763, v768, v725, v727, v760, v759, v762);
														continue 'l99;
													} else {
														v697 = v762;
														break 'b113;
													}
												} else {
													v697 = v694;
													break 'b113;
												}
											} else {
												v697 = v694;
												break 'b113;
											}
										}
										v698 = bsl_w(v598, v697, v596);
										v699 = orr_r(v597, v598);
										(v329, v330, v331) = (v699, v697, v698);
										break 'b39;
									}
								} else {
									(v329, v330, v331) = (v597, v582, v596);
									break 'b39;
								}
							} else {
								(v329, v330, v331) = (v339, v340, v341);
								break 'b39;
							}
						} else {
							(v329, v330, v331) = (v239, v240, v241);
							break 'b39;
						}
					}
					v332 = bic_r(v242, v329);
					v333 = any(&v332);
					if v333 {
						'b60: {
							v772 = ceq_r(v58, splat(5u32 as u32));
							v773 = and_r(v332, v772);
							v774 = any(&v773);
							if v774 {
								'b65: {
									v778 = lda_u64(add64(a0, splat64(240u64 as u64)), v773);
									v780 = lda_u32(add64(a0, splat64(296u64 as u64)), v773);
									v782 = add64(v778, cat_w(v780, R([vdupq_n_u32(0); 2])));
									v783 = mul_r(splat(8u32 as u32), a5);
									v785 = lda_u32(add64(a0, splat64(304u64 as u64)), v773);
									v788 = add64(v782, cat_w(mul_r(v783, v785), R([vdupq_n_u32(0); 2])));
									v790 = ceq_r(a4, splat(1u32 as u32));
									v791 = and_r(v773, v790);
									v792 = any(&v791);
									if v792 {
										v801 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
										v802 = cat_w(v62, R([vdupq_n_u32(0); 2]));
										v804 = lo::<2, 4>(bsl_w(v791, { let w0 = l64(v801); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v805 = add64(v801, splat64(63u64 as u64));
										v807 = add64(bsl_w(v791, { let w0 = l64(v805); let w1 = l64(v802); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
										v810 = lt64(v807, cat_w(v74, R([vdupq_n_u32(0); 2])));
										v811 = bic_r(v791, v810);
										v813 = bsl_r(v811, v74, (lo::<2, 4>(v807)));
										(v822, v823, v824, v825, v826) = (v791, v804, splat64(v26 as u64), splat64(v26 as u64), v330);
										'l64: loop {
											'b85: {
												v827 = any(&v822);
												if v827 {
													v835 = clt_r(v823, v813);
													v836 = and_r(v822, v835);
													v837 = any(&v836);
													if v837 {
														v841 = mul64(cat_w(v823, R([vdupq_n_u32(0); 2])), v802);
														v845 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v823), R([vdupq_n_u32(0); 2]))), v836);
														v846 = v845;
														v848 = sub64(v846, v78);
														v850 = ge64(v841, add64(v801, splat64(64u64 as u64)));
														v854 = orr_r(v850, ge64(v801, add64(v841, v802)));
														v855 = and_r(v836, v854);
														v856 = bsl_w(v855, splat64(0u64 as u64), v824);
														v857 = bic_r(v836, v855);
														v859 = ge64(v841, v801);
														v860 = and_r(v857, v859);
														v861 = bic_r(v857, v859);
														v866 = bsl_w(v860, shlv64(v848, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v841, v801))), R([vdupq_n_u32(0); 2]))), splat(63))), v825);
														v871 = bsl_w(v861, shrv64(v848, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v801, v841))), R([vdupq_n_u32(0); 2]))), splat(63))), v866);
														v872 = bsl_w(v857, v871, v856);
														v874 = bsl_w(v836, orr_r(v826, v872), v826);
														v875 = bic_r(v836, v329);
														v876 = any(&v875);
														if v876 {
															v880 = bsl_r(v875, add_r(v823, splat(1u32 as u32)), v823);
															(v822, v823, v824, v825, v826) = (v875, v880, v872, v871, v874);
															continue 'l64;
														} else {
															v829 = v874;
															break 'b85;
														}
													} else {
														v829 = v826;
														break 'b85;
													}
												} else {
													v829 = v826;
													break 'b85;
												}
											}
											v830 = bic_r(v791, v329);
											v831 = bsl_w(v830, v829, v331);
											v832 = orr_r(v329, v830);
											(v816, v817, v818) = (v832, v829, v831);
											break 'b65;
										}
									} else {
										(v816, v817, v818) = (v329, v330, v331);
										break 'b65;
									}
								}
								v819 = bic_r(v773, v816);
								v820 = any(&v819);
								if v820 {
									v884 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v885 = cat_w(v70, R([vdupq_n_u32(0); 2]));
									v887 = lo::<2, 4>(bsl_w(v819, { let w0 = l64(v884); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v888 = add64(v884, splat64(63u64 as u64));
									v890 = add64(bsl_w(v819, { let w0 = l64(v888); let w1 = l64(v885); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v893 = lt64(v890, cat_w(v66, R([vdupq_n_u32(0); 2])));
									v894 = bic_r(v819, v893);
									v896 = bsl_r(v894, v66, (lo::<2, 4>(v890)));
									(v899, v900, v901, v902, v903) = (v819, v887, splat64(v26 as u64), splat64(v26 as u64), v817);
									'l86: loop {
										'b102: {
											v904 = any(&v899);
											if v904 {
												v911 = clt_r(v900, v896);
												v912 = and_r(v899, v911);
												v913 = any(&v912);
												if v913 {
													v916 = if1b0e0f60007d1fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, a3, v900);
													v917 = v916;
													(v920, v921, v922) = (v912, splat(0u32 as u32), v74);
													'l109: loop {
														'b121: {
															v923 = any(&v920);
															if v923 {
																v958 = clt_r(v921, v922);
																v959 = and_r(v920, v958);
																v960 = any(&v959);
																if v960 {
																	v964 = R(core::array::from_fn(|r| vshlq_u32(add_r(v921, v922).0[r], vdupq_n_s32(-1))));
																	v968 = lda_u64(add64(v788, cat_w(mul_r(splat(8u32 as u32), v964), R([vdupq_n_u32(0); 2]))), v959);
																	v971 = lt64s(v968, v917);
																	v972 = and_r(v959, v971);
																	v973 = bic_r(v959, v971);
																	v975 = bsl_r(v972, add_r(v964, splat(1u32 as u32)), v921);
																	v976 = bsl_r(v973, v964, v922);
																	v977 = bic_r(v959, v816);
																	(v920, v921, v922) = (v977, v975, v976);
																	continue 'l109;
																} else {
																	break 'b121;
																}
															} else {
																break 'b121;
															}
														}
														v925 = bic_r(v912, v816);
														v927 = mul64(cat_w(v900, R([vdupq_n_u32(0); 2])), v885);
														v928 = cat_w(v921, R([vdupq_n_u32(0); 2]));
														v930 = ge64(v927, add64(v884, splat64(64u64 as u64)));
														v934 = orr_r(v930, ge64(v884, add64(v927, v885)));
														v935 = and_r(v925, v934);
														v936 = bsl_w(v935, splat64(0u64 as u64), v901);
														v937 = bic_r(v925, v935);
														v939 = ge64(v927, v884);
														v940 = and_r(v937, v939);
														v941 = bic_r(v937, v939);
														v946 = bsl_w(v940, shlv64(v928, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v927, v884))), R([vdupq_n_u32(0); 2]))), splat(63))), v902);
														v951 = bsl_w(v941, shrv64(v928, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v884, v927))), R([vdupq_n_u32(0); 2]))), splat(63))), v946);
														v952 = bsl_w(v937, v951, v936);
														v954 = bsl_w(v925, orr_r(v903, v952), v903);
														v955 = any(&v925);
														if v955 {
															v981 = bsl_r(v925, add_r(v900, splat(1u32 as u32)), v900);
															(v899, v900, v901, v902, v903) = (v925, v981, v952, v951, v954);
															continue 'l86;
														} else {
															v906 = v954;
															break 'b102;
														}
													}
												} else {
													v906 = v903;
													break 'b102;
												}
											} else {
												v906 = v903;
												break 'b102;
											}
										}
										v907 = bsl_w(v819, v906, v818);
										v908 = orr_r(v816, v819);
										(v795, v796) = (v908, v907);
										break 'b60;
									}
								} else {
									(v795, v796) = (v816, v818);
									break 'b60;
								}
							} else {
								(v795, v796) = (v329, v331);
								break 'b60;
							}
						}
						v797 = bic_r(v332, v795);
						v798 = bsl_w(v797, splat64(0u64 as u64), v796);
						v96 = v798;
						break 'b5;
					} else {
						v96 = v331;
						break 'b5;
					}
				} else {
					v96 = v241;
					break 'b5;
				}
			} else {
				v96 = v107;
				break 'b5;
			}
		} else {
			v94 = ibd3d4d897b0095b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v39, v43, a2, v48, a4, a5, a6);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `wv_run_walk`, called.
pub(super) unsafe fn idf5838296a0a01dc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v80: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v145: bool;
	let mut v132: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v147: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v234: bool;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v224: R<2>;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = a6;
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64 + 18944);
			{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 48); }
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = i99a893c73ba09420(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<2, 4>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<2, 4>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 2])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla(cx.fp as u64 + 13312, 48);
													cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v50 as u64); 8], &v262, 48);
													v268 = fla(cx.fp as u64 + 13356, 48);
													v269 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla(cx.fp as u64 + 13348, 48);
													v274 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = iff8b756d2ec2900c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 2]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = a6;
					break 'b3;
				}
			}
		}
	}
	return v69;
}

/// `wv_present`, called.
pub(super) unsafe fn idf7b5af40970ca94(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v3 = k;
		v27 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a2 as u64)) as *const u64).read_unaligned();
		v36 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = sub_r(v43, splat(1u32 as u32));
		v45 = (v27 == 4u32);
		if v45 {
			v47 = (v29 == 1u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v45;
			break 'b3;
		}
	}
	'b6: {
		if v50 {
			v52 = ib00c997f9597f383(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a3, a5, a6, v44);
			v54 = ge64s(v52, splat64(((v31 as i64)) as u64));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(if v50 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b10: {
		v58 = v57;
		v59 = and_r(v3, v58);
		v60 = bic_r(v3, v59);
		v61 = any(&v60);
		if v61 {
			(v67, v68) = (v60, splat(0u32 as u32));
			'l9: loop {
				'b15: {
					v69 = any(&v67);
					if v69 {
						v85 = clt_r(v68, v44);
						v86 = and_r(v67, v85);
						v87 = any(&v86);
						if v87 {
							v90 = fla(cx.fp as u64 + 8960, 128);
							v93 = add64(v90, mul64(cat_w(v68, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
							v94 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, splat64(a0 as u64), splat64(a1 as u64), a3, a5, a6, v68);
							sta_u64(v93, v86, v94);
							v96 = bic_r(v86, v59);
							v97 = any(&v96);
							if v97 {
								v101 = bsl_r(v96, add_r(v68, splat(1u32 as u32)), v68);
								(v67, v68) = (v96, v101);
								continue 'l9;
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					} else {
						break 'b15;
					}
				}
				v71 = fla(cx.fp as u64 + 8960, 128);
				v72 = i4cf0f225345e5e75(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v71, v44);
				v73 = ceq_r(v72, splat(0u32 as u32));
				v77 = orr_r(v73, cne_r(and_r(v72, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v78 = and_r(v60, v77);
				v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = orr_r(v59, v78);
				v81 = bic_r(v60, v80);
				v82 = any(&v81);
				if v82 {
					'b22: {
						v105 = sub_r(and_r(v72, splat(268435455u32 as u32)), splat(1u32 as u32));
						v106 = a7;
						v107 = and_r(v81, v106);
						v108 = any(&v107);
						if v108 {
							v112 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
							v115 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v107, v112), 1);
							v117 = bsl_r(v107, cge_r(v105, v115), a7);
							v120 = v117;
							break 'b22;
						} else {
							v120 = a7;
							break 'b22;
						}
					}
					'b25: {
						v121 = v120;
						v122 = and_r(v81, v121);
						v123 = any(&v122);
						if v123 {
							v127 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
							v130 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v122, v127), 1);
							v132 = bsl_r(v122, clt_r(v105, v130), v120);
							v135 = v132;
							break 'b25;
						} else {
							v135 = v120;
							break 'b25;
						}
					}
					'b28: {
						v136 = v135;
						v137 = and_r(v81, v136);
						v138 = any(&v137);
						if v138 {
							v140 = add_r(splat(v36 as u32), a4);
							v144 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v137, v140), 4);
							v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, a0, v144);
							v147 = lda_u64(add64(v145, splat64(600u64 as u64)), v137);
							v153 = lda_u32(add64(v145, add64(v147, cat_w(mul_r(splat(4u32 as u32), v105), R([vdupq_n_u32(0); 2])))), v137);
							v155 = bsl_r(v137, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v153.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v135);
							v158 = v155;
							break 'b28;
						} else {
							v158 = v135;
							break 'b28;
						}
					}
					v159 = bsl_r(v81, v158, v79);
					v65 = v159;
					break 'b10;
				} else {
					v65 = v79;
					break 'b10;
				}
			}
		} else {
			v65 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v65;
}

/// `consolidate_digests`'s chunk of every lane.
pub(super) unsafe fn idf863eb349c6a46b(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<4>;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: u32;
	let mut v284: R<4>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v308: R<4>;
	let mut v309: u32;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v317: R<2>;
	let mut v320: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v335: u32;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: u64;
	let mut v363: R<4>;
	let mut v364: u64;
	let mut v365: R<4>;
	let mut v339: u32;
	let mut v344: u32;
	let mut v346: u64;
	let mut v350: u32;
	let mut v352: u64;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: u64;
	let mut v360: u32;
	let mut v367: R<4>;
	let mut v371: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<2>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v51 = 0u64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 71168);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 208);
				v165 = fla(cx.fp as u64 + 35840, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v9, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v9, 208);
				v170 = fla(cx.fp as u64 + 42496, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v172);
				v174 = fla(cx.fp as u64 + 29388, 208);
				v175 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v176 = fla(cx.fp as u64 + 44544, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v9, v178);
				v180 = any(&v179);
				if v180 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v173, v175);
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v9, 64);
				v191 = (((v171 as u64)) as *const u32).read_unaligned();
				v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v191);
				v193 = fla(cx.fp as u64 + 46848, 104);
				v195 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v196 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v195);
				v197 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v9, 64);
				v199 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v201 = lda_u32(add64(v199, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v202 = fla(cx.fp as u64 + 50176, 104);
				v204 = splat(if ((v196 == v196)) { u32::MAX } else { 0 });
				v205 = bic_r(v9, v204);
				v206 = (l64(v164)[first(&v9)] as u64);
				v208 = eq64(v164, splat64(v206 as u64));
				v209 = bic_r(v9, v208);
				v210 = orr_r(v205, v209);
				v211 = any(&v210);
				if v211 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v196 as u64), v164, v201);
					v214 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v196, v206, v201);
					v218 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				}
			}
			cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v9, 104);
			v222 = fla(cx.fp as u64 + 54272, 208);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 29184), &v9, 208);
			v224 = fla(cx.fp as u64 + 60928, 64);
			cpyb((cx.fp as u64 + 60928), (cx.fp as u64 + 42496), &v9, 64);
			v226 = fla(cx.fp as u64 + 62976, 104);
			cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 46848), &v9, 104);
			v228 = fla(cx.fp as u64 + 70656, 64);
			cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 60928), &v9, 64);
			v230 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v232 = lda_u32(add64(v230, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
			(v234, v235, v236, v237, v238, v239) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v242 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v234) as u32), v90);
					v244 = clt_r(add_r(splat(v234 as u32), v90), splat(64u32 as u32));
					v247 = and_r(v244, clt_r(v242, v232));
					v248 = any(&v247);
					if v248 {
						v250 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v251 = fla(cx.fp as u64 + 60964, 64);
						v252 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v253 = mul_r(splat(4u32 as u32), v242);
						v257 = lda_u32(add64(v250, cat_w(add_r(v252, v253), R([vdupq_n_u32(0); 2]))), v247);
						v258 = i094bdce9962b91d8(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v247, v222, v257);
						v259 = bsl_w(v247, v258, splat64(0u64 as u64));
						v260 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v261 = fla(cx.fp as u64 + 60968, 64);
						v262 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v266 = lda_u32(add64(v260, cat_w(add_r(v262, v253), R([vdupq_n_u32(0); 2]))), v247);
						v268 = ceq_r(v266, splat(1u32 as u32));
						v269 = and_r(v247, v268);
						v270 = bic_r(v247, v268);
						v271 = bsl_w(v269, v259, v235);
						v273 = bsl_w(v270, sub64(splat64(0u64 as u64), v259), v271);
						v274 = bsl_w(v247, v273, splat64(0u64 as u64));
						(v277, v278) = (v274, v273);
						break 'b35;
					} else {
						(v277, v278) = (splat64(0u64 as u64), v235);
						break 'b35;
					}
				}
				v279 = fla(cx.fp as u64 + 68864, 16);
				v280 = and_r(v90, splat(7));
				v281 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
				v282 = v91.checked_div(8u32).unwrap_or(0);
				(v284, v285, v286, v287) = (v277, 1u32, v236, v237);
				'l36: loop {
					v288 = lo::<2, 4>(v284);
					v289 = { let v = words2(v288); let l = words2(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v290 = iota(cx.lid0 % 32);
					v292 = cge_r(v290, splat(v285 as u32));
					v293 = bic_r(v9, v292);
					v295 = bsl_r(v293, v288, bsl_r(v292, v289, v286));
					v297 = lo::<2, 4>(shr64(v284, (32u64 as u32) % 64));
					v298 = { let v = words2(v297); let l = words2(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v300 = bsl_r(v293, v297, bsl_r(v292, v298, v287));
					v302 = shl64(cat_w(v300, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
					v304 = orr_r(v302, cat_w(v295, R([vdupq_n_u32(0); 2])));
					v306 = cge_r(v280, splat(v285 as u32));
					v308 = bsl_w(v306, add64(v284, v304), v284);
					v309 = v285.wrapping_shl(1u32 as u32);
					if ((v309 < 8u32)) {
						(v284, v285, v286, v287) = (v308, v309, v295, v300);
						continue 'l36;
					} else {
						'b41: {
							v314 = ceq_r(v280, splat(7u32 as u32));
							v315 = any(&v314);
							if v315 {
								v317 = mul_r(splat(2u32 as u32), v281);
								v320 = add64(splat64(v43 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v317); stj_u32(v314, (lo::<2, 4>(v308)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v323 = add_r(v317, splat(1u32 as u32));
								v326 = add64(splat64(v43 as u64), mul64(cat_w(v323, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v323); stj_u32(v314, (lo::<2, 4>(shr64(v308, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v282)) {
								(v335, v336, v337, v338) = (0u32, v238, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v339 = 2u32.wrapping_mul(v335);
									v344 = (((v43.wrapping_add((((v339.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v346 = ((v344 as u64)).wrapping_shl(32u64 as u32);
									v350 = (((v43.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v352 = (v346 | ((v350 as u64)));
									v354 = clt_r(splat(v335 as u32), v281);
									v355 = bic_r(v9, v354);
									v357 = bsl_w(v355, splat64(0u64 as u64), bsl_w(v354, splat64(v352 as u64), v336));
									v358 = add64(v337, v357);
									v359 = v338.wrapping_add(v352);
									v360 = v335.wrapping_add(1u32);
									if ((v360 < v282)) {
										(v335, v336, v337, v338) = (v360, v357, v358, v359);
										continue 'l44;
									} else {
										(v363, v364, v365) = (v358, v359, v357);
										break 'b45;
									}
								}
							} else {
								(v363, v364, v365) = (splat64(0u64 as u64), 0u64, v238);
								break 'b45;
							}
						}
						'b50: {
							v367 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words2(iota(0)); stjf_u64(sub64(add64(v363, v308), v277), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v371 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words2(iota(0)); stjf_u64(splat64(v364 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v373 = fla(cx.fp as u64 + 73728, 16);
							cpyb((cx.fp as u64 + 73728), (cx.fp as u64 + 73216), &v9, 16);
							v375 = fla(cx.fp as u64 + 69376, 16);
							cpyb((cx.fp as u64 + 69376), (cx.fp as u64 + 73728), &v9, 16);
							cpyb((cx.fp as u64 + 68864), (cx.fp as u64 + 69376), &v9, 16);
							if v248 {
								v383 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v384 = fla(cx.fp as u64 + 62984, 104);
								v385 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v389 = add64(v383, cat_w(add_r(v385, mul_r(splat(8u32 as u32), v242)), R([vdupq_n_u32(0); 2])));
								v390 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v389, v247, add64(splat64(v239 as u64), v390));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v395 = fla(cx.fp as u64 + 68872, 16);
						v396 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v397 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v398 = v239.wrapping_add(v397);
						v399 = v234.wrapping_add(v91);
						if ((v399 < 64u32)) {
							(v234, v235, v236, v237, v238, v239) = (v399, v278, v295, v300, v365, v398);
							continue 'l32;
						} else {
							if v121 {
								v404 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v405 = fla(cx.fp as u64 + 62988, 104);
								v406 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v404, cat_w(add_r(v406, splat(8u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 2]))), v120, splat64(v398 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `change_rows_header_items_inner`, called.
pub(super) unsafe fn idfb5a74e23cf8950(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_level`, called.
pub(super) unsafe fn idfc29ff833683988(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v130: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v132: R<4>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v133: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v431: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v343: R<2>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<4>;
	let mut v367: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v378: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words2(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 35840), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpyb((cx.fp as u64 + 16896), (cx.fp as u64 + 44032), &v5, 256);
			cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 16896), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 2])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 2])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 2]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v330);
													v344 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = i6eb1a00775c1b1a0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v361);
															v386 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 2]))), v362);
														v416 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = i3967fb822d0574f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn idfc874f84b7ad65c(cx: Cx) {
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
	ic7958efe48ba2838(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_atom`, called.
pub(super) unsafe fn idfd0f9c7228b2cb8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla(cx.fp as u64 + 1792, 8);
		v14 = ie8fd468321002e1e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64 + 1792) as u64);
				i02b77e4eae1e63b7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i954b75713a03b28b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i06e2b596055e425a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

